use std::fs;
use std::path::PathBuf;

use comet_core::{
    CliConfig, CometClient, MinecraftLoaders, MinecraftMeta, ProjectConfig, WhoamiResponse,
};
use gpui::Context;
use serde::{Deserialize, Serialize};

use crate::components::ToastKind;
use crate::route::Route;
use crate::runtime::{spawn_tokio, spawn_tokio_stream};
use crate::updater::{self, UpdateProgress};
use crate::web_auth;

use super::{CometApp, format_bytes};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct WorkspaceCache {
    pub account: WhoamiResponse,
    pub projects: Vec<ProjectConfig>,
}

fn cache_file_path() -> Option<PathBuf> {
    CliConfig::path()
        .ok()?
        .parent()
        .map(|dir| dir.join("desktop-cache.json"))
}

pub(super) fn load_workspace_cache() -> Option<WorkspaceCache> {
    let path = cache_file_path()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_workspace_cache(account: &WhoamiResponse, projects: &[ProjectConfig]) {
    let Some(path) = cache_file_path() else {
        return;
    };
    let sanitized: Vec<ProjectConfig> = projects
        .iter()
        .cloned()
        .map(|mut p| {
            for t in &mut p.targets {
                t.token.clear();
            }
            p
        })
        .collect();
    let payload = WorkspaceCache {
        account: account.clone(),
        projects: sanitized,
    };
    if let Ok(json) = serde_json::to_string(&payload) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, json);
    }
}

fn clear_workspace_cache() {
    if let Some(path) = cache_file_path() {
        let _ = fs::remove_file(path);
    }
}

pub(super) fn fallback_minecraft_meta() -> MinecraftMeta {
    MinecraftMeta {
        game_versions: vec![
            "1.21.5", "1.21.4", "1.21.3", "1.21.2", "1.21.1", "1.21", "1.20.6", "1.20.5", "1.20.4",
            "1.20.2", "1.20.1", "1.20",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        velocity_versions: vec![
            "4.3.1", "4.3.0", "4.2.1", "4.2.0", "4.1.1", "4.1.0", "4.0.0", "3.5", "3.4", "3.3",
            "3.2", "3.1", "3.0",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        waterfall_versions: vec![
            "1.21", "1.20", "1.19", "1.18", "1.17", "1.16", "1.15", "1.14",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        loaders: MinecraftLoaders {
            plugins: vec![
                "paper",
                "purpur",
                "spigot",
                "bukkit",
                "folia",
                "velocity",
                "waterfall",
                "bungeecord",
                "sponge",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            mods: vec!["fabric", "neoforge", "forge", "quilt", "liteloader", "rift"]
                .into_iter()
                .map(String::from)
                .collect(),
        },
    }
}

impl CometApp {
    pub(super) fn bootstrap(&mut self, cx: &mut Context<Self>) {
        let cfg = CliConfig::load().unwrap_or_default();
        let api_url = cfg.resolve_api_url();
        let Ok(token) = cfg.resolve_token() else {
            self.route = Route::Auth;
            self.check_for_updates(false, cx);
            cx.notify();
            return;
        };

        let hydrated_from_cache = if let Some(cached) = load_workspace_cache() {
            self.token = Some(token.clone());
            self.api_url = api_url.clone();
            self.account = Some(cached.account);
            self.projects = cached.projects;
            self.route = Route::Overview;
            self.workspace_loading = true;
            self.ensure_publish_selection(cx);
            true
        } else {
            false
        };

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            let (whoami_res, ws_res) = tokio::join!(client.whoami(), client.fetch_workspace());
            match (whoami_res, ws_res) {
                (Ok(account), Ok(ws)) => {
                    save_workspace_cache(&account, &ws.projects);
                    Ok(Some((token, api_url, account, ws)))
                }
                (Err(_), _) => Ok(None),
                (Ok(_), Err(err)) => Err(err.to_string()),
            }
        });

        cx.spawn(async move |this, cx| {
            let Ok(outcome) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.workspace_loading = false;
                match outcome {
                    Ok(Some((token, api_url, account, ws))) => {
                        this.token = Some(token);
                        this.api_url = api_url;
                        this.account = Some(account);
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        if !hydrated_from_cache {
                            this.route = Route::Overview;
                        }
                        this.ensure_publish_selection(cx);
                        this.ensure_minecraft_meta(cx);
                    }
                    Ok(None) => {
                        clear_workspace_cache();
                        this.token = None;
                        this.account = None;
                        this.projects.clear();
                        this.route = Route::Auth;
                    }
                    Err(err) => {
                        if hydrated_from_cache {
                            this.notify_toast(
                                ToastKind::Error,
                                format!("Background sync failed: {err}"),
                                cx,
                            );
                        } else {
                            this.auth_error = Some(err);
                            this.route = Route::Auth;
                        }
                    }
                }
                this.check_for_updates(false, cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if self.checking_updates || self.updating_app {
            return;
        }
        self.checking_updates = true;
        if manual {
            self.notify_toast(ToastKind::Info, "Checking for Comet Desktop updates...", cx);
        }

        let rx = spawn_tokio(async move { updater::check_for_update(manual).await });
        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.checking_updates = false;
                match res {
                    Ok(Some(update)) => {
                        let version = update.version.clone();
                        this.available_update = Some(update);
                        this.notify_toast(
                            ToastKind::Info,
                            format!("Comet Desktop v{version} is available!"),
                            cx,
                        );
                    }
                    Ok(None) => {
                        if manual {
                            this.notify_toast(
                                ToastKind::Success,
                                format!(
                                    "You're on the latest version (v{})",
                                    updater::CURRENT_VERSION
                                ),
                                cx,
                            );
                        }
                    }
                    Err(err) => {
                        if manual {
                            this.notify_toast(
                                ToastKind::Error,
                                format!("Update check failed: {err}"),
                                cx,
                            );
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn install_available_update(&mut self, cx: &mut Context<Self>) {
        if self.updating_app {
            return;
        }
        let Some(update) = self.available_update.clone() else {
            return;
        };
        self.updating_app = true;
        self.update_progress = Some(0.0);
        self.update_detail = Some("Connecting...".to_string());
        cx.notify();

        let mut rx = spawn_tokio_stream(move |tx| {
            Box::pin(async move {
                updater::download_and_install_stream(&update, tx).await;
            })
        });

        cx.spawn(async move |this, cx| {
            while let Some(ev) = rx.recv().await {
                let _ = this.update(cx, |this, cx| {
                    match ev {
                        UpdateProgress::Downloading {
                            downloaded,
                            total,
                            percent,
                        } => {
                            this.update_progress = Some(percent);
                            this.update_detail = Some(match total {
                                Some(t) if t > 0 => {
                                    format!("{} / {}", format_bytes(downloaded), format_bytes(t))
                                }
                                _ => format_bytes(downloaded),
                            });
                        }
                        UpdateProgress::Installing => {
                            this.update_progress = Some(1.0);
                            this.update_detail = Some("Installing & restarting...".to_string());
                        }
                        UpdateProgress::Done(exe_path) => {
                            this.updating_app = false;
                            if let Err(err) = updater::relaunch_and_exit(&exe_path) {
                                this.update_progress = None;
                                this.update_detail = None;
                                this.notify_toast(ToastKind::Error, err, cx);
                            }
                        }
                        UpdateProgress::Failed(err) => {
                            this.updating_app = false;
                            this.update_progress = None;
                            this.update_detail = None;
                            this.notify_toast(
                                ToastKind::Error,
                                format!("Update failed: {err}"),
                                cx,
                            );
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn start_browser_auth(&mut self, cx: &mut Context<Self>) {
        if self.auth_loading || self.web_auth_waiting {
            return;
        }
        self.auth_error = None;
        self.web_auth_waiting = true;
        let (cancel_tx, cancel_rx) = tokio::sync::oneshot::channel();
        self.web_auth_cancel = Some(cancel_tx);
        cx.notify();

        let api_url = self.api_url.clone();
        let rx = spawn_tokio(async move { web_auth::run_browser_login(api_url, cancel_rx).await });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.web_auth_waiting = false;
                this.web_auth_cancel = None;
                match res {
                    Ok(token) => {
                        this.connect_with_token(token, cx);
                    }
                    Err(err) => {
                        if err != "Browser sign-in cancelled." {
                            this.auth_error = Some(err);
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub fn cancel_browser_auth(&mut self, cx: &mut Context<Self>) {
        if let Some(tx) = self.web_auth_cancel.take() {
            let _ = tx.send(());
        }
        self.web_auth_waiting = false;
        cx.notify();
    }

    pub fn submit_auth_token(&mut self, cx: &mut Context<Self>) {
        if self.auth_loading {
            return;
        }
        let raw_token = self.auth_token_input.read(cx).value().trim().to_string();
        if raw_token.is_empty() {
            self.auth_error = Some("Please paste your Comet CLI token first.".to_string());
            cx.notify();
            return;
        }
        self.connect_with_token(raw_token, cx);
    }

    pub(super) fn connect_with_token(&mut self, raw_token: String, cx: &mut Context<Self>) {
        if self.auth_loading {
            return;
        }

        self.auth_loading = true;
        self.auth_error = None;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &raw_token);
            let (account_res, ws_res) = tokio::join!(client.whoami(), client.fetch_workspace());
            let account = account_res.map_err(|e| e.to_string())?;
            let ws = ws_res.map_err(|e| e.to_string())?;
            let mut cfg = CliConfig::load().unwrap_or_default();
            cfg.token = Some(raw_token.clone());
            cfg.save().map_err(|e| e.to_string())?;
            save_workspace_cache(&account, &ws.projects);
            Ok::<_, String>((raw_token, account, ws))
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.auth_loading = false;
                match res {
                    Ok((token, account, ws)) => {
                        this.token = Some(token);
                        this.account = Some(account.clone());
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        this.auth_error = None;
                        this.auth_token_input
                            .update(cx, |input, cx| input.clear(cx));
                        this.route = Route::Overview;
                        this.ensure_publish_selection(cx);
                        this.ensure_minecraft_meta(cx);
                        this.notify_toast(
                            ToastKind::Success,
                            format!("Signed in as @{}", account.username),
                            cx,
                        );
                    }
                    Err(err) => {
                        this.auth_error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        let mut cfg = CliConfig::load().unwrap_or_default();
        cfg.token = None;
        let _ = cfg.save();
        clear_workspace_cache();
        self.token = None;
        self.account = None;
        self.github_token = None;
        self.projects.clear();
        self.project_releases.clear();
        self.publish_repo = None;
        self.publish_selected_targets.clear();
        self.route = Route::Auth;
        self.notify_toast(ToastKind::Info, "Signed out of Comet", cx);
        cx.notify();
    }

    pub fn refresh_workspace(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else {
            return;
        };
        if self.workspace_loading {
            return;
        }
        self.workspace_loading = true;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client.fetch_workspace().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.workspace_loading = false;
                match res {
                    Ok(ws) => {
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        if let Some(account) = &this.account {
                            save_workspace_cache(account, &this.projects);
                        }
                        this.ensure_publish_selection(cx);
                        this.notify_toast(ToastKind::Success, "Workspace synced", cx);
                    }
                    Err(err) => {
                        this.notify_toast(ToastKind::Error, err, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn ensure_minecraft_meta(&mut self, cx: &mut Context<Self>) {
        if self.minecraft_meta_loaded {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        let api_url = self.api_url.clone();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client
                .fetch_minecraft_meta()
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Ok(meta) = res {
                    if !meta.game_versions.is_empty() {
                        this.minecraft_meta = meta;
                    }
                    this.minecraft_meta_loaded = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
