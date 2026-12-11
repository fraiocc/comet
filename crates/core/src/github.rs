use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::{Deserialize, Serialize};

use crate::error::{CometError, Result};
use crate::models::{ReleaseAsset, ReleaseInfo, TargetConfig};

const GITHUB_API_BASE: &str = "https://api.github.com";

#[derive(Deserialize)]
struct GitHubCommitItem {
    sha: String,
    commit: GitHubCommitDetail,
}

#[derive(Deserialize)]
struct GitHubCommitDetail {
    message: String,
}

#[derive(Deserialize)]
struct GitHubCompareResponse {
    commits: Vec<GitHubCommitItem>,
}

#[derive(Deserialize)]
struct GitHubTagRelease {
    tag_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GitHubRepoSummary {
    pub full_name: String,
    pub name: String,
    pub private: bool,
    #[serde(default)]
    pub description: Option<String>,
    pub html_url: String,
}

#[derive(Clone)]
pub struct GitHubClient {
    http: reqwest::Client,
    token: Option<String>,
}

impl GitHubClient {
    pub fn new(token: Option<String>) -> Self {
        Self {
            http: crate::http::build_client(120),
            token,
        }
    }

    pub async fn fetch_latest_release(&self, repo: &str) -> Result<ReleaseInfo> {
        let url = format!("{GITHUB_API_BASE}/repos/{repo}/releases/latest");
        self.get_release(&url, repo).await
    }

    pub async fn fetch_release_by_tag(&self, repo: &str, tag: &str) -> Result<ReleaseInfo> {
        let url = format!("{GITHUB_API_BASE}/repos/{repo}/releases/tags/{tag}");
        self.get_release(&url, repo).await
    }

    pub async fn fetch_releases(&self, repo: &str, limit: usize) -> Result<Vec<ReleaseInfo>> {
        let per_page = limit.clamp(1, 30);
        let url = format!("{GITHUB_API_BASE}/repos/{repo}/releases?per_page={per_page}");
        let resp = self.send_get(&url).await?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Api {
                status: 401,
                message: "GitHub token is expired or invalid — reconnect GitHub at https://comet.fraio.cc/dashboard (or set GITHUB_TOKEN)".to_string(),
            });
        }
        if status.as_u16() == 404 {
            return Err(CometError::ReleaseNotFound {
                repo: repo.to_string(),
            });
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }
        Ok(resp.json::<Vec<ReleaseInfo>>().await?)
    }

    pub async fn list_user_repos(&self) -> Result<Vec<GitHubRepoSummary>> {
        let has_token = self
            .token
            .as_deref()
            .is_some_and(|token| !token.trim().is_empty());
        if !has_token {
            return Err(CometError::Api {
                status: 401,
                message: "GitHub token is missing — connect GitHub at https://comet.fraio.cc/dashboard (or set GITHUB_TOKEN)".to_string(),
            });
        }

        let url = format!("{GITHUB_API_BASE}/user/repos?sort=updated&per_page=100");
        let resp = self.authed_get(&url).send().await?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Api {
                status: 401,
                message: "GitHub token is expired or invalid — reconnect GitHub at https://comet.fraio.cc/dashboard (or set GITHUB_TOKEN)".to_string(),
            });
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }

        Ok(resp.json::<Vec<GitHubRepoSummary>>().await?)
    }

    pub async fn download_asset(&self, repo: &str, asset: &ReleaseAsset) -> Result<Vec<u8>> {
        self.download_asset_with_progress(repo, asset, |_, _| {})
            .await
    }

    pub async fn download_asset_with_progress<F>(
        &self,
        repo: &str,
        asset: &ReleaseAsset,
        mut on_progress: F,
    ) -> Result<Vec<u8>>
    where
        F: FnMut(u64, u64),
    {
        let mut resp = if let Some(token) = &self.token {
            let api_url = format!(
                "{GITHUB_API_BASE}/repos/{repo}/releases/assets/{}",
                asset.id
            );
            self.http
                .get(api_url)
                .header(USER_AGENT, concat!("comet-cli/", env!("CARGO_PKG_VERSION")))
                .header(ACCEPT, "application/octet-stream")
                .header(AUTHORIZATION, format!("Bearer {token}"))
                .send()
                .await?
        } else {
            self.http
                .get(&asset.browser_download_url)
                .header(USER_AGENT, concat!("comet-cli/", env!("CARGO_PKG_VERSION")))
                .send()
                .await?
        };

        if resp.status().as_u16() == 401 && self.token.is_some() {
            resp = self
                .http
                .get(&asset.browser_download_url)
                .header(USER_AGENT, concat!("comet-cli/", env!("CARGO_PKG_VERSION")))
                .send()
                .await?;
        }

        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Api {
                status: 401,
                message: "GitHub token is expired or invalid — reconnect GitHub at https://comet.fraio.cc/dashboard".to_string(),
            });
        }
        if !status.is_success() {
            return Err(CometError::Api {
                status: status.as_u16(),
                message: format!("failed to download asset {}", asset.name),
            });
        }

        let total = resp.content_length().unwrap_or(asset.size);
        let mut buf = Vec::with_capacity(total.min(64 * 1024 * 1024) as usize);
        let mut downloaded = 0u64;
        while let Some(chunk) = resp.chunk().await? {
            buf.extend_from_slice(&chunk);
            downloaded += chunk.len() as u64;
            on_progress(downloaded, total);
        }
        Ok(buf)
    }

    pub async fn fetch_tag_commit_message(&self, repo: &str, tag: &str) -> Option<String> {
        let commit_url = format!("{GITHUB_API_BASE}/repos/{repo}/commits/{tag}");
        let resp = self.send_get(&commit_url).await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let commit = resp.json::<GitHubCommitItem>().await.ok()?;
        let msg = commit.commit.message.trim();
        if msg.is_empty() {
            None
        } else {
            Some(msg.to_string())
        }
    }

    pub async fn fetch_commit_changelog(&self, repo: &str, tag: &str) -> Option<String> {
        let tag_msg = self.fetch_tag_commit_message(repo, tag).await;
        if let Some(full_msg) = &tag_msg
            && full_msg.lines().count() > 1
        {
            return tag_msg;
        }

        let prev_tag = self.find_previous_tag(repo, tag).await;

        if let Some(prev) = prev_tag {
            let url = format!("{GITHUB_API_BASE}/repos/{repo}/compare/{prev}...{tag}");
            if let Ok(resp) = self.send_get(&url).await
                && resp.status().is_success()
                && let Ok(compare) = resp.json::<GitHubCompareResponse>().await
                && !compare.commits.is_empty()
            {
                let lines: Vec<String> = compare
                    .commits
                    .iter()
                    .rev()
                    .take(20)
                    .map(|c| {
                        let first_line = c.commit.message.lines().next().unwrap_or("").trim();
                        let short_sha = &c.sha[..c.sha.len().min(7)];
                        format!("- {first_line} (`{short_sha}`)")
                    })
                    .collect();
                if !lines.is_empty() {
                    return Some(lines.join("\n"));
                }
            }
        }

        tag_msg
    }

    async fn find_previous_tag(&self, repo: &str, current_tag: &str) -> Option<String> {
        let url = format!("{GITHUB_API_BASE}/repos/{repo}/releases?per_page=10");
        let resp = self.send_get(&url).await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let releases = resp.json::<Vec<GitHubTagRelease>>().await.ok()?;
        let pos = releases.iter().position(|r| r.tag_name == current_tag)?;
        releases.get(pos + 1).map(|r| r.tag_name.clone())
    }

    fn authed_get(&self, url: &str) -> reqwest::RequestBuilder {
        let mut req = self
            .http
            .get(url)
            .header(USER_AGENT, concat!("comet-cli/", env!("CARGO_PKG_VERSION")))
            .header(ACCEPT, "application/vnd.github+json");
        if let Some(token) = &self.token {
            req = req.header(AUTHORIZATION, format!("Bearer {token}"));
        }
        req
    }

    async fn send_get(&self, url: &str) -> Result<reqwest::Response> {
        let resp = self.authed_get(url).send().await?;
        if resp.status().as_u16() == 401 && self.token.is_some() {
            let anon = self
                .http
                .get(url)
                .header(USER_AGENT, concat!("comet-cli/", env!("CARGO_PKG_VERSION")))
                .header(ACCEPT, "application/vnd.github+json")
                .send()
                .await?;
            if anon.status().is_success() {
                return Ok(anon);
            }
        }
        Ok(resp)
    }

    async fn get_release(&self, url: &str, repo: &str) -> Result<ReleaseInfo> {
        let resp = self.send_get(url).await?;
        let status = resp.status();
        if status.as_u16() == 401 {
            return Err(CometError::Api {
                status: 401,
                message: "GitHub token is expired or invalid — reconnect GitHub at https://comet.fraio.cc/dashboard (or set GITHUB_TOKEN)".to_string(),
            });
        }
        if status.as_u16() == 404 {
            return Err(CometError::ReleaseNotFound {
                repo: repo.to_string(),
            });
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(CometError::Api {
                status: status.as_u16(),
                message: body,
            });
        }

        Ok(resp.json::<ReleaseInfo>().await?)
    }
}

pub fn match_asset<'a>(release: &'a ReleaseInfo, pattern: &str) -> Result<&'a ReleaseAsset> {
    match_asset_excluding(release, pattern, &[])
}

pub fn match_asset_excluding<'a>(
    release: &'a ReleaseInfo,
    pattern: &str,
    exclude: &[String],
) -> Result<&'a ReleaseAsset> {
    release
        .assets
        .iter()
        .find(|asset| {
            glob_match(pattern, &asset.name)
                && !exclude
                    .iter()
                    .any(|ex| !ex.trim().is_empty() && glob_match(ex, &asset.name))
        })
        .ok_or_else(|| CometError::AssetNotFound {
            tag: release.tag_name.clone(),
        })
}

pub fn glob_match(pattern: &str, name: &str) -> bool {
    let pat = pattern.trim().to_lowercase();
    let text = name.to_lowercase();
    if pat.is_empty() || pat == "*" {
        return true;
    }

    let parts: Vec<&str> = pat.split('*').collect();
    if parts.len() == 1 {
        return text == pat;
    }

    let first = parts[0];
    let last = parts[parts.len() - 1];
    if !text.starts_with(first) {
        return false;
    }

    let mut pos = first.len();
    for mid in &parts[1..parts.len() - 1] {
        if mid.is_empty() {
            continue;
        }
        match text[pos..].find(mid) {
            Some(idx) => pos += idx + mid.len(),
            None => return false,
        }
    }

    text.len() >= pos + last.len() && text[pos..].ends_with(last)
}

pub fn normalize_version(tag: &str) -> String {
    tag.strip_prefix('v').unwrap_or(tag).to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct PlannedAsset {
    pub asset: ReleaseAsset,
    pub loaders: Vec<String>,
}

pub fn plan_assets(
    target: &TargetConfig,
    release: &ReleaseInfo,
    main: &ReleaseAsset,
) -> Result<Vec<PlannedAsset>> {
    let mut claimed: Vec<String> = Vec::new();
    let mut extras = Vec::new();

    for entry in &target.loader_assets {
        let loaders: Vec<String> = target
            .loaders
            .iter()
            .filter(|l| {
                entry.loaders.iter().any(|e| e.eq_ignore_ascii_case(l))
                    && !claimed.iter().any(|c| c.eq_ignore_ascii_case(l))
            })
            .cloned()
            .collect();
        if loaders.is_empty() {
            continue;
        }

        let asset = match_asset(release, &entry.pattern)
            .map_err(|_| CometError::Publish {
                target: target.kind.to_string(),
                reason: format!(
                    "no asset in release {} matches '{}' (loaders: {})",
                    release.tag_name,
                    entry.pattern,
                    loaders.join(", ")
                ),
            })?
            .clone();

        claimed.extend(loaders.iter().cloned());
        extras.push(PlannedAsset { asset, loaders });
    }

    let main_loaders: Vec<String> = target
        .loaders
        .iter()
        .filter(|l| !claimed.iter().any(|c| c.eq_ignore_ascii_case(l)))
        .cloned()
        .collect();

    let mut planned = Vec::with_capacity(extras.len() + 1);
    if !main_loaders.is_empty() || extras.is_empty() {
        planned.push(PlannedAsset {
            asset: main.clone(),
            loaders: main_loaders,
        });
    }
    planned.extend(extras);
    Ok(planned)
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    if bytes < 1024 * 1024 {
        return format!("{:.1} KB", bytes as f64 / 1024.0);
    }
    format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_release() -> ReleaseInfo {
        ReleaseInfo {
            tag_name: "v1.2.0".to_string(),
            name: "v1.2.0".to_string(),
            body: "Initial release".to_string(),
            prerelease: false,
            draft: false,
            html_url: "https://github.com/org/repo/releases/tag/v1.2.0".to_string(),
            assets: vec![
                ReleaseAsset {
                    id: 1,
                    name: "my-plugin-1.2.0.jar".to_string(),
                    size: 1024,
                    browser_download_url: "https://example.com/plugin.jar".to_string(),
                },
                ReleaseAsset {
                    id: 2,
                    name: "checksums.txt".to_string(),
                    size: 64,
                    browser_download_url: "https://example.com/checksums.txt".to_string(),
                },
            ],
        }
    }

    #[test]
    fn matches_wildcard_suffix() {
        let release = sample_release();
        let asset = match_asset(&release, "*.jar").expect("should match jar");
        assert_eq!(asset.name, "my-plugin-1.2.0.jar");
    }

    #[test]
    fn matches_wildcard_prefix() {
        let release = sample_release();
        let asset = match_asset(&release, "checksums*").expect("should match prefix");
        assert_eq!(asset.name, "checksums.txt");
    }

    #[test]
    fn matches_exact_name() {
        let release = sample_release();
        let asset = match_asset(&release, "checksums.txt").expect("should match exact");
        assert_eq!(asset.id, 2);
    }

    #[test]
    fn returns_error_when_missing() {
        let release = sample_release();
        let err = match_asset(&release, "*.zip").unwrap_err();
        assert!(matches!(err, CometError::AssetNotFound { .. }));
    }

    #[test]
    fn matches_wildcards_in_the_middle() {
        assert!(glob_match(
            "my-plugin-*-velocity.jar",
            "my-plugin-1.2.0-velocity.jar"
        ));
        assert!(glob_match("*velocity*.jar", "MyPlugin-Velocity-1.0.jar"));
        assert!(!glob_match("*velocity*.jar", "my-plugin-1.2.0.jar"));
        assert!(!glob_match("a*a", "a"));
        assert!(glob_match("a*a", "aa"));
    }

    #[test]
    fn excludes_override_patterns_from_main_match() {
        let release = split_release();
        let picked = match_asset_excluding(&release, "*.jar", &["*velocity*".to_string()]).unwrap();
        assert_eq!(picked.name, "my-plugin-1.2.0.jar");
    }

    #[test]
    fn strips_v_prefix() {
        assert_eq!(normalize_version("v1.2.0"), "1.2.0");
        assert_eq!(normalize_version("1.2.0"), "1.2.0");
    }

    #[test]
    fn formats_byte_sizes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(1024 * 1024 * 3), "3.00 MB");
    }

    fn split_release() -> ReleaseInfo {
        let mut release = sample_release();
        release.assets.push(ReleaseAsset {
            id: 3,
            name: "my-plugin-velocity-1.2.0.jar".to_string(),
            size: 2048,
            browser_download_url: "https://example.com/velocity.jar".to_string(),
        });
        release
    }

    fn target_with(loaders: &[&str], assets: Vec<(&str, &[&str])>) -> TargetConfig {
        TargetConfig {
            id: String::new(),
            kind: crate::models::TargetKind::Hangar,
            enabled: true,
            external_project_id: "owner/plugin".to_string(),
            token: String::new(),
            game_versions: vec![],
            loaders: loaders.iter().map(|l| l.to_string()).collect(),
            dependencies: vec![],
            loader_assets: assets
                .into_iter()
                .map(|(pattern, ls)| crate::models::LoaderAsset {
                    pattern: pattern.to_string(),
                    loaders: ls.iter().map(|l| l.to_string()).collect(),
                })
                .collect(),
            platform_versions: std::collections::HashMap::new(),
            channel: None,
            description_override: None,
        }
    }

    #[test]
    fn plans_single_main_asset_without_overrides() {
        let release = split_release();
        let main = match_asset(&release, "my-plugin-1*.jar").unwrap().clone();
        let target = target_with(&["paper", "velocity"], vec![]);

        let planned = plan_assets(&target, &release, &main).unwrap();
        assert_eq!(planned.len(), 1);
        assert_eq!(planned[0].asset.name, "my-plugin-1.2.0.jar");
        assert_eq!(planned[0].loaders, vec!["paper", "velocity"]);
    }

    #[test]
    fn splits_velocity_jar_from_main_jar() {
        let release = split_release();
        let main = match_asset(&release, "my-plugin-1*.jar").unwrap().clone();
        let target = target_with(
            &["paper", "velocity"],
            vec![("my-plugin-velocity-*", &["VELOCITY"])],
        );

        let planned = plan_assets(&target, &release, &main).unwrap();
        assert_eq!(planned.len(), 2);
        assert_eq!(planned[0].asset.name, "my-plugin-1.2.0.jar");
        assert_eq!(planned[0].loaders, vec!["paper"]);
        assert_eq!(planned[1].asset.name, "my-plugin-velocity-1.2.0.jar");
        assert_eq!(planned[1].loaders, vec!["velocity"]);
    }

    #[test]
    fn skips_main_asset_when_all_loaders_are_overridden() {
        let release = split_release();
        let main = match_asset(&release, "my-plugin-1*.jar").unwrap().clone();
        let target = target_with(&["velocity"], vec![("my-plugin-velocity-*", &["velocity"])]);

        let planned = plan_assets(&target, &release, &main).unwrap();
        assert_eq!(planned.len(), 1);
        assert_eq!(planned[0].asset.name, "my-plugin-velocity-1.2.0.jar");
    }

    #[test]
    fn errors_when_override_pattern_matches_nothing() {
        let release = split_release();
        let main = match_asset(&release, "my-plugin-1*.jar").unwrap().clone();
        let target = target_with(&["paper", "velocity"], vec![("*-folia-*", &["velocity"])]);

        let err = plan_assets(&target, &release, &main).unwrap_err();
        assert!(matches!(err, CometError::Publish { .. }));
    }

    #[test]
    fn deserializes_github_repo_summary() {
        let raw = r#"[
            {
                "full_name": "fraio/comet",
                "name": "comet",
                "private": true,
                "description": "Minecraft release publisher",
                "html_url": "https://github.com/fraio/comet"
            },
            {
                "full_name": "fraio/public-plugin",
                "name": "public-plugin",
                "private": false,
                "description": null,
                "html_url": "https://github.com/fraio/public-plugin"
            }
        ]"#;
        let repos: Vec<GitHubRepoSummary> = serde_json::from_str(raw).unwrap();
        assert_eq!(repos.len(), 2);
        assert_eq!(repos[0].full_name, "fraio/comet");
        assert!(repos[0].private);
        assert_eq!(
            repos[0].description.as_deref(),
            Some("Minecraft release publisher")
        );
        assert!(!repos[1].private);
        assert!(repos[1].description.is_none());
    }

    #[tokio::test]
    async fn list_user_repos_errors_without_token() {
        let client = GitHubClient::new(None);
        let err = client.list_user_repos().await.unwrap_err();
        assert!(matches!(err, CometError::Api { status: 401, .. }));
    }
}
