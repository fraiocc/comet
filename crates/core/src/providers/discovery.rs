use std::collections::{HashMap, HashSet};

use reqwest::header::{AUTHORIZATION, USER_AGENT};
use serde::{Deserialize, Serialize};

use crate::error::{CometError, Result};
use crate::models::{TargetDependency, TargetKind};

const MODRINTH_API_V2: &str = "https://api.modrinth.com/v2";
const MODRINTH_API_V3: &str = "https://api.modrinth.com/v3";
const HANGAR_API_V1: &str = "https://hangar.papermc.io/api/v1";
const CLI_USER_AGENT: &str = concat!("comet-cli/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProviderProjectOption {
    pub id: String,
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    pub project_type: String,
}

#[derive(Deserialize)]
struct ModrinthUser {
    id: String,
    username: String,
}

#[derive(Deserialize)]
struct ModrinthProject {
    id: String,
    slug: String,
    title: Option<String>,
    name: Option<String>,
    description: Option<String>,
    summary: Option<String>,
    project_type: Option<String>,
    #[serde(default)]
    project_types: Vec<String>,
}

#[derive(Deserialize)]
struct ModrinthOrg {
    id: String,
}

#[derive(Deserialize)]
struct HangarAuthResponse {
    token: String,
}

#[derive(Deserialize)]
struct HangarNamespace {
    owner: String,
    slug: String,
}

#[derive(Deserialize)]
struct HangarProject {
    name: String,
    description: Option<String>,
    namespace: HangarNamespace,
}

#[derive(Deserialize)]
struct HangarProjectsResponse {
    #[serde(default)]
    result: Vec<HangarProject>,
}

#[derive(Deserialize)]
struct JwtPayload {
    sub: Option<String>,
}

#[derive(Deserialize)]
struct ModrinthVersion {
    version_number: String,
    #[serde(default)]
    dependencies: Vec<ModrinthVersionDependency>,
}

#[derive(Deserialize)]
struct ModrinthVersionDependency {
    project_id: Option<String>,
    dependency_type: String,
}

#[derive(Deserialize)]
struct ModrinthProjectSummary {
    id: String,
    title: String,
}

#[derive(Deserialize)]
struct HangarVersionsResponse {
    #[serde(default)]
    result: Vec<HangarVersionItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HangarVersionItem {
    name: String,
    #[serde(default)]
    plugin_dependencies: HashMap<String, Vec<HangarDependencyItem>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HangarDependencyItem {
    name: String,
    required: bool,
    project_id: Option<u64>,
    external_url: Option<String>,
}

pub async fn fetch_provider_projects(
    kind: TargetKind,
    token: &str,
) -> Result<(Option<String>, Vec<ProviderProjectOption>)> {
    let token = token.trim();
    if token.is_empty() {
        return Err(CometError::Api {
            status: 400,
            message: "API token is required".to_string(),
        });
    }

    let http = crate::http::build_client(30);
    match kind {
        TargetKind::Modrinth => fetch_modrinth_projects(&http, token).await,
        TargetKind::Hangar => fetch_hangar_projects(&http, token).await,
        TargetKind::CurseForge => Err(CometError::Api {
            status: 400,
            message: "Project discovery is only supported for Modrinth and Hangar".to_string(),
        }),
    }
}

pub async fn fetch_latest_dependencies(
    kind: TargetKind,
    external_project_id: &str,
    token: Option<&str>,
) -> Result<(Option<String>, Vec<TargetDependency>)> {
    let external_project_id = external_project_id.trim();
    if external_project_id.is_empty() {
        return Err(CometError::Api {
            status: 400,
            message: "Project ID is required".to_string(),
        });
    }
    let resolved_token = token.map(str::trim).filter(|t| !t.is_empty());

    let http = crate::http::build_client(30);
    match kind {
        TargetKind::Modrinth => {
            fetch_modrinth_latest_dependencies(&http, external_project_id, resolved_token).await
        }
        TargetKind::Hangar => {
            fetch_hangar_latest_dependencies(&http, external_project_id, resolved_token).await
        }
        TargetKind::CurseForge => Err(CometError::Api {
            status: 400,
            message: "Dependency import is only supported for Modrinth and Hangar".to_string(),
        }),
    }
}

async fn fetch_modrinth_projects(
    http: &reqwest::Client,
    token: &str,
) -> Result<(Option<String>, Vec<ProviderProjectOption>)> {
    let user_resp = http
        .get(format!("{MODRINTH_API_V2}/user"))
        .header(USER_AGENT, CLI_USER_AGENT)
        .header(AUTHORIZATION, token)
        .send()
        .await?;

    let status = user_resp.status();
    if status.as_u16() == 401 || status.as_u16() == 403 {
        return Err(CometError::Api {
            status: 401,
            message: "Invalid Modrinth token or missing Read user data / Read projects scope"
                .to_string(),
        });
    }
    if !status.is_success() {
        return Err(CometError::Api {
            status: status.as_u16(),
            message: format!("Modrinth API error ({})", status.as_u16()),
        });
    }

    let mr_user = user_resp.json::<ModrinthUser>().await?;

    let (user_projects_res, orgs_res) = tokio::join!(
        http.get(format!("{MODRINTH_API_V2}/user/{}/projects", mr_user.id))
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, token)
            .send(),
        http.get(format!(
            "{MODRINTH_API_V3}/user/{}/organizations",
            mr_user.id
        ))
        .header(USER_AGENT, CLI_USER_AGENT)
        .header(AUTHORIZATION, token)
        .send(),
    );

    let mut seen = HashSet::new();
    let mut projects = Vec::new();
    let mut user_projects_ok = false;

    if let Ok(resp) = user_projects_res
        && resp.status().is_success()
    {
        user_projects_ok = true;
        let raw = resp
            .json::<Vec<ModrinthProject>>()
            .await
            .unwrap_or_default();
        append_modrinth_projects(&mut projects, &mut seen, raw);
    }

    if let Ok(resp) = orgs_res
        && resp.status().is_success()
        && let Ok(orgs) = resp.json::<Vec<ModrinthOrg>>().await
    {
        for org in orgs {
            if let Ok(org_resp) = http
                .get(format!(
                    "{MODRINTH_API_V3}/organization/{}/projects",
                    org.id
                ))
                .header(USER_AGENT, CLI_USER_AGENT)
                .header(AUTHORIZATION, token)
                .send()
                .await
                && org_resp.status().is_success()
            {
                let raw = org_resp
                    .json::<Vec<ModrinthProject>>()
                    .await
                    .unwrap_or_default();
                append_modrinth_projects(&mut projects, &mut seen, raw);
            }
        }
    }

    if !user_projects_ok && projects.is_empty() {
        return Err(CometError::Api {
            status: 502,
            message: "Failed to load Modrinth projects (check Read projects permission)"
                .to_string(),
        });
    }

    Ok((Some(mr_user.username), projects))
}

async fn fetch_hangar_projects(
    http: &reqwest::Client,
    token: &str,
) -> Result<(Option<String>, Vec<ProviderProjectOption>)> {
    let auth_resp = http
        .post(format!("{HANGAR_API_V1}/authenticate"))
        .header(USER_AGENT, CLI_USER_AGENT)
        .query(&[("apiKey", token)])
        .send()
        .await?;

    let status = auth_resp.status();
    if matches!(status.as_u16(), 400 | 401 | 403) {
        return Err(CometError::Api {
            status: 401,
            message: "Invalid Hangar API key".to_string(),
        });
    }
    if !status.is_success() {
        return Err(CometError::Api {
            status: status.as_u16(),
            message: format!("Hangar authentication error ({})", status.as_u16()),
        });
    }

    let auth = auth_resp.json::<HangarAuthResponse>().await?;
    let hangar_user = decode_jwt_sub(&auth.token).ok_or_else(|| CometError::Api {
        status: 502,
        message: "Could not resolve Hangar account".to_string(),
    })?;
    let auth_header = format!("HangarAuth {}", auth.token);

    let (member_res, orgs_res) = tokio::join!(
        http.get(format!("{HANGAR_API_V1}/projects"))
            .header(USER_AGENT, CLI_USER_AGENT)
            .header(AUTHORIZATION, &auth_header)
            .query(&[("member", hangar_user.as_str()), ("limit", "50")])
            .send(),
        http.get(format!(
            "{HANGAR_API_V1}/users/{}/organizations",
            hangar_user
        ))
        .header(USER_AGENT, CLI_USER_AGENT)
        .header(AUTHORIZATION, &auth_header)
        .send(),
    );

    let mut seen = HashSet::new();
    let mut projects = Vec::new();
    let mut member_ok = false;

    if let Ok(resp) = member_res
        && resp.status().is_success()
    {
        member_ok = true;
        let parsed = resp
            .json::<HangarProjectsResponse>()
            .await
            .unwrap_or(HangarProjectsResponse { result: Vec::new() });
        append_hangar_projects(&mut projects, &mut seen, parsed.result);
    }

    if let Ok(resp) = orgs_res
        && resp.status().is_success()
        && let Ok(orgs) = resp.json::<HashMap<String, serde_json::Value>>().await
    {
        for org_name in orgs.keys() {
            if let Ok(org_resp) = http
                .get(format!("{HANGAR_API_V1}/projects"))
                .header(USER_AGENT, CLI_USER_AGENT)
                .header(AUTHORIZATION, &auth_header)
                .query(&[("owner", org_name.as_str()), ("limit", "50")])
                .send()
                .await
                && org_resp.status().is_success()
            {
                let parsed = org_resp
                    .json::<HangarProjectsResponse>()
                    .await
                    .unwrap_or(HangarProjectsResponse { result: Vec::new() });
                append_hangar_projects(&mut projects, &mut seen, parsed.result);
            }
        }
    }

    if !member_ok && projects.is_empty() {
        return Err(CometError::Api {
            status: 502,
            message: "Failed to load Hangar projects".to_string(),
        });
    }

    Ok((Some(hangar_user), projects))
}

async fn fetch_modrinth_latest_dependencies(
    http: &reqwest::Client,
    external_project_id: &str,
    token: Option<&str>,
) -> Result<(Option<String>, Vec<TargetDependency>)> {
    let mut req = http
        .get(format!(
            "{MODRINTH_API_V2}/project/{external_project_id}/version"
        ))
        .header(USER_AGENT, CLI_USER_AGENT);
    if let Some(tok) = token {
        req = req.header(AUTHORIZATION, tok);
    }
    let resp = req.send().await?;
    if !resp.status().is_success() {
        return Err(CometError::Api {
            status: resp.status().as_u16(),
            message: "Could not load versions from Modrinth".to_string(),
        });
    }

    let versions = resp.json::<Vec<ModrinthVersion>>().await?;
    let Some(latest) = versions.into_iter().next() else {
        return Ok((None, Vec::new()));
    };

    let dep_ids: Vec<String> = latest
        .dependencies
        .iter()
        .filter_map(|d| d.project_id.clone())
        .filter(|id| !id.is_empty())
        .collect();

    let mut titles = HashMap::new();
    if !dep_ids.is_empty()
        && let Ok(ids_json) = serde_json::to_string(&dep_ids)
    {
        let mut meta_req = http
            .get(format!("{MODRINTH_API_V2}/projects"))
            .header(USER_AGENT, CLI_USER_AGENT)
            .query(&[("ids", ids_json)]);
        if let Some(tok) = token {
            meta_req = meta_req.header(AUTHORIZATION, tok);
        }
        if let Ok(meta_resp) = meta_req.send().await
            && meta_resp.status().is_success()
            && let Ok(list) = meta_resp.json::<Vec<ModrinthProjectSummary>>().await
        {
            for item in list {
                titles.insert(item.id, item.title);
            }
        }
    }

    let deps = normalize_modrinth_dependencies(&latest.dependencies, &titles);
    Ok((Some(latest.version_number), deps))
}

async fn fetch_hangar_latest_dependencies(
    http: &reqwest::Client,
    external_project_id: &str,
    token: Option<&str>,
) -> Result<(Option<String>, Vec<TargetDependency>)> {
    let mut auth_header = None;
    if let Some(api_key) = token
        && let Ok(auth_resp) = http
            .post(format!("{HANGAR_API_V1}/authenticate"))
            .header(USER_AGENT, CLI_USER_AGENT)
            .query(&[("apiKey", api_key)])
            .send()
            .await
        && auth_resp.status().is_success()
        && let Ok(auth) = auth_resp.json::<HangarAuthResponse>().await
    {
        auth_header = Some(format!("HangarAuth {}", auth.token));
    }

    let mut req = http
        .get(format!(
            "{HANGAR_API_V1}/projects/{external_project_id}/versions"
        ))
        .header(USER_AGENT, CLI_USER_AGENT)
        .query(&[("limit", "1")]);
    if let Some(header) = auth_header {
        req = req.header(AUTHORIZATION, header);
    }

    let resp = req.send().await?;
    if !resp.status().is_success() {
        return Err(CometError::Api {
            status: resp.status().as_u16(),
            message: "Could not load versions from Hangar".to_string(),
        });
    }

    let data = resp.json::<HangarVersionsResponse>().await?;
    let Some(latest) = data.result.into_iter().next() else {
        return Ok((None, Vec::new()));
    };

    let deps = normalize_hangar_dependencies(&latest.plugin_dependencies);
    Ok((Some(latest.name), deps))
}

fn append_modrinth_projects(
    out: &mut Vec<ProviderProjectOption>,
    seen: &mut HashSet<String>,
    raw: Vec<ModrinthProject>,
) {
    for p in raw {
        if !seen.insert(p.id.clone()) {
            continue;
        }
        let title = p.title.or(p.name).unwrap_or_else(|| p.slug.clone());
        let description = p.description.or(p.summary);
        let project_type = p
            .project_type
            .or_else(|| p.project_types.into_iter().next())
            .unwrap_or_else(|| "project".to_string());
        out.push(ProviderProjectOption {
            id: p.id,
            slug: p.slug,
            title,
            description,
            project_type,
        });
    }
}

fn append_hangar_projects(
    out: &mut Vec<ProviderProjectOption>,
    seen: &mut HashSet<String>,
    raw: Vec<HangarProject>,
) {
    for p in raw {
        let key = format!("{}/{}", p.namespace.owner, p.namespace.slug);
        if !seen.insert(key.clone()) {
            continue;
        }
        out.push(ProviderProjectOption {
            id: key.clone(),
            slug: key,
            title: p.name,
            description: p.description,
            project_type: "plugin".to_string(),
        });
    }
}

fn normalize_modrinth_dependencies(
    raw: &[ModrinthVersionDependency],
    titles: &HashMap<String, String>,
) -> Vec<TargetDependency> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for dep in raw {
        let Some(project_id) = dep.project_id.as_deref().filter(|id| !id.is_empty()) else {
            continue;
        };
        if !seen.insert(project_id.to_string()) {
            continue;
        }
        let name = titles
            .get(project_id)
            .cloned()
            .unwrap_or_else(|| project_id.to_string());
        out.push(TargetDependency {
            project_id: project_id.to_string(),
            name: Some(name),
            dependency_type: dep.dependency_type.clone(),
            external_url: None,
            hangar_project_id: None,
        });
    }
    out
}

fn normalize_hangar_dependencies(
    plugin_dependencies: &HashMap<String, Vec<HangarDependencyItem>>,
) -> Vec<TargetDependency> {
    let mut platforms: Vec<&String> = plugin_dependencies.keys().collect();
    platforms.sort();

    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for platform in platforms {
        if let Some(items) = plugin_dependencies.get(platform) {
            for dep in items {
                let key = dep.name.to_lowercase();
                if !seen.insert(key) {
                    continue;
                }
                out.push(TargetDependency {
                    project_id: dep.name.clone(),
                    name: Some(dep.name.clone()),
                    dependency_type: if dep.required { "required" } else { "optional" }.to_string(),
                    external_url: dep.external_url.clone(),
                    hangar_project_id: dep.project_id,
                });
            }
        }
    }
    out
}

fn decode_jwt_sub(jwt: &str) -> Option<String> {
    let payload_b64 = jwt.split('.').nth(1)?;
    let bytes = decode_base64url(payload_b64)?;
    let parsed: JwtPayload = serde_json::from_slice(&bytes).ok()?;
    parsed.sub.filter(|s| !s.trim().is_empty())
}

fn decode_base64url(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;

    for byte in input.bytes() {
        if byte == b'=' {
            break;
        }
        let val = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }

    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_jwt_sub_from_base64url_token() {
        // Header: {"alg":"HS256"}, Payload: {"sub":"FraioUser","exp":9999999999}
        let token = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJGcmFpb1VzZXIiLCJleHAiOjk5OTk5OTk5OTl9.sig";
        assert_eq!(decode_jwt_sub(token).as_deref(), Some("FraioUser"));
        assert_eq!(decode_jwt_sub("invalid-token"), None);
    }

    #[test]
    fn normalizes_modrinth_projects_and_deduplicates() {
        let raw: Vec<ModrinthProject> = serde_json::from_str(
            r#"[
                {"id": "p1", "slug": "comet", "title": "Comet", "description": "Publisher", "project_type": "plugin"},
                {"id": "p1", "slug": "comet", "title": "Comet Dup", "project_type": "plugin"},
                {"id": "p2", "slug": "nebula", "name": "Nebula", "summary": "Proxy", "project_types": ["mod"]}
            ]"#,
        )
        .unwrap();

        let mut out = Vec::new();
        let mut seen = HashSet::new();
        append_modrinth_projects(&mut out, &mut seen, raw);

        assert_eq!(out.len(), 2);
        assert_eq!(out[0].id, "p1");
        assert_eq!(out[0].title, "Comet");
        assert_eq!(out[0].project_type, "plugin");
        assert_eq!(out[1].id, "p2");
        assert_eq!(out[1].title, "Nebula");
        assert_eq!(out[1].description.as_deref(), Some("Proxy"));
        assert_eq!(out[1].project_type, "mod");
    }

    #[test]
    fn normalizes_hangar_projects() {
        let raw: HangarProjectsResponse = serde_json::from_str(
            r#"{
                "result": [
                    {
                        "name": "CometPlugin",
                        "description": "Paper plugin",
                        "namespace": {"owner": "fraio", "slug": "comet"}
                    }
                ]
            }"#,
        )
        .unwrap();

        let mut out = Vec::new();
        let mut seen = HashSet::new();
        append_hangar_projects(&mut out, &mut seen, raw.result);

        assert_eq!(out.len(), 1);
        assert_eq!(out[0].id, "fraio/comet");
        assert_eq!(out[0].slug, "fraio/comet");
        assert_eq!(out[0].title, "CometPlugin");
        assert_eq!(out[0].project_type, "plugin");
    }

    #[test]
    fn normalizes_modrinth_latest_dependencies() {
        let raw = vec![
            ModrinthVersionDependency {
                project_id: Some("abc".to_string()),
                dependency_type: "required".to_string(),
            },
            ModrinthVersionDependency {
                project_id: None,
                dependency_type: "optional".to_string(),
            },
            ModrinthVersionDependency {
                project_id: Some("abc".to_string()),
                dependency_type: "optional".to_string(),
            },
            ModrinthVersionDependency {
                project_id: Some("xyz".to_string()),
                dependency_type: "optional".to_string(),
            },
        ];
        let mut titles = HashMap::new();
        titles.insert("abc".to_string(), "PacketEvents".to_string());

        let deps = normalize_modrinth_dependencies(&raw, &titles);
        assert_eq!(deps.len(), 2);
        assert_eq!(deps[0].project_id, "abc");
        assert_eq!(deps[0].name.as_deref(), Some("PacketEvents"));
        assert_eq!(deps[0].dependency_type, "required");
        assert_eq!(deps[1].project_id, "xyz");
        assert_eq!(deps[1].name.as_deref(), Some("xyz"));
    }

    #[test]
    fn normalizes_hangar_latest_dependencies_preserving_external_url_and_project_id() {
        let parsed: HangarVersionsResponse = serde_json::from_str(
            r#"{
                "result": [
                    {
                        "name": "1.4.0",
                        "pluginDependencies": {
                            "PAPER": [
                                {
                                    "name": "PacketEvents",
                                    "required": true,
                                    "projectId": 4242,
                                    "externalUrl": null
                                },
                                {
                                    "name": "LuckPerms",
                                    "required": false,
                                    "projectId": null,
                                    "externalUrl": "https://luckperms.net"
                                }
                            ],
                            "VELOCITY": [
                                {
                                    "name": "packetevents",
                                    "required": true,
                                    "projectId": 4242,
                                    "externalUrl": null
                                }
                            ]
                        }
                    }
                ]
            }"#,
        )
        .unwrap();

        let deps = normalize_hangar_dependencies(&parsed.result[0].plugin_dependencies);
        assert_eq!(deps.len(), 2);
        assert_eq!(deps[0].project_id, "PacketEvents");
        assert_eq!(deps[0].dependency_type, "required");
        assert_eq!(deps[0].hangar_project_id, Some(4242));
        assert_eq!(deps[0].external_url, None);

        assert_eq!(deps[1].project_id, "LuckPerms");
        assert_eq!(deps[1].dependency_type, "optional");
        assert_eq!(deps[1].hangar_project_id, None);
        assert_eq!(
            deps[1].external_url.as_deref(),
            Some("https://luckperms.net")
        );
    }

    #[tokio::test]
    async fn rejects_curseforge_for_discovery_and_dependencies() {
        let err = fetch_provider_projects(TargetKind::CurseForge, "token")
            .await
            .unwrap_err();
        assert!(matches!(err, CometError::Api { status: 400, .. }));

        let err = fetch_latest_dependencies(TargetKind::CurseForge, "12345", None)
            .await
            .unwrap_err();
        assert!(matches!(err, CometError::Api { status: 400, .. }));
    }
}
