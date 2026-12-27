use comet_core::{CometClient, MinecraftLoaders, MinecraftMeta};
use gpui::Context;

use crate::components::ToastKind;
use crate::runtime::spawn_tokio;

use super::CometApp;
use super::auth::save_workspace_cache;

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
            let (whoami_res, ws_res, hist_res) = tokio::join!(
                client.whoami(),
                client.fetch_workspace(),
                client.fetch_history()
            );
            let ws = ws_res.map_err(|e| e.to_string())?;
            let account = whoami_res.ok();
            let history = hist_res.ok();
            Ok::<_, String>((account, ws, history))
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.workspace_loading = false;
                match res {
                    Ok((account_opt, ws, history_opt)) => {
                        if let Some(acc) = account_opt {
                            this.account = Some(acc);
                        }
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        if let Some(hist) = history_opt {
                            this.cloud_history = hist;
                        }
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

    pub fn refresh_cloud_history(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else {
            return;
        };
        let api_url = self.api_url.clone();
        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client.fetch_history().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Ok(hist) = res {
                    this.cloud_history = hist;
                    cx.notify();
                }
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
