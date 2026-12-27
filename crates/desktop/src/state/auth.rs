use std::fs;
use std::path::PathBuf;

use comet_core::{CliConfig, CometClient, ProjectConfig, WhoamiResponse};
use gpui::Context;
use serde::{Deserialize, Serialize};

use crate::components::ToastKind;
use crate::route::Route;
use crate::runtime::spawn_tokio;
use crate::web_auth;

use super::CometApp;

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

pub(super) fn save_workspace_cache(account: &WhoamiResponse, projects: &[ProjectConfig]) {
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
            let (whoami_res, ws_res, hist_res) = tokio::join!(
                client.whoami(),
                client.fetch_workspace(),
                client.fetch_history()
            );
            let history = hist_res.unwrap_or_default();
            match (whoami_res, ws_res) {
                (Ok(account), Ok(ws)) => {
                    save_workspace_cache(&account, &ws.projects);
                    Ok(Some((token, api_url, account, ws, history)))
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
                    Ok(Some((token, api_url, account, ws, history))) => {
                        this.token = Some(token);
                        this.api_url = api_url;
                        this.account = Some(account);
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        this.cloud_history = history;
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
            let (account_res, ws_res, hist_res) = tokio::join!(
                client.whoami(),
                client.fetch_workspace(),
                client.fetch_history()
            );
            let account = account_res.map_err(|e| e.to_string())?;
            let ws = ws_res.map_err(|e| e.to_string())?;
            let history = hist_res.unwrap_or_default();
            let mut cfg = CliConfig::load().unwrap_or_default();
            cfg.token = Some(raw_token.clone());
            cfg.save().map_err(|e| e.to_string())?;
            save_workspace_cache(&account, &ws.projects);
            Ok::<_, String>((raw_token, account, ws, history))
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.auth_loading = false;
                match res {
                    Ok((token, account, ws, history)) => {
                        this.token = Some(token);
                        this.account = Some(account.clone());
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        this.cloud_history = history;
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
        self.cloud_history.clear();
        self.cli_tokens.clear();
        self.project_releases.clear();
        self.publish_repo = None;
        self.publish_selected_targets.clear();
        self.route = Route::Auth;
        self.notify_toast(ToastKind::Info, "Signed out of Comet", cx);
        cx.notify();
    }

    pub fn connect_github(&mut self, cx: &mut Context<Self>) {
        let url = format!("{}/api/auth/github", self.api_url.trim_end_matches('/'));
        if let Err(err) = web_auth::open_browser(&url) {
            self.notify_toast(ToastKind::Error, err, cx);
        } else {
            self.notify_toast(
                ToastKind::Info,
                "Finish connecting GitHub in your browser, then click Sync.",
                cx,
            );
        }
    }

    pub fn unlink_github(&mut self, cx: &mut Context<Self>) {
        if self.unlinking_github {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        self.unlinking_github = true;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client.unlink_github().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.unlinking_github = false;
                match res {
                    Ok(()) => {
                        this.github_token = None;
                        if let Some(acc) = this.account.as_mut() {
                            acc.github_username = None;
                            acc.has_github_token = false;
                        }
                        if let Some(account) = &this.account {
                            save_workspace_cache(account, &this.projects);
                        }
                        this.notify_toast(ToastKind::Info, "GitHub account disconnected", cx);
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
}
