use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

const REPO: &str = "fraiocc/comet";
const TAG_PREFIX: &str = "desktop-v";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const CHECK_INTERVAL_SECS: u64 = 6 * 60 * 60;
const RETRY_AFTER_FAILURE_SECS: u64 = 30 * 60;

#[derive(Debug, Clone)]
pub struct DesktopUpdate {
    pub version: String,
    pub download_url: String,
}

#[derive(Debug, Clone)]
pub enum UpdateProgress {
    Downloading {
        downloaded: u64,
        total: Option<u64>,
        percent: f32,
    },
    Installing,
    Done(PathBuf),
    Failed(String),
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw
        .trim()
        .strip_prefix(TAG_PREFIX)
        .unwrap_or_else(|| raw.trim().trim_start_matches(['v', 'V']));
    let core = trimmed.split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn target_asset_name() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("comet-desktop-windows-x86_64.exe")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("comet-desktop-linux-x86_64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("comet-desktop-macos-aarch64")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some("comet-desktop-macos-x86_64")
    } else {
        None
    }
}

fn select_asset<'a>(assets: &'a [ReleaseAsset], expected: &str) -> Option<&'a ReleaseAsset> {
    assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(expected))
}

fn backup_path(exe: &Path) -> PathBuf {
    let mut os = exe.as_os_str().to_os_string();
    os.push(".old");
    PathBuf::from(os)
}

fn staging_path(exe: &Path) -> PathBuf {
    let mut os = exe.as_os_str().to_os_string();
    os.push(".new");
    PathBuf::from(os)
}

pub fn cleanup_previous_backup() {
    if let Ok(exe) = std::env::current_exe() {
        let old = backup_path(&exe);
        if old.exists() {
            let _ = fs::remove_file(old);
        }
    }
}

fn should_skip() -> bool {
    for key in ["COMET_NO_UPDATE", "CI"] {
        if std::env::var(key)
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

fn cache_path() -> Option<PathBuf> {
    comet_core::CliConfig::path()
        .ok()?
        .parent()
        .map(|dir| dir.join("desktop-update-check"))
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn checked_recently() -> bool {
    let Some(path) = cache_path() else {
        return false;
    };
    let Ok(content) = fs::read_to_string(path) else {
        return false;
    };
    let mut parts = content.split_whitespace();
    let Some(ts) = parts.next().and_then(|s| s.parse::<u64>().ok()) else {
        return false;
    };
    let failed = parts.next() == Some("err");
    let ttl = if failed {
        RETRY_AFTER_FAILURE_SECS
    } else {
        CHECK_INTERVAL_SECS
    };
    unix_now().saturating_sub(ts) < ttl
}

fn record_check(failed: bool) {
    let Some(path) = cache_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let payload = if failed {
        format!("{} err", unix_now())
    } else {
        format!("{} ok", unix_now())
    };
    let _ = fs::write(path, payload);
}

pub async fn check_for_update(force: bool) -> Result<Option<DesktopUpdate>, String> {
    cleanup_previous_backup();

    if !force && (should_skip() || checked_recently()) {
        return Ok(None);
    }

    let Some(expected_asset) = target_asset_name() else {
        return Ok(None);
    };

    let client = reqwest::Client::builder()
        .user_agent(format!("comet-desktop/{CURRENT_VERSION}"))
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!("https://api.github.com/repos/{REPO}/releases?per_page=20");
    let resp = client.get(&url).send().await.map_err(|e| {
        record_check(true);
        e.to_string()
    })?;

    if !resp.status().is_success() {
        record_check(true);
        return Err(format!("GitHub API returned HTTP {}", resp.status()));
    }

    let releases = resp.json::<Vec<GitHubRelease>>().await.map_err(|e| {
        record_check(true);
        e.to_string()
    })?;
    record_check(false);

    let best = releases
        .into_iter()
        .filter(|r| !r.draft && !r.prerelease && r.tag_name.starts_with(TAG_PREFIX))
        .filter(|r| is_newer(&r.tag_name, CURRENT_VERSION))
        .max_by_key(|r| parse_semver(&r.tag_name));

    let Some(release) = best else {
        return Ok(None);
    };

    let Some(asset) = select_asset(&release.assets, expected_asset) else {
        return Ok(None);
    };

    let version = release
        .tag_name
        .strip_prefix(TAG_PREFIX)
        .unwrap_or(&release.tag_name)
        .to_string();

    Ok(Some(DesktopUpdate {
        version,
        download_url: asset.browser_download_url.clone(),
    }))
}

pub async fn download_and_install_stream(
    update: &DesktopUpdate,
    tx: tokio::sync::mpsc::UnboundedSender<UpdateProgress>,
) {
    let result = download_and_install_inner(update, &tx).await;
    match result {
        Ok(path) => {
            let _ = tx.send(UpdateProgress::Done(path));
        }
        Err(err) => {
            let _ = tx.send(UpdateProgress::Failed(err));
        }
    }
}

async fn download_and_install_inner(
    update: &DesktopUpdate,
    tx: &tokio::sync::mpsc::UnboundedSender<UpdateProgress>,
) -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let staged = staging_path(&current_exe);
    let backup = backup_path(&current_exe);

    let client = reqwest::Client::builder()
        .user_agent(format!("comet-desktop/{CURRENT_VERSION}"))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;

    let mut resp = client
        .get(&update.download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Download returned HTTP {}", resp.status()));
    }

    let total = resp.content_length();
    let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut downloaded: u64 = 0;
    let mut last_emitted_pct: i32 = -1;

    let _ = tx.send(UpdateProgress::Downloading {
        downloaded: 0,
        total,
        percent: 0.0,
    });

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Failed reading update binary: {e}"))?
    {
        bytes.extend_from_slice(&chunk);
        downloaded += chunk.len() as u64;

        let percent = total
            .filter(|&t| t > 0)
            .map(|t| (downloaded as f32 / t as f32).clamp(0.0, 1.0))
            .unwrap_or(0.0);
        let pct_int = (percent * 100.0).round() as i32;
        if pct_int != last_emitted_pct || downloaded == total.unwrap_or(0) {
            last_emitted_pct = pct_int;
            let _ = tx.send(UpdateProgress::Downloading {
                downloaded,
                total,
                percent,
            });
        }
    }

    if bytes.is_empty() {
        return Err("Downloaded update binary was empty".to_string());
    }

    let _ = tx.send(UpdateProgress::Installing);
    fs::write(&staged, &bytes).map_err(|e| format!("Failed writing staged binary: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&staged, fs::Permissions::from_mode(0o755));
    }

    if backup.exists() {
        let _ = fs::remove_file(&backup);
    }

    fs::rename(&current_exe, &backup)
        .map_err(|e| format!("Failed moving current executable aside: {e}"))?;

    if let Err(err) = fs::rename(&staged, &current_exe) {
        let _ = fs::rename(&backup, &current_exe);
        let _ = fs::remove_file(&staged);
        return Err(format!("Failed installing updated binary: {err}"));
    }

    Ok(current_exe)
}

pub fn relaunch_and_exit(exe: &Path) -> Result<(), String> {
    std::process::Command::new(exe)
        .env("COMET_NO_UPDATE", "1")
        .spawn()
        .map_err(|e| format!("Failed to relaunch Comet: {e}"))?;
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_desktop_tags_and_semver() {
        assert_eq!(parse_semver("desktop-v0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_semver("desktop-v0.2.3"), Some((0, 2, 3)));
        assert_eq!(parse_semver("v1.0.4-rc.1"), Some((1, 0, 4)));
        assert_eq!(parse_semver("invalid"), None);
    }

    #[test]
    fn compares_versions_properly() {
        assert!(is_newer("desktop-v0.1.1", "0.1.0"));
        assert!(is_newer("desktop-v0.2.0", "0.1.9"));
        assert!(!is_newer("desktop-v0.1.0", "0.1.0"));
        assert!(!is_newer("desktop-v0.0.9", "0.1.0"));
    }

    #[test]
    fn selects_expected_asset() {
        let assets = vec![
            ReleaseAsset {
                name: "comet-desktop-linux-x86_64".into(),
                browser_download_url: "https://example.com/linux".into(),
            },
            ReleaseAsset {
                name: "comet-desktop-windows-x86_64.exe".into(),
                browser_download_url: "https://example.com/win.exe".into(),
            },
        ];
        let picked = select_asset(&assets, "comet-desktop-windows-x86_64.exe");
        assert_eq!(
            picked.map(|a| a.browser_download_url.as_str()),
            Some("https://example.com/win.exe")
        );
    }
}
