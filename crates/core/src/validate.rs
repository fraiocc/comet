use std::path::Path;

use reqwest::Client;
use reqwest::header::{AUTHORIZATION, USER_AGENT};
use serde::{Deserialize, Serialize};
use tokio::task::JoinSet;

use crate::api::CometClient;
use crate::changelog::detect_github_repo;
use crate::config::CliConfig;
use crate::github::{GitHubClient, match_asset, match_asset_excluding, plan_assets};
use crate::models::{ProjectConfig, TargetConfig, TargetKind};

const VALIDATE_USER_AGENT: &str = concat!("comet-core/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ValidationSeverity {
    Ok,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetValidation {
    pub target_id: String,
    pub kind: TargetKind,
    pub external_project_id: String,
    pub enabled: bool,
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectValidation {
    pub project_id: String,
    pub repo_full_name: String,
    pub display_name: String,
    pub release_tag: Option<String>,
    pub release_check_ok: Option<bool>,
    pub release_message: Option<String>,
    pub targets: Vec<TargetValidation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticItem {
    pub label: String,
    pub severity: ValidationSeverity,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub api_url: String,
    pub config_path: Option<String>,
    pub authenticated: bool,
    pub username: Option<String>,
    pub project_count: usize,
    pub active_target_count: usize,
    pub total_target_count: usize,
    pub has_github_token: bool,
    pub items: Vec<DiagnosticItem>,
}

pub async fn validate_target(target: &TargetConfig) -> TargetValidation {
    let http = crate::http::build_client(20);
    validate_target_with_client(&http, target).await
}

pub async fn validate_target_with_client(http: &Client, target: &TargetConfig) -> TargetValidation {
    let base = |ok: bool, message: String| TargetValidation {
        target_id: target.id.clone(),
        kind: target.kind,
        external_project_id: target.external_project_id.clone(),
        enabled: target.enabled,
        ok,
        message,
    };

    if target.external_project_id.trim().is_empty() {
        return base(false, "missing external project ID".to_string());
    }
    if target.token.trim().is_empty() {
        return base(false, "missing API token".to_string());
    }
    if target.game_versions.is_empty() || target.loaders.is_empty() {
        return base(false, "missing game versions or loaders".to_string());
    }

    match verify_target_live(http, target).await {
        Ok(detail) => base(true, detail),
        Err(reason) => base(false, reason),
    }
}

async fn verify_target_live(http: &Client, target: &TargetConfig) -> Result<String, String> {
    match target.kind {
        TargetKind::Modrinth => {
            let url = format!(
                "https://api.modrinth.com/v2/project/{}",
                target.external_project_id
            );
            let resp = http
                .get(&url)
                .header(USER_AGENT, VALIDATE_USER_AGENT)
                .header(AUTHORIZATION, &target.token)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if resp.status().is_success() {
                Ok("project & token verified".to_string())
            } else {
                Err(format!("Modrinth returned HTTP {}", resp.status().as_u16()))
            }
        }
        TargetKind::Hangar => {
            let resp = http
                .post("https://hangar.papermc.io/api/v1/authenticate")
                .query(&[("apiKey", target.token.as_str())])
                .header(USER_AGENT, VALIDATE_USER_AGENT)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if resp.status().is_success() {
                Ok("Hangar API key verified".to_string())
            } else {
                Err(format!(
                    "Hangar auth returned HTTP {}",
                    resp.status().as_u16()
                ))
            }
        }
        TargetKind::CurseForge => {
            let resp = http
                .get("https://minecraft.curseforge.com/api/game/versions")
                .header(USER_AGENT, VALIDATE_USER_AGENT)
                .header("X-Api-Token", &target.token)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if resp.status().is_success() {
                Ok("CurseForge upload token verified".to_string())
            } else {
                Err(format!(
                    "CurseForge returned HTTP {}",
                    resp.status().as_u16()
                ))
            }
        }
    }
}

pub async fn validate_project(
    project: &ProjectConfig,
    gh: Option<&GitHubClient>,
) -> ProjectValidation {
    let mut release_tag = None;
    let mut release_check_ok = None;
    let mut release_message = None;

    if let Some(gh_client) = gh {
        match gh_client
            .fetch_latest_release(&project.repo_full_name)
            .await
        {
            Ok(release) => {
                release_tag = Some(release.tag_name.clone());
                let overrides: Vec<String> = project
                    .targets
                    .iter()
                    .filter(|t| t.enabled)
                    .flat_map(|t| t.loader_assets.iter().map(|a| a.pattern.clone()))
                    .collect();
                let main = match_asset_excluding(&release, &project.asset_pattern, &overrides)
                    .or_else(|_| match_asset(&release, &project.asset_pattern));
                match main {
                    Ok(asset) => {
                        let mut plan_err = None;
                        for target in project.targets.iter().filter(|t| t.enabled) {
                            if let Err(err) = plan_assets(target, &release, asset) {
                                plan_err = Some(format!(
                                    "{} ({}): {err}",
                                    target.kind, target.external_project_id
                                ));
                                break;
                            }
                        }
                        if let Some(err) = plan_err {
                            release_check_ok = Some(false);
                            release_message = Some(err);
                        } else {
                            release_check_ok = Some(true);
                            release_message = Some(format!(
                                "Release {} matches '{}': {}",
                                release.tag_name, project.asset_pattern, asset.name
                            ));
                        }
                    }
                    Err(_) => {
                        release_check_ok = Some(false);
                        release_message = Some(format!(
                            "Release {} has no asset matching '{}'",
                            release.tag_name, project.asset_pattern
                        ));
                    }
                }
            }
            Err(err) => {
                release_check_ok = None;
                release_message = Some(format!("GitHub Release check skipped: {err}"));
            }
        }
    }

    let http = crate::http::build_client(20);
    let enabled: Vec<TargetConfig> = project
        .targets
        .iter()
        .filter(|t| t.enabled)
        .cloned()
        .collect();

    let mut set = JoinSet::new();
    for (idx, target) in enabled.into_iter().enumerate() {
        let client = http.clone();
        set.spawn(async move {
            let res = validate_target_with_client(&client, &target).await;
            (idx, res)
        });
    }

    let mut results = Vec::new();
    while let Some(joined) = set.join_next().await {
        if let Ok(item) = joined {
            results.push(item);
        }
    }
    results.sort_by_key(|(idx, _)| *idx);

    ProjectValidation {
        project_id: project.id.clone(),
        repo_full_name: project.repo_full_name.clone(),
        display_name: project.display_name.clone(),
        release_tag,
        release_check_ok,
        release_message,
        targets: results.into_iter().map(|(_, v)| v).collect(),
    }
}

pub async fn run_doctor(config: &CliConfig, repo_dir: Option<&Path>) -> DoctorReport {
    let api_url = config.resolve_api_url();
    let mut items = Vec::new();

    let config_path = match CliConfig::path() {
        Ok(path) => {
            let display = path.display().to_string();
            let detail = if path.exists() {
                format!("Config found: {display}")
            } else {
                format!("Config not created yet ({display})")
            };
            items.push(DiagnosticItem {
                label: "Config".to_string(),
                severity: ValidationSeverity::Ok,
                detail,
            });
            Some(display)
        }
        Err(err) => {
            items.push(DiagnosticItem {
                label: "Config".to_string(),
                severity: ValidationSeverity::Error,
                detail: format!("Config path error: {err}"),
            });
            None
        }
    };

    items.push(DiagnosticItem {
        label: "API Endpoint".to_string(),
        severity: ValidationSeverity::Ok,
        detail: api_url.clone(),
    });

    let local_repo = detect_github_repo(repo_dir);
    if let Some(repo) = &local_repo {
        items.push(DiagnosticItem {
            label: "Git Remote".to_string(),
            severity: ValidationSeverity::Ok,
            detail: format!("Detected {repo}"),
        });
    }

    let mut report = DoctorReport {
        api_url: api_url.clone(),
        config_path,
        authenticated: false,
        username: None,
        project_count: 0,
        active_target_count: 0,
        total_target_count: 0,
        has_github_token: std::env::var("GITHUB_TOKEN")
            .ok()
            .is_some_and(|t| !t.trim().is_empty()),
        items,
    };

    let Ok(token) = config.resolve_token() else {
        report.items.push(DiagnosticItem {
            label: "Authentication".to_string(),
            severity: ValidationSeverity::Warning,
            detail: "Not authenticated — sign in with a Comet CLI token".to_string(),
        });
        return report;
    };

    let client = CometClient::new(&api_url, &token);
    let (user_res, workspace_res) = tokio::join!(client.whoami(), client.fetch_workspace());

    match user_res {
        Ok(user) => {
            report.authenticated = true;
            report.username = Some(user.username.clone());
            report.items.push(DiagnosticItem {
                label: "Authentication".to_string(),
                severity: ValidationSeverity::Ok,
                detail: format!("Authenticated as @{}", user.username),
            });
        }
        Err(err) => {
            report.items.push(DiagnosticItem {
                label: "Authentication".to_string(),
                severity: ValidationSeverity::Error,
                detail: format!("Authentication failed: {err}"),
            });
            return report;
        }
    }

    match workspace_res {
        Ok(ws) => {
            let total_targets: usize = ws.projects.iter().map(|p| p.targets.len()).sum();
            let active_targets: usize = ws
                .projects
                .iter()
                .flat_map(|p| p.targets.iter())
                .filter(|t| t.enabled)
                .count();
            report.project_count = ws.projects.len();
            report.total_target_count = total_targets;
            report.active_target_count = active_targets;
            report.has_github_token = report.has_github_token || ws.github_token.is_some();

            report.items.push(DiagnosticItem {
                label: "Workspace".to_string(),
                severity: ValidationSeverity::Ok,
                detail: format!(
                    "{} project(s), {}/{} active target(s)",
                    ws.projects.len(),
                    active_targets,
                    total_targets
                ),
            });

            if report.has_github_token {
                report.items.push(DiagnosticItem {
                    label: "GitHub".to_string(),
                    severity: ValidationSeverity::Ok,
                    detail: "GitHub token available (private repos supported)".to_string(),
                });
            } else {
                report.items.push(DiagnosticItem {
                    label: "GitHub".to_string(),
                    severity: ValidationSeverity::Warning,
                    detail: "No GitHub token linked (public repos only)".to_string(),
                });
            }

            if let Some(repo) = &local_repo {
                if ws
                    .projects
                    .iter()
                    .any(|p| p.repo_full_name.eq_ignore_ascii_case(repo))
                {
                    report.items.push(DiagnosticItem {
                        label: "Current Repo".to_string(),
                        severity: ValidationSeverity::Ok,
                        detail: format!("'{repo}' is configured in Comet"),
                    });
                } else {
                    report.items.push(DiagnosticItem {
                        label: "Current Repo".to_string(),
                        severity: ValidationSeverity::Warning,
                        detail: format!("'{repo}' is not added to Comet yet"),
                    });
                }
            }
        }
        Err(err) => {
            report.items.push(DiagnosticItem {
                label: "Workspace".to_string(),
                severity: ValidationSeverity::Error,
                detail: format!("Failed to load workspace: {err}"),
            });
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn sample_target() -> TargetConfig {
        TargetConfig {
            id: "t-1".to_string(),
            kind: TargetKind::Modrinth,
            enabled: true,
            external_project_id: "my-mod".to_string(),
            token: "secret".to_string(),
            game_versions: vec!["1.21.4".to_string()],
            loaders: vec!["paper".to_string()],
            dependencies: vec![],
            loader_assets: vec![],
            platform_versions: HashMap::new(),
            channel: None,
            description_override: None,
        }
    }

    #[tokio::test]
    async fn rejects_missing_project_id() {
        let mut target = sample_target();
        target.external_project_id = "  ".to_string();
        let res = validate_target(&target).await;
        assert!(!res.ok);
        assert!(res.message.contains("external project ID"));
    }

    #[tokio::test]
    async fn rejects_missing_token() {
        let mut target = sample_target();
        target.token.clear();
        let res = validate_target(&target).await;
        assert!(!res.ok);
        assert!(res.message.contains("API token"));
    }

    #[tokio::test]
    async fn rejects_missing_versions_or_loaders() {
        let mut target = sample_target();
        target.loaders.clear();
        let res = validate_target(&target).await;
        assert!(!res.ok);
        assert!(res.message.contains("game versions or loaders"));
    }
}
