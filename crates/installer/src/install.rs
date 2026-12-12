use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "fraiocc/comet";
const TAG_PREFIX: &str = "desktop-v";
const ASSET_NAME: &str = "comet-desktop-windows-x86_64.exe";

#[cfg(comet_bundled_desktop)]
const EMBEDDED_DESKTOP: Option<&[u8]> = Some(include_bytes!(env!("COMET_DESKTOP_BIN")));

#[cfg(not(comet_bundled_desktop))]
const EMBEDDED_DESKTOP: Option<&[u8]> = None;

#[derive(Debug, Clone)]
pub struct InstallOptions {
    pub install_dir: PathBuf,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub create_desktop_shortcut: bool,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub create_start_menu_shortcut: bool,
    pub launch_after_install: bool,
}

#[derive(Debug, Clone)]
pub enum InstallProgress {
    Step { percent: f32, message: String },
    Finished { exe_path: PathBuf },
    Failed(String),
}

pub fn default_install_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local_app_data).join("Programs").join("Comet");
        }
    }
    std::env::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Comet")
}

pub fn has_embedded_binary() -> bool {
    EMBEDDED_DESKTOP.is_some()
}

pub async fn run_install(
    opts: InstallOptions,
    tx: tokio::sync::mpsc::UnboundedSender<InstallProgress>,
) {
    let emit = |percent: f32, msg: &str| {
        let _ = tx.send(InstallProgress::Step {
            percent,
            message: msg.to_string(),
        });
    };

    emit(0.10, "Preparing installation directory...");
    if let Err(err) = fs::create_dir_all(&opts.install_dir) {
        let _ = tx.send(InstallProgress::Failed(format!(
            "Failed to create folder {}: {err}",
            opts.install_dir.display()
        )));
        return;
    }

    let exe_name = if cfg!(windows) {
        "Comet.exe"
    } else {
        "comet-desktop"
    };
    let target_exe = opts.install_dir.join(exe_name);

    let binary_bytes: Vec<u8> = if let Some(embedded) = EMBEDDED_DESKTOP {
        emit(0.38, "Extracting Comet Desktop...");
        embedded.to_vec()
    } else {
        emit(0.25, "Fetching latest Comet Desktop release...");
        match download_latest_desktop().await {
            Ok(bytes) => {
                emit(0.55, "Installing Comet Desktop binary...");
                bytes
            }
            Err(err) => {
                let _ = tx.send(InstallProgress::Failed(err));
                return;
            }
        }
    };

    if let Err(err) = write_binary_atomic(&target_exe, &binary_bytes) {
        let _ = tx.send(InstallProgress::Failed(err));
        return;
    }

    emit(0.72, "Configuring shortcuts...");
    #[cfg(windows)]
    {
        if opts.create_desktop_shortcut
            && let Some(desktop_dir) = windows_desktop_dir()
        {
            let lnk = desktop_dir.join("Comet.lnk");
            if let Err(err) = create_windows_shortcut(&lnk, &target_exe, &opts.install_dir) {
                let _ = tx.send(InstallProgress::Failed(format!(
                    "Failed to create Desktop shortcut: {err}"
                )));
                return;
            }
        }

        if opts.create_start_menu_shortcut
            && let Some(start_menu_dir) = windows_start_menu_dir()
        {
            let folder = start_menu_dir.join("Comet");
            let _ = fs::create_dir_all(&folder);
            let lnk = folder.join("Comet.lnk");
            if let Err(err) = create_windows_shortcut(&lnk, &target_exe, &opts.install_dir) {
                let _ = tx.send(InstallProgress::Failed(format!(
                    "Failed to create Start Menu shortcut: {err}"
                )));
                return;
            }
        }

        emit(0.88, "Registering Comet in Windows Apps...");
        let _ = register_windows_uninstaller(&opts.install_dir, &target_exe);
    }

    emit(1.0, "Comet Desktop installed successfully!");
    let _ = tx.send(InstallProgress::Finished {
        exe_path: target_exe,
    });
}

fn write_binary_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let staged = target.with_extension("exe.new");
    fs::write(&staged, bytes).map_err(|e| format!("Failed writing Comet binary: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&staged, fs::Permissions::from_mode(0o755));
    }

    if target.exists() {
        let backup = target.with_extension("exe.old");
        let _ = fs::remove_file(&backup);
        fs::rename(target, &backup).map_err(|e| {
            let _ = fs::remove_file(&staged);
            format!("Comet appears to be running. Close Comet and try again ({e}).")
        })?;
        if let Err(err) = fs::rename(&staged, target) {
            let _ = fs::rename(&backup, target);
            let _ = fs::remove_file(&staged);
            return Err(format!("Failed finalizing install: {err}"));
        }
        let _ = fs::remove_file(&backup);
    } else {
        fs::rename(&staged, target).map_err(|e| format!("Failed finalizing install: {e}"))?;
    }

    Ok(())
}

pub fn launch_installed(exe: &Path) -> Result<(), String> {
    std::process::Command::new(exe)
        .spawn()
        .map_err(|e| format!("Failed to launch Comet: {e}"))?;
    Ok(())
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

async fn download_latest_desktop() -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .user_agent(format!("comet-setup/{APP_VERSION}"))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!("https://api.github.com/repos/{REPO}/releases?per_page=20");
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Could not reach GitHub Releases: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API returned HTTP {}", resp.status()));
    }

    let releases = resp
        .json::<Vec<GitHubRelease>>()
        .await
        .map_err(|e| format!("Invalid GitHub API response: {e}"))?;

    let asset = releases
        .into_iter()
        .filter(|r| !r.draft && !r.prerelease && r.tag_name.starts_with(TAG_PREFIX))
        .find_map(|r| {
            r.assets
                .into_iter()
                .find(|a| a.name.eq_ignore_ascii_case(ASSET_NAME))
        })
        .ok_or_else(|| "No Comet Desktop binary found in GitHub Releases yet.".to_string())?;

    let bin_resp = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !bin_resp.status().is_success() {
        return Err(format!("Download returned HTTP {}", bin_resp.status()));
    }

    let bytes = bin_resp
        .bytes()
        .await
        .map_err(|e| format!("Failed reading downloaded binary: {e}"))?;

    if bytes.is_empty() {
        return Err("Downloaded binary was empty.".to_string());
    }

    Ok(bytes.to_vec())
}

#[cfg(windows)]
fn windows_desktop_dir() -> Option<PathBuf> {
    std::env::var("USERPROFILE")
        .ok()
        .map(|p| PathBuf::from(p).join("Desktop"))
}

#[cfg(windows)]
fn windows_start_menu_dir() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .map(|p| PathBuf::from(p).join("Microsoft\\Windows\\Start Menu\\Programs"))
}

#[cfg(windows)]
fn ps_escape(path: &Path) -> String {
    path.display().to_string().replace('\'', "''")
}

#[cfg(windows)]
fn create_windows_shortcut(lnk: &Path, target: &Path, work_dir: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{lnk}'); \
         $s.TargetPath = '{target}'; \
         $s.WorkingDirectory = '{work}'; \
         $s.IconLocation = '{target},0'; \
         $s.Description = 'Comet Release Publisher'; \
         $s.Save()",
        lnk = ps_escape(lnk),
        target = ps_escape(target),
        work = ps_escape(work_dir),
    );

    let status = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if !status.success() {
        return Err(format!("PowerShell exited with status {status}"));
    }
    Ok(())
}

#[cfg(windows)]
fn register_windows_uninstaller(install_dir: &Path, target_exe: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let uninstall_cmd = install_dir.join("uninstall.cmd");
    let script_body = format!(
        "@echo off\r\n\
         taskkill /IM Comet.exe /F >nul 2>&1\r\n\
         del /F /Q \"%USERPROFILE%\\Desktop\\Comet.lnk\" >nul 2>&1\r\n\
         rmdir /S /Q \"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Comet\" >nul 2>&1\r\n\
         reg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Comet\" /f >nul 2>&1\r\n\
         start /B cmd /C \"ping 127.0.0.1 -n 2 >nul & rmdir /S /Q \\\"{dir}\\\"\"\r\n",
        dir = install_dir.display()
    );
    fs::write(&uninstall_cmd, script_body).map_err(|e| e.to_string())?;

    let reg_script = format!(
        "$k = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Comet'; \
         New-Item -Path $k -Force | Out-Null; \
         Set-ItemProperty -Path $k -Name 'DisplayName' -Value 'Comet'; \
         Set-ItemProperty -Path $k -Name 'Publisher' -Value 'Fraio'; \
         Set-ItemProperty -Path $k -Name 'DisplayVersion' -Value '{ver}'; \
         Set-ItemProperty -Path $k -Name 'InstallLocation' -Value '{dir}'; \
         Set-ItemProperty -Path $k -Name 'DisplayIcon' -Value '{exe},0'; \
         Set-ItemProperty -Path $k -Name 'UninstallString' -Value 'cmd.exe /C \"{uninst}\"'; \
         Set-ItemProperty -Path $k -Name 'NoModify' -Type DWord -Value 1; \
         Set-ItemProperty -Path $k -Name 'NoRepair' -Type DWord -Value 1",
        ver = APP_VERSION,
        dir = ps_escape(install_dir),
        exe = ps_escape(target_exe),
        uninst = ps_escape(&uninstall_cmd),
    );

    let _ = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &reg_script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status();

    Ok(())
}
