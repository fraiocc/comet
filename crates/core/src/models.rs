use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetKind {
    Modrinth,
    Hangar,
    #[serde(rename = "curseforge")]
    CurseForge,
}

impl std::fmt::Display for TargetKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Modrinth => write!(f, "modrinth"),
            Self::Hangar => write!(f, "hangar"),
            Self::CurseForge => write!(f, "curseforge"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum VersionType {
    #[default]
    Release,
    Beta,
    Alpha,
}

impl std::fmt::Display for VersionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Release => write!(f, "release"),
            Self::Beta => write!(f, "beta"),
            Self::Alpha => write!(f, "alpha"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectConfig {
    pub id: String,
    pub repo_full_name: String,
    pub display_name: String,
    pub asset_pattern: String,
    pub default_changelog: Option<String>,
    #[serde(default)]
    pub discord_webhook_url: Option<String>,
    pub targets: Vec<TargetConfig>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_pattern: Option<String>,
    pub default_changelog: Option<String>,
    pub discord_webhook_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TargetDependency {
    pub project_id: String,
    pub name: Option<String>,
    pub dependency_type: String,
    #[serde(default)]
    pub external_url: Option<String>,
    #[serde(default)]
    pub hangar_project_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LoaderAsset {
    pub pattern: String,
    pub loaders: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetConfig {
    #[serde(default)]
    pub id: String,
    pub kind: TargetKind,
    pub enabled: bool,
    pub external_project_id: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<TargetDependency>,
    #[serde(default)]
    pub loader_assets: Vec<LoaderAsset>,
    #[serde(default)]
    pub platform_versions: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default)]
    pub description_override: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateTargetRequest {
    pub kind: TargetKind,
    pub enabled: bool,
    pub external_project_id: String,
    pub token: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<TargetDependency>,
    #[serde(default)]
    pub loader_assets: Vec<LoaderAsset>,
    #[serde(default)]
    pub platform_versions: HashMap<String, Vec<String>>,
    pub channel: Option<String>,
    pub description_override: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTargetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_versions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loaders: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<Vec<TargetDependency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_assets: Option<Vec<LoaderAsset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_versions: Option<HashMap<String, Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_override: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftLoaders {
    #[serde(default)]
    pub plugins: Vec<String>,
    #[serde(default)]
    pub mods: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftMeta {
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub velocity_versions: Vec<String>,
    #[serde(default)]
    pub waterfall_versions: Vec<String>,
    #[serde(default)]
    pub loaders: MinecraftLoaders,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub prerelease: bool,
    pub draft: bool,
    pub html_url: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub id: u64,
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
}

#[derive(Debug, Clone)]
pub struct PublishFile {
    pub name: String,
    pub bytes: Vec<u8>,
    pub loaders: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct PublishRequest {
    pub repo_full_name: String,
    pub release: ReleaseInfo,
    pub files: Vec<PublishFile>,
    pub version_number: String,
    pub version_type: VersionType,
    pub changelog: String,
    pub target: TargetConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishResult {
    pub target: TargetKind,
    pub version_id: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishResultItem {
    pub kind: String,
    pub external_project_id: String,
    pub status: String,
    pub url: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordHistoryRequest {
    pub project_id: String,
    pub release_tag: String,
    pub asset_name: String,
    pub source: String,
    pub results: Vec<PublishResultItem>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_update_project_request_camel_case() {
        let req = UpdateProjectRequest {
            display_name: Some("My Plugin".to_string()),
            asset_pattern: Some("*.jar".to_string()),
            default_changelog: Some("Bug fixes".to_string()),
            discord_webhook_url: None,
        };
        let value = serde_json::to_value(&req).unwrap();
        assert_eq!(value["displayName"], "My Plugin");
        assert_eq!(value["assetPattern"], "*.jar");
        assert_eq!(value["defaultChangelog"], "Bug fixes");
        assert!(value["discordWebhookUrl"].is_null());
    }

    #[test]
    fn serializes_create_target_request_camel_case() {
        let mut platform_versions = HashMap::new();
        platform_versions.insert("VELOCITY".to_string(), vec!["3.4".to_string()]);
        let req = CreateTargetRequest {
            kind: TargetKind::Hangar,
            enabled: true,
            external_project_id: "fraio/comet".to_string(),
            token: "secret-key".to_string(),
            game_versions: vec!["1.21.4".to_string()],
            loaders: vec!["paper".to_string(), "velocity".to_string()],
            dependencies: vec![TargetDependency {
                project_id: "LuckPerms".to_string(),
                name: Some("LuckPerms".to_string()),
                dependency_type: "optional".to_string(),
                external_url: Some("https://luckperms.net".to_string()),
                hangar_project_id: None,
            }],
            loader_assets: vec![LoaderAsset {
                pattern: "*-velocity*.jar".to_string(),
                loaders: vec!["velocity".to_string()],
            }],
            platform_versions,
            channel: Some("Release".to_string()),
            description_override: None,
        };

        let value = serde_json::to_value(&req).unwrap();
        assert_eq!(value["kind"], "hangar");
        assert_eq!(value["enabled"], true);
        assert_eq!(value["externalProjectId"], "fraio/comet");
        assert_eq!(value["token"], "secret-key");
        assert_eq!(value["gameVersions"], serde_json::json!(["1.21.4"]));
        assert_eq!(value["loaders"], serde_json::json!(["paper", "velocity"]));
        assert_eq!(
            value["dependencies"][0]["externalUrl"],
            "https://luckperms.net"
        );
        assert_eq!(value["loaderAssets"][0]["pattern"], "*-velocity*.jar");
        assert_eq!(
            value["platformVersions"]["VELOCITY"],
            serde_json::json!(["3.4"])
        );
        assert_eq!(value["channel"], "Release");
        assert!(value["descriptionOverride"].is_null());
    }

    #[test]
    fn serializes_partial_update_target_request_omitting_none_fields() {
        let req = UpdateTargetRequest {
            enabled: Some(false),
            ..Default::default()
        };
        let value = serde_json::to_value(&req).unwrap();
        assert_eq!(value, serde_json::json!({ "enabled": false }));
    }

    #[test]
    fn deserializes_minecraft_meta() {
        let raw = r#"{
            "gameVersions": ["1.21.5", "1.21.4"],
            "velocityVersions": ["3.4", "3.3"],
            "waterfallVersions": ["1.21", "1.20"],
            "loaders": {
                "plugins": ["paper", "velocity"],
                "mods": ["fabric", "neoforge"]
            }
        }"#;
        let meta: MinecraftMeta = serde_json::from_str(raw).unwrap();
        assert_eq!(meta.game_versions, vec!["1.21.5", "1.21.4"]);
        assert_eq!(meta.velocity_versions, vec!["3.4", "3.3"]);
        assert_eq!(meta.waterfall_versions, vec!["1.21", "1.20"]);
        assert_eq!(meta.loaders.plugins, vec!["paper", "velocity"]);
        assert_eq!(meta.loaders.mods, vec!["fabric", "neoforge"]);
    }

    #[test]
    fn deserializes_target_config_without_token() {
        let raw = r#"{
            "id": "t-1",
            "kind": "modrinth",
            "enabled": true,
            "externalProjectId": "abc123",
            "gameVersions": ["1.21.4"],
            "loaders": ["paper"]
        }"#;
        let target: TargetConfig = serde_json::from_str(raw).unwrap();
        assert_eq!(target.id, "t-1");
        assert_eq!(target.kind, TargetKind::Modrinth);
        assert_eq!(target.token, "");
        assert_eq!(target.game_versions, vec!["1.21.4"]);
    }
}
