use std::time::Duration;

use comet_core::{
    CometClient, CreateTargetRequest, TargetConfig, TargetKind, UpdateTargetRequest,
    fetch_latest_dependencies, fetch_provider_projects,
};
use gpui::Context;

use crate::components::{InputEvent, ToastKind};
use crate::modals::ActiveModal;
use crate::modals::target_editor::TargetEditorState;
use crate::runtime::{spawn_tokio, spawn_tokio_stream};

use super::{CometApp, PendingTargetDelete};

impl CometApp {
    pub fn toggle_target_enabled(
        &mut self,
        target_id: String,
        enabled: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(token) = self.token.clone() else {
            return;
        };
        if self.toggling_target.is_some() {
            return;
        }
        self.toggling_target = Some(target_id.clone());
        let api_url = self.api_url.clone();
        let tid = target_id.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client
                .set_target_enabled(&tid, enabled)
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.toggling_target = None;
                match res {
                    Ok(()) => {
                        for proj in &mut this.projects {
                            for target in &mut proj.targets {
                                if target.id == target_id {
                                    target.enabled = enabled;
                                }
                            }
                        }
                        let state_str = if enabled { "enabled" } else { "disabled" };
                        this.notify_toast(ToastKind::Success, format!("Target {state_str}"), cx);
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

    fn bind_target_editor(&mut self, editor: TargetEditorState, cx: &mut Context<Self>) {
        let subs = vec![
            cx.subscribe(
                &editor.provider_search_input,
                |_this, _input, _ev: &InputEvent, cx| cx.notify(),
            ),
            cx.subscribe(
                &editor.game_version_search_input,
                |_this, _input, _ev: &InputEvent, cx| cx.notify(),
            ),
        ];
        self._target_editor_subscriptions = subs;
        self.target_editor = Some(editor);
        self.active_modal = Some(ActiveModal::TargetEditor);
        self.ensure_minecraft_meta(cx);
        cx.notify();
    }

    pub fn open_create_target_modal(&mut self, project_id: String, cx: &mut Context<Self>) {
        let editor = TargetEditorState::new_create(project_id, cx);
        self.bind_target_editor(editor, cx);
    }

    pub fn open_edit_target_modal(
        &mut self,
        project_id: String,
        target: TargetConfig,
        cx: &mut Context<Self>,
    ) {
        let editor = TargetEditorState::from_existing(project_id, &target, cx);
        self.bind_target_editor(editor, cx);
    }

    pub fn load_provider_projects(&mut self, cx: &mut Context<Self>) {
        let Some(ed) = self.target_editor.as_mut() else {
            return;
        };
        if ed.loading_provider_projects {
            return;
        }
        let kind = ed.kind;
        let token = ed.token_input.read(cx).value().trim().to_string();
        if token.is_empty() {
            ed.provider_projects_error =
                Some("Paste your platform API token first to load projects.".to_string());
            cx.notify();
            return;
        }
        ed.loading_provider_projects = true;
        ed.provider_projects_error = None;
        cx.notify();

        let rx = spawn_tokio(async move {
            fetch_provider_projects(kind, &token)
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(ed) = this.target_editor.as_mut() {
                    ed.loading_provider_projects = false;
                    match res {
                        Ok((username, projects)) => {
                            ed.provider_username = username;
                            ed.provider_projects = projects;
                            ed.provider_projects_error = None;
                            if !ed.provider_projects.is_empty() {
                                ed.manual_id_mode = false;
                            }
                        }
                        Err(err) => {
                            ed.provider_projects_error = Some(err);
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn load_latest_target_dependencies(&mut self, cx: &mut Context<Self>) {
        let Some(ed) = self.target_editor.as_mut() else {
            return;
        };
        if ed.loading_latest_deps {
            return;
        }
        let kind = ed.kind;
        let ext_id = ed
            .external_project_id_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if ext_id.is_empty() {
            self.notify_toast(
                ToastKind::Error,
                "Select or enter a target Project ID first",
                cx,
            );
            return;
        }
        let token_raw = ed.token_input.read(cx).value().trim().to_string();
        let token_opt = if token_raw.is_empty() {
            None
        } else {
            Some(token_raw)
        };
        ed.loading_latest_deps = true;
        cx.notify();

        let rx = spawn_tokio(async move {
            fetch_latest_dependencies(kind, &ext_id, token_opt.as_deref())
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(ed) = this.target_editor.as_mut() {
                    ed.loading_latest_deps = false;
                    match res {
                        Ok((ver, deps)) => {
                            let count = deps.len();
                            ed.dependencies = deps;
                            let suffix = ver.map(|v| format!(" (from {v})")).unwrap_or_default();
                            this.notify_toast(
                                ToastKind::Success,
                                format!("Loaded {count} dependencies{suffix}"),
                                cx,
                            );
                        }
                        Err(err) => {
                            this.notify_toast(ToastKind::Error, err, cx);
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn save_target_editor(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else {
            return;
        };
        let Some(ed) = self.target_editor.as_mut() else {
            return;
        };
        if ed.saving {
            return;
        }
        let ext_id = ed
            .external_project_id_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if ext_id.is_empty() {
            self.notify_toast(ToastKind::Error, "Target Project ID is required", cx);
            return;
        }
        let platform_token = ed.token_input.read(cx).value().trim().to_string();
        let editing_id = ed.editing_target_id.clone();
        if editing_id.is_none() && platform_token.is_empty() {
            self.notify_toast(ToastKind::Error, "Platform API token is required", cx);
            return;
        }

        let project_id = ed.project_id.clone();
        let kind = ed.kind;
        let enabled = ed.enabled;
        let game_versions = ed.selected_game_versions.clone();
        let loaders = ed.selected_loaders.clone();
        let dependencies = ed.dependencies.clone();
        let loader_assets = ed.loader_assets.clone();
        let platform_versions = ed.build_platform_versions();
        let channel = if kind == TargetKind::Hangar {
            Some(ed.channel.clone())
        } else {
            None
        };
        let desc_raw = ed
            .description_override_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let description_override = if desc_raw.is_empty() {
            None
        } else {
            Some(desc_raw)
        };

        ed.saving = true;
        let api_url = self.api_url.clone();
        let is_edit = editing_id.is_some();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            if let Some(target_id) = editing_id {
                let req = UpdateTargetRequest {
                    enabled: Some(enabled),
                    external_project_id: Some(ext_id),
                    token: if platform_token.is_empty() {
                        None
                    } else {
                        Some(platform_token)
                    },
                    game_versions: Some(game_versions),
                    loaders: Some(loaders),
                    dependencies: Some(dependencies),
                    loader_assets: Some(loader_assets),
                    platform_versions: Some(platform_versions),
                    channel,
                    description_override,
                };
                client
                    .update_target(&target_id, &req)
                    .await
                    .map_err(|e| e.to_string())?;
            } else {
                let req = CreateTargetRequest {
                    kind,
                    enabled,
                    external_project_id: ext_id,
                    token: platform_token,
                    game_versions,
                    loaders,
                    dependencies,
                    loader_assets,
                    platform_versions,
                    channel,
                    description_override,
                };
                client
                    .create_target(&project_id, &req)
                    .await
                    .map_err(|e| e.to_string())?;
            }
            client.fetch_workspace().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(ws) => {
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        this.close_active_modal(cx);
                        this.notify_toast(
                            ToastKind::Success,
                            if is_edit {
                                "Target updated"
                            } else {
                                "Target created"
                            },
                            cx,
                        );
                    }
                    Err(err) => {
                        if let Some(ed) = this.target_editor.as_mut() {
                            ed.saving = false;
                        }
                        this.notify_toast(ToastKind::Error, err, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn begin_delete_target_with_undo(
        &mut self,
        project_id: String,
        target_id: String,
        cx: &mut Context<Self>,
    ) {
        // Commit any already-pending deletion immediately so nothing is lost.
        if let Some(prev) = self.pending_target_delete.take() {
            self.commit_target_delete(prev, cx);
        }

        let removed = self
            .projects
            .iter_mut()
            .find(|p| p.id == project_id)
            .and_then(|proj| {
                let idx = proj.targets.iter().position(|t| t.id == target_id)?;
                Some((idx, proj.targets.remove(idx)))
            });

        self.close_active_modal(cx);

        let Some((index, target)) = removed else {
            return;
        };

        self.undo_delete_seq += 1;
        let seq = self.undo_delete_seq;
        self.pending_target_delete = Some(PendingTargetDelete {
            seq,
            project_id,
            target,
            index,
            remaining_secs: 3,
        });
        cx.notify();

        let mut rx = spawn_tokio_stream(move |tx| {
            Box::pin(async move {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let _ = tx.send(2u8);
                tokio::time::sleep(Duration::from_secs(1)).await;
                let _ = tx.send(1u8);
                tokio::time::sleep(Duration::from_secs(1)).await;
                let _ = tx.send(0u8);
            })
        });

        cx.spawn(async move |this, cx| {
            while let Some(rem) = rx.recv().await {
                let done = this
                    .update(cx, |this, cx| {
                        let matches = this
                            .pending_target_delete
                            .as_ref()
                            .is_some_and(|p| p.seq == seq);
                        if !matches {
                            return true;
                        }
                        if rem == 0 {
                            if let Some(pending) = this.pending_target_delete.take() {
                                this.commit_target_delete(pending, cx);
                            }
                            cx.notify();
                            return true;
                        }
                        if let Some(pending) = this.pending_target_delete.as_mut() {
                            pending.remaining_secs = rem;
                        }
                        cx.notify();
                        false
                    })
                    .unwrap_or(true);
                if done {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn undo_delete_target(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_target_delete.take() else {
            return;
        };
        if let Some(proj) = self
            .projects
            .iter_mut()
            .find(|p| p.id == pending.project_id)
        {
            let idx = pending.index.min(proj.targets.len());
            proj.targets.insert(idx, pending.target);
        }
        self.notify_toast(ToastKind::Info, "Target deletion cancelled", cx);
        cx.notify();
    }

    fn commit_target_delete(&mut self, pending: PendingTargetDelete, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else {
            return;
        };
        let api_url = self.api_url.clone();
        let target_id = pending.target.id.clone();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client
                .delete_target(&target_id)
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(()) => {
                        this.notify_toast(ToastKind::Success, "Target deleted", cx);
                    }
                    Err(err) => {
                        if let Some(proj) = this
                            .projects
                            .iter_mut()
                            .find(|p| p.id == pending.project_id)
                        {
                            let idx = pending.index.min(proj.targets.len());
                            proj.targets.insert(idx, pending.target);
                        }
                        this.notify_toast(ToastKind::Error, err, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
