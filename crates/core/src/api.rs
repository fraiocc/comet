use reqwest::header::{AUTHORIZATION, USER_AGENT};
use serde::{Deserialize, Serialize};

use crate::error::{CometError, Result};
use crate::models::{
    CreateTargetRequest, MinecraftMeta, ProjectConfig, PublishResultItem, RecordHistoryRequest,
    TargetConfig, UpdateProjectRequest, UpdateTargetRequest,
};

const CLI_USER_AGENT: &str = concat!("comet-cli/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Deserialize)]
struct RecordHistoryResponse {
    #[serde(default, rename = "discordSent")]
    discord_sent: bool,
}

#[derive(Debug, Deserialize)]
struct TargetResponse {
    target: TargetConfig,
}

#[derive(Debug, Deserialize)]
struct ApiErrorBody {
    error: String,
}

fn extract_api_error(body: String) -> String {
    serde_json::from_str::<ApiErrorBody>(&body)
        .map(|parsed| parsed.error)
        .unwrap_or(body)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedProject {
    pub id: String,
    pub repo_full_name: String,
    pub display_name: String,
    pub asset_pattern: String,
}

#[derive(Debug, Deserialize)]
struct CreateProjectResponse {
    project: CreatedProject,
}

#[derive(Clone)]
pub struct CometClient {
    http: reqwest::Client,
    base_url: String,
    token: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacePayload {
    pub projects: Vec<ProjectConfig>,
    pub github_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhoamiResponse {
    pub username: String,
    pub email: Option<String>,
    #[serde(default)]
    pub github_username: Option<String>,
    #[serde(default)]
    pub has_github_token: bool,
    #[serde(default)]
    pub has_password: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliTokenInfo {
    pub id: String,
    pub name: String,
    pub last_used_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
struct CliTokensResponse {
    tokens: Vec<CliTokenInfo>,
}

#[derive(Debug, Deserialize)]
struct CreateCliTokenResponse {
    token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudPublishRecord {
    pub id: String,
    pub project_id: String,
    pub repo_full_name: String,
    pub project_name: String,
    pub release_tag: String,
    pub asset_name: String,
    pub source: String,
    #[serde(default)]
    pub results: Vec<PublishResultItem>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
struct CloudHistoryResponse {
    history: Vec<CloudPublishRecord>,
}

impl CometClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            http: crate::http::build_client(30),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token: token.into(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn whoami(&self) -> Result<WhoamiResponse> {
        let url = format!("{}/api/cli/token", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Unauthenticated);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }
        Ok(resp.json::<WhoamiResponse>().await?)
    }

    pub async fn fetch_workspace(&self) -> Result<WorkspacePayload> {
        let url = format!("{}/api/cli/projects", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Unauthenticated);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }

        Ok(resp.json::<WorkspacePayload>().await?)
    }

    pub async fn list_projects(&self) -> Result<Vec<ProjectConfig>> {
        Ok(self.fetch_workspace().await?.projects)
    }

    pub async fn set_target_enabled(&self, target_id: &str, enabled: bool) -> Result<()> {
        let url = format!("{}/api/cli/targets/{target_id}", self.base_url);
        let resp = self
            .http
            .patch(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(&serde_json::json!({ "enabled": enabled }))
            .send()
            .await?;

        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Unauthenticated);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }
        Ok(())
    }

    pub async fn toggle_target(&self, target_id: &str, enabled: bool) -> Result<()> {
        self.set_target_enabled(target_id, enabled).await
    }

    pub async fn record_history(&self, req: &RecordHistoryRequest) -> Result<bool> {
        let url = format!("{}/api/cli/history", self.base_url);
        let resp = self
            .http
            .post(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(req)
            .send()
            .await?;

        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Unauthenticated);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }

        let payload = resp
            .json::<RecordHistoryResponse>()
            .await
            .unwrap_or(RecordHistoryResponse {
                discord_sent: false,
            });
        Ok(payload.discord_sent)
    }

    pub async fn create_project(
        &self,
        repo_full_name: &str,
        display_name: &str,
        asset_pattern: &str,
    ) -> Result<CreatedProject> {
        let url = format!("{}/api/cli/projects", self.base_url);
        let resp = self
            .http
            .post(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(&serde_json::json!({
                "repoFullName": repo_full_name,
                "displayName": display_name,
                "assetPattern": asset_pattern,
            }))
            .send()
            .await?;

        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Unauthenticated);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }

        Ok(resp.json::<CreateProjectResponse>().await?.project)
    }

    pub async fn update_project(&self, project_id: &str, req: &UpdateProjectRequest) -> Result<()> {
        let url = format!("{}/api/cli/projects/{project_id}", self.base_url);
        let resp = self
            .http
            .patch(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(req)
            .send()
            .await?;

        self.check_status(resp).await?;
        Ok(())
    }

    pub async fn delete_project(&self, project_id: &str) -> Result<()> {
        let url = format!("{}/api/cli/projects/{project_id}", self.base_url);
        let resp = self
            .http
            .delete(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        self.check_status(resp).await?;
        Ok(())
    }

    pub async fn test_webhook(&self, project_id: &str, webhook_url: Option<&str>) -> Result<()> {
        let url = format!(
            "{}/api/cli/projects/{project_id}/webhook-test",
            self.base_url
        );
        let payload = match webhook_url.map(str::trim).filter(|u| !u.is_empty()) {
            Some(url) => serde_json::json!({ "webhookUrl": url }),
            None => serde_json::json!({}),
        };
        let resp = self
            .http
            .post(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(&payload)
            .send()
            .await?;

        self.check_status(resp).await?;
        Ok(())
    }

    pub async fn create_target(
        &self,
        project_id: &str,
        req: &CreateTargetRequest,
    ) -> Result<TargetConfig> {
        let url = format!("{}/api/cli/projects/{project_id}/targets", self.base_url);
        let resp = self
            .http
            .post(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(req)
            .send()
            .await?;

        let resp = self.check_status(resp).await?;
        Ok(resp.json::<TargetResponse>().await?.target)
    }

    pub async fn update_target(
        &self,
        target_id: &str,
        req: &UpdateTargetRequest,
    ) -> Result<TargetConfig> {
        let url = format!("{}/api/cli/targets/{target_id}", self.base_url);
        let resp = self
            .http
            .patch(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(req)
            .send()
            .await?;

        let resp = self.check_status(resp).await?;
        Ok(resp.json::<TargetResponse>().await?.target)
    }

    pub async fn delete_target(&self, target_id: &str) -> Result<()> {
        let url = format!("{}/api/cli/targets/{target_id}", self.base_url);
        let resp = self
            .http
            .delete(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        self.check_status(resp).await?;
        Ok(())
    }

    pub async fn fetch_minecraft_meta(&self) -> Result<MinecraftMeta> {
        let url = format!("{}/api/meta/minecraft", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .send()
            .await?;

        let resp = self.check_status(resp).await?;
        Ok(resp.json::<MinecraftMeta>().await?)
    }

    pub async fn list_cli_tokens(&self) -> Result<Vec<CliTokenInfo>> {
        let url = format!("{}/api/cli/tokens", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        let resp = self.check_status(resp).await?;
        Ok(resp.json::<CliTokensResponse>().await?.tokens)
    }

    pub async fn create_cli_token(&self, name: &str) -> Result<String> {
        let url = format!("{}/api/cli/token", self.base_url);
        let resp = self
            .http
            .post(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .json(&serde_json::json!({ "name": name }))
            .send()
            .await?;

        let resp = self.check_status(resp).await?;
        Ok(resp.json::<CreateCliTokenResponse>().await?.token)
    }

    pub async fn revoke_cli_token(&self, token_id: &str) -> Result<()> {
        let url = format!("{}/api/cli/tokens/{token_id}", self.base_url);
        let resp = self
            .http
            .delete(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        self.check_status(resp).await?;
        Ok(())
    }

    pub async fn unlink_github(&self) -> Result<()> {
        let url = format!("{}/api/auth/github/unlink", self.base_url);
        let resp = self
            .http
            .post(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        self.check_status(resp).await?;
        Ok(())
    }

    pub async fn fetch_history(&self) -> Result<Vec<CloudPublishRecord>> {
        let url = format!("{}/api/cli/history", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?;

        let resp = self.check_status(resp).await?;
        Ok(resp.json::<CloudHistoryResponse>().await?.history)
    }

    async fn check_status(&self, resp: reqwest::Response) -> Result<reqwest::Response> {
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Unauthenticated);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: extract_api_error(body),
            });
        }
        Ok(resp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_json_error_field_or_falls_back_to_raw() {
        assert_eq!(
            extract_api_error(r#"{"error":"Invalid webhook URL"}"#.to_string()),
            "Invalid webhook URL"
        );
        assert_eq!(extract_api_error("plain error".to_string()), "plain error");
    }

    #[test]
    fn deserializes_target_response_wrapper() {
        let raw = r#"{
            "target": {
                "id": "tgt-1",
                "kind": "hangar",
                "enabled": true,
                "externalProjectId": "fraio/comet",
                "gameVersions": ["1.21.4"],
                "loaders": ["paper"],
                "dependencies": [],
                "loaderAssets": [],
                "platformVersions": {},
                "channel": "Release",
                "descriptionOverride": null
            }
        }"#;
        let parsed: TargetResponse = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.target.id, "tgt-1");
        assert_eq!(parsed.target.external_project_id, "fraio/comet");
        assert_eq!(parsed.target.channel.as_deref(), Some("Release"));
    }
}
