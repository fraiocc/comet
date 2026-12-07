use std::collections::HashSet;

use async_trait::async_trait;
use reqwest::header::{AUTHORIZATION, USER_AGENT};
use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};

use crate::error::{CometError, Result};
use crate::models::{PublishFile, PublishRequest, PublishResult, TargetKind};
use crate::providers::Publisher;

const MODRINTH_API_BASE: &str = "https://api.modrinth.com/v2";
const CLI_USER_AGENT: &str = concat!("comet-cli/", env!("CARGO_PKG_VERSION"));

pub struct ModrinthPublisher {
    http: reqwest::Client,
}

impl Default for ModrinthPublisher {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct ModrinthExistingVersion {
    id: String,
    version_number: String,
    #[serde(default)]
    loaders: Vec<String>,
}

fn filter_missing_loaders(wanted: &[String], existing: &HashSet<String>) -> Vec<String> {
    wanted
        .iter()
        .filter(|l| !existing.contains(&l.to_lowercase()))
        .cloned()
        .collect()
}

impl ModrinthPublisher {
    pub fn new() -> Self {
        Self {
            http: crate::http::build_client(120),
        }
    }

    async fn fetch_existing_loaders(
        &self,
        project_id: &str,
        token: &str,
        version_number: &str,
    ) -> (HashSet<String>, Option<String>) {
        let url = format!("{MODRINTH_API_BASE}/project/{project_id}/version");
        let Ok(resp) = self
            .http
            .get(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, token)
            .send()
            .await
        else {
            return (HashSet::new(), None);
        };
        if !resp.status().is_success() {
            return (HashSet::new(), None);
        }
        let Ok(versions) = resp.json::<Vec<ModrinthExistingVersion>>().await else {
            return (HashSet::new(), None);
        };

        let mut loaders = HashSet::new();
        let mut first_id = None;
        for ver in versions {
            if ver.version_number == version_number {
                if first_id.is_none() {
                    first_id = Some(ver.id);
                }
                for l in ver.loaders {
                    loaders.insert(l.to_lowercase());
                }
            }
        }
        (loaders, first_id)
    }

    async fn publish_file(
        &self,
        req: &PublishRequest,
        file: &PublishFile,
        loaders: &[String],
    ) -> Result<PublishResult> {
        let dependencies = req
            .target
            .dependencies
            .iter()
            .map(|dep| ModrinthDependency {
                project_id: &dep.project_id,
                dependency_type: &dep.dependency_type,
            })
            .collect();

        let release_title = if req.release.name.trim().is_empty() {
            &req.release.tag_name
        } else {
            &req.release.name
        };

        let payload = ModrinthVersionPayload {
            name: release_title,
            version_number: &req.version_number,
            changelog: &req.changelog,
            dependencies,
            game_versions: &req.target.game_versions,
            version_type: req.version_type.to_string(),
            loaders,
            featured: true,
            project_id: &req.target.external_project_id,
            file_parts: ["file"],
        };

        let data_json = serde_json::to_string(&payload)?;
        let file_part = Part::bytes(file.bytes.clone())
            .file_name(file.name.clone())
            .mime_str("application/java-archive")?;

        let form = Form::new().text("data", data_json).part("file", file_part);

        let resp = self
            .http
            .post(format!("{MODRINTH_API_BASE}/version"))
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, &req.target.token)
            .multipart(form)
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Publish {
                target: "modrinth".to_string(),
                reason: format_modrinth_error(status, &body),
            });
        }

        let created = resp.json::<ModrinthVersionResponse>().await?;
        let url = format!(
            "https://modrinth.com/project/{}/version/{}",
            created.project_id, created.id
        );

        Ok(PublishResult {
            target: TargetKind::Modrinth,
            version_id: created.id,
            url: Some(url),
        })
    }
}

#[derive(Serialize)]
struct ModrinthDependency<'a> {
    project_id: &'a str,
    dependency_type: &'a str,
}

#[derive(Serialize)]
struct ModrinthVersionPayload<'a> {
    name: &'a str,
    version_number: &'a str,
    changelog: &'a str,
    dependencies: Vec<ModrinthDependency<'a>>,
    game_versions: &'a [String],
    version_type: String,
    loaders: &'a [String],
    featured: bool,
    project_id: &'a str,
    file_parts: [&'a str; 1],
}

#[derive(Deserialize)]
struct ModrinthVersionResponse {
    id: String,
    project_id: String,
}

#[derive(Deserialize)]
struct ModrinthErrorBody {
    error: Option<String>,
    description: Option<String>,
}

fn format_modrinth_error(status: reqwest::StatusCode, body: &str) -> String {
    if let Ok(parsed) = serde_json::from_str::<ModrinthErrorBody>(body) {
        if let Some(desc) = parsed.description {
            return desc;
        }
        if let Some(err) = parsed.error {
            return err;
        }
    }
    format!("HTTP {status}: {body}")
}

#[async_trait]
impl Publisher for ModrinthPublisher {
    fn kind(&self) -> TargetKind {
        TargetKind::Modrinth
    }

    async fn publish(&self, req: &PublishRequest) -> Result<PublishResult> {
        let (existing_loaders, existing_version_id) = self
            .fetch_existing_loaders(
                &req.target.external_project_id,
                &req.target.token,
                &req.version_number,
            )
            .await;

        let mut first: Option<PublishResult> = None;
        let multi = req.files.len() > 1;

        for file in &req.files {
            let wanted = if file.loaders.is_empty() {
                &req.target.loaders
            } else {
                &file.loaders
            };
            let missing = filter_missing_loaders(wanted, &existing_loaders);
            if !wanted.is_empty() && missing.is_empty() {
                tracing::info!(
                    file = %file.name,
                    version = %req.version_number,
                    "skipping already-published Modrinth loaders"
                );
                continue;
            }
            let effective_loaders = if missing.is_empty() { wanted } else { &missing };

            match self.publish_file(req, file, effective_loaders).await {
                Ok(result) => {
                    if first.is_none() {
                        first = Some(result);
                    }
                }
                Err(CometError::Publish { target, reason }) if multi => {
                    return Err(CometError::Publish {
                        target,
                        reason: format!("{}: {reason}", file.name),
                    });
                }
                Err(err) => return Err(err),
            }
        }

        if let Some(result) = first {
            return Ok(result);
        }

        if let Some(id) = existing_version_id {
            let url = format!(
                "https://modrinth.com/project/{}/version/{id}",
                req.target.external_project_id
            );
            return Ok(PublishResult {
                target: TargetKind::Modrinth,
                version_id: id,
                url: Some(url),
            });
        }

        Err(CometError::Publish {
            target: "modrinth".to_string(),
            reason: "no files to upload".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_out_already_published_loaders() {
        let existing: HashSet<String> = ["paper", "folia", "purpur"]
            .into_iter()
            .map(String::from)
            .collect();
        let paper_file = vec!["paper".into(), "folia".into(), "purpur".into()];
        let velocity_file = vec!["velocity".into()];

        assert!(filter_missing_loaders(&paper_file, &existing).is_empty());
        assert_eq!(
            filter_missing_loaders(&velocity_file, &existing),
            vec!["velocity"]
        );
    }
}
