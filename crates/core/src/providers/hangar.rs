use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::header::{AUTHORIZATION, USER_AGENT};
use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};

use crate::error::{CometError, Result};
use crate::models::{PublishRequest, PublishResult, TargetDependency, TargetKind};
use crate::providers::Publisher;

const HANGAR_API_BASE: &str = "https://hangar.papermc.io/api/v1";
const CLI_USER_AGENT: &str = concat!("comet-cli/", env!("CARGO_PKG_VERSION"));

pub struct HangarPublisher {
    http: reqwest::Client,
}

impl Default for HangarPublisher {
    fn default() -> Self {
        Self::new()
    }
}

impl HangarPublisher {
    pub fn new() -> Self {
        Self {
            http: crate::http::build_client(120),
        }
    }

    async fn exchange_jwt(&self, api_key: &str) -> Result<String> {
        let resp = self
            .http
            .post(format!("{HANGAR_API_BASE}/authenticate"))
            .header(USER_AGENT, CLI_USER_AGENT)
            .query(&[("apiKey", api_key)])
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Publish {
                target: "hangar".to_string(),
                reason: format!("authentication failed (HTTP {status}): {body}"),
            });
        }

        let auth = resp.json::<HangarAuthResponse>().await?;
        Ok(auth.token)
    }

    async fn lookup_project_id(&self, name: &str) -> Result<Option<u64>> {
        let resp = self
            .http
            .get(format!("{HANGAR_API_BASE}/projects"))
            .header(USER_AGENT, CLI_USER_AGENT)
            .query(&[("q", name), ("limit", "10")])
            .send()
            .await?;
        if !resp.status().is_success() {
            return Ok(None);
        }
        let parsed = resp.json::<HangarSearchResponse>().await?;
        Ok(pick_search_match(&parsed.result, name))
    }

    async fn resolve_dependencies(
        &self,
        deps: &[TargetDependency],
    ) -> Result<Vec<HangarPluginDependency>> {
        let mut resolved = Vec::with_capacity(deps.len());
        for dep in deps {
            let name = dependency_name(dep).to_string();
            let required = dep.dependency_type == "required";
            let (project_id, external_url) = match classify_dependency(dep) {
                DependencySource::External(url) => (None, Some(url)),
                DependencySource::Hosted(id) => (Some(id), None),
                DependencySource::NeedsLookup => match self.lookup_project_id(&name).await? {
                    Some(id) => (Some(id), None),
                    None => {
                        return Err(CometError::Publish {
                            target: "hangar".to_string(),
                            reason: format!(
                                "dependency '{name}' is not hosted on Hangar — add an external URL for it in the target settings"
                            ),
                        });
                    }
                },
            };
            resolved.push(HangarPluginDependency {
                name,
                required,
                project_id,
                external_url,
            });
        }
        Ok(resolved)
    }
}

#[derive(Deserialize)]
struct HangarAuthResponse {
    token: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct HangarPluginDependency {
    name: String,
    required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    external_url: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
enum DependencySource {
    External(String),
    Hosted(u64),
    NeedsLookup,
}

fn classify_dependency(dep: &TargetDependency) -> DependencySource {
    if let Some(url) = dep
        .external_url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
    {
        return DependencySource::External(url.to_string());
    }
    match dep.hangar_project_id {
        Some(id) => DependencySource::Hosted(id),
        None => DependencySource::NeedsLookup,
    }
}

fn dependency_name(dep: &TargetDependency) -> &str {
    dep.name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or(&dep.project_id)
}

#[derive(Deserialize)]
struct HangarSearchResponse {
    result: Vec<HangarSearchProject>,
}

#[derive(Deserialize)]
struct HangarSearchProject {
    id: u64,
    name: String,
    namespace: HangarSearchNamespace,
}

#[derive(Deserialize)]
struct HangarSearchNamespace {
    slug: String,
}

fn pick_search_match(results: &[HangarSearchProject], name: &str) -> Option<u64> {
    let wanted = name.trim();
    results
        .iter()
        .find(|p| {
            p.name.eq_ignore_ascii_case(wanted) || p.namespace.slug.eq_ignore_ascii_case(wanted)
        })
        .map(|p| p.id)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HangarErrorBody {
    message: Option<String>,
    #[serde(default)]
    message_args: Vec<String>,
}

fn format_hangar_error(status: reqwest::StatusCode, body: &str) -> String {
    if let Ok(parsed) = serde_json::from_str::<HangarErrorBody>(body)
        && let Some(msg) = parsed.message
    {
        if msg.contains("invalidPluginDependencyNamespace") {
            let deps = if parsed.message_args.is_empty() {
                "unknown".to_string()
            } else {
                parsed.message_args.join(", ")
            };
            return format!(
                "invalid plugin dependency ({deps}) — not hosted on Hangar or missing external URL"
            );
        }
        if msg.contains("duplicate") {
            return "this version number already exists on Hangar".to_string();
        }
        if !parsed.message_args.is_empty() {
            return format!("{msg} ({})", parsed.message_args.join(", "));
        }
        return msg;
    }
    format!("HTTP {status}: {body}")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HangarVersionUpload<'a> {
    version: &'a str,
    channel: &'a str,
    description: &'a str,
    platform_dependencies: HashMap<String, Vec<String>>,
    plugin_dependencies: HashMap<String, Vec<HangarPluginDependency>>,
    files: Vec<HangarFileMeta>,
}

fn platforms_for(loaders: &[String]) -> Vec<String> {
    if loaders.is_empty() {
        return vec!["PAPER".to_string()];
    }
    loaders.iter().map(|l| l.to_uppercase()).collect()
}

fn union_platforms(groups: &[Vec<String>]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for platform in groups.iter().flatten() {
        if !out.contains(platform) {
            out.push(platform.clone());
        }
    }
    out
}

#[derive(Serialize)]
struct HangarFileMeta {
    platforms: Vec<String>,
}

#[derive(Deserialize)]
struct HangarUploadResponse {
    url: Option<String>,
}

#[async_trait]
impl Publisher for HangarPublisher {
    fn kind(&self) -> TargetKind {
        TargetKind::Hangar
    }

    async fn publish(&self, req: &PublishRequest) -> Result<PublishResult> {
        let jwt = self.exchange_jwt(&req.target.token).await?;
        let channel = req.target.channel.as_deref().unwrap_or("Release");

        let file_platforms: Vec<Vec<String>> = req
            .files
            .iter()
            .map(|file| {
                let loaders = if file.loaders.is_empty() {
                    &req.target.loaders
                } else {
                    &file.loaders
                };
                platforms_for(loaders)
            })
            .collect();
        let platforms = union_platforms(&file_platforms);

        let resolved_deps = self.resolve_dependencies(&req.target.dependencies).await?;

        let mut platform_dependencies = HashMap::new();
        let mut plugin_dependencies = HashMap::new();
        for platform in &platforms {
            platform_dependencies.insert(platform.clone(), req.target.game_versions.clone());
            plugin_dependencies.insert(platform.clone(), resolved_deps.clone());
        }

        let payload = HangarVersionUpload {
            version: &req.version_number,
            channel,
            description: &req.changelog,
            platform_dependencies,
            plugin_dependencies,
            files: file_platforms
                .into_iter()
                .map(|platforms| HangarFileMeta { platforms })
                .collect(),
        };

        let meta_part =
            Part::text(serde_json::to_string(&payload)?).mime_str("application/json")?;
        let mut form = Form::new().part("versionUpload", meta_part);
        for file in &req.files {
            let file_part = Part::bytes(file.bytes.clone())
                .file_name(file.name.clone())
                .mime_str("application/java-archive")?;
            form = form.part("files", file_part);
        }

        let endpoint = format!(
            "{HANGAR_API_BASE}/projects/{}/upload",
            req.target.external_project_id
        );

        let resp = self
            .http
            .post(&endpoint)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("HangarAuth {jwt}"))
            .multipart(form)
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Publish {
                target: "hangar".to_string(),
                reason: format_hangar_error(status, &body),
            });
        }

        let created = resp.json::<HangarUploadResponse>().await?;
        Ok(PublishResult {
            target: TargetKind::Hangar,
            version_id: req.version_number.clone(),
            url: created.url,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dep(name: &str, url: Option<&str>, id: Option<u64>) -> TargetDependency {
        TargetDependency {
            project_id: name.to_string(),
            name: Some(name.to_string()),
            dependency_type: "required".to_string(),
            external_url: url.map(str::to_string),
            hangar_project_id: id,
        }
    }

    fn project(id: u64, name: &str, slug: &str) -> HangarSearchProject {
        HangarSearchProject {
            id,
            name: name.to_string(),
            namespace: HangarSearchNamespace {
                slug: slug.to_string(),
            },
        }
    }

    #[test]
    fn prefers_external_url_over_project_id() {
        let d = dep(
            "Vault",
            Some(" https://www.spigotmc.org/resources/vault.34315/ "),
            Some(9),
        );
        assert_eq!(
            classify_dependency(&d),
            DependencySource::External("https://www.spigotmc.org/resources/vault.34315/".into())
        );
    }

    #[test]
    fn uses_hosted_id_when_no_url() {
        assert_eq!(
            classify_dependency(&dep("ViaVersion", None, Some(31))),
            DependencySource::Hosted(31)
        );
        assert_eq!(
            classify_dependency(&dep("ViaVersion", Some("  "), Some(31))),
            DependencySource::Hosted(31)
        );
    }

    #[test]
    fn needs_lookup_without_url_or_id() {
        assert_eq!(
            classify_dependency(&dep("ViaVersion", None, None)),
            DependencySource::NeedsLookup
        );
    }

    #[test]
    fn picks_exact_name_or_slug_match() {
        let results = vec![
            project(112, "ViaRewind", "ViaRewind"),
            project(31, "ViaVersion", "ViaVersion"),
        ];
        assert_eq!(pick_search_match(&results, "viaversion"), Some(31));
        assert_eq!(pick_search_match(&results, "Vault"), None);
    }

    #[test]
    fn maps_loaders_to_platforms_with_paper_default() {
        assert_eq!(platforms_for(&[]), vec!["PAPER"]);
        assert_eq!(
            platforms_for(&["paper".to_string(), "velocity".to_string()]),
            vec!["PAPER", "VELOCITY"]
        );
    }

    #[test]
    fn unions_platforms_across_files_without_duplicates() {
        let groups = vec![
            vec!["PAPER".to_string(), "FOLIA".to_string()],
            vec!["VELOCITY".to_string(), "PAPER".to_string()],
        ];
        assert_eq!(union_platforms(&groups), vec!["PAPER", "FOLIA", "VELOCITY"]);
    }

    #[test]
    fn serializes_hosted_and_external_dependencies() {
        let hosted = HangarPluginDependency {
            name: "ViaVersion".into(),
            required: true,
            project_id: Some(31),
            external_url: None,
        };
        let external = HangarPluginDependency {
            name: "Vault".into(),
            required: false,
            project_id: None,
            external_url: Some("https://example.com".into()),
        };
        assert_eq!(
            serde_json::to_string(&hosted).unwrap(),
            r#"{"name":"ViaVersion","required":true,"projectId":31}"#
        );
        assert_eq!(
            serde_json::to_string(&external).unwrap(),
            r#"{"name":"Vault","required":false,"externalUrl":"https://example.com"}"#
        );
    }
}
