use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::api::CometClient;
use crate::error::{CometError, Result};

const DEFAULT_API_URL: &str = "https://comet.fraio.cc";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CliConfig {
    pub token: Option<String>,
}

impl CliConfig {
    pub fn path() -> Result<PathBuf> {
        let dir = dirs::home_dir()
            .ok_or_else(|| CometError::Config("could not locate home directory".to_string()))?
            .join(".comet");
        Ok(dir.join("config.toml"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&path)?;
        let cfg = toml::from_str(&raw).map_err(|e| CometError::Config(e.to_string()))?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let raw = toml::to_string_pretty(self).map_err(|e| CometError::Config(e.to_string()))?;
        fs::write(&path, raw)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn resolve_token(&self) -> Result<String> {
        if let Ok(env_token) = std::env::var("COMET_TOKEN")
            && !env_token.trim().is_empty()
        {
            return Ok(env_token);
        }
        self.token
            .clone()
            .filter(|t| !t.trim().is_empty())
            .ok_or(CometError::Unauthenticated)
    }

    pub fn resolve_api_url(&self) -> String {
        if let Ok(env_url) = std::env::var("COMET_API_URL")
            && !env_url.trim().is_empty()
        {
            return env_url.trim_end_matches('/').to_string();
        }
        DEFAULT_API_URL.to_string()
    }

    pub fn save_token(token: impl Into<String>) -> Result<Self> {
        let trimmed = token.into().trim().to_string();
        if trimmed.is_empty() {
            return Err(CometError::Config("token cannot be empty".to_string()));
        }
        let mut config = Self::load().unwrap_or_default();
        config.token = Some(trimmed);
        config.save()?;
        Ok(config)
    }

    pub fn clear_token() -> Result<()> {
        let mut config = Self::load().unwrap_or_default();
        config.token = None;
        config.save()
    }

    pub fn has_token(&self) -> bool {
        self.resolve_token().is_ok()
    }

    pub fn client(&self) -> Result<CometClient> {
        let token = self.resolve_token()?;
        Ok(CometClient::new(self.resolve_api_url(), token))
    }
}
