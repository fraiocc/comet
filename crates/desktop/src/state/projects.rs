use comet_core::{CometClient, GitHubClient, ProjectConfig, UpdateProjectRequest};
use gpui::Context;

use crate::components::ToastKind;
use crate::modals::ActiveModal;
use crate::route::Route;
use crate::runtime::spawn_tokio;

use super::CometApp;

impl CometApp {
    pub fn create_project(&mut self, cx: &mut Context<Self>) {
        if self.creating_project {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        let repo = self.new_repo_input.read(cx).value().trim().to_string();
        if !repo.contains('/') {
            self.notify_toast(
                ToastKind::Error,
                "Repository must be in owner/repo format",
                cx,
            );
            return;
        }
        let raw_name = self.new_name_input.read(cx).value().trim().to_string();
        let display_name = if raw_name.is_empty() {
            repo.split('/').nth(1).unwrap_or(&repo).to_string()
        } else {
            raw_name
        };
        let raw_pattern = self.new_pattern_input.read(cx).value().trim().to_string();
        let pattern = if raw_pattern.is_empty() {
            "*.jar".to_string()
        } else {
            raw_pattern
        };

        self.creating_project = true;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client
                .create_project(&repo, &display_name, &pattern)
                .await
                .map_err(|e| e.to_string())?;
            client.fetch_workspace().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.creating_project = false;
                match res {
                    Ok(ws) => {
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        this.active_modal = None;
                        this.new_repo_input.update(cx, |i, cx| i.clear(cx));
                        this.new_name_input.update(cx, |i, cx| i.clear(cx));
                        this.new_repo_search_input.update(cx, |i, cx| i.clear(cx));
                        this.notify_toast(ToastKind::Success, "Project created", cx);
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

    pub fn fetch_releases_for(&mut self, repo_full_name: String, cx: &mut Context<Self>) {
        if self.loading_releases_for.as_deref() == Some(repo_full_name.as_str()) {
            return;
        }
        self.loading_releases_for = Some(repo_full_name.clone());
        let gh_token = self.github_token.clone().or_else(|| {
            std::env::var("GITHUB_TOKEN")
                .ok()
                .filter(|t| !t.trim().is_empty())
        });
        let repo = repo_full_name.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let gh = GitHubClient::new(gh_token);
            gh.fetch_releases(&repo, 15)
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.loading_releases_for = None;
                match res {
                    Ok(releases) => {
                        if this.publish_repo.as_deref() == Some(repo_full_name.as_str())
                            && this.publish_release_tag.is_none()
                            && let Some(first) = releases.first()
                        {
                            this.publish_release_tag = Some(first.tag_name.clone());
                        }
                        this.project_releases.insert(repo_full_name, releases);
                    }
                    Err(err) => {
                        this.notify_toast(ToastKind::Error, format!("Releases: {err}"), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_new_project_modal(&mut self, cx: &mut Context<Self>) {
        self.new_repo_search_input.update(cx, |i, cx| i.clear(cx));
        self.new_repo_input.update(cx, |i, cx| i.clear(cx));
        self.new_name_input.update(cx, |i, cx| i.clear(cx));
        self.new_pattern_input
            .update(cx, |i, cx| i.set_value("*.jar", cx));
        self.github_repos_error = None;
        self.active_modal = Some(ActiveModal::NewProject);
        if self.github_repos.is_empty() && !self.loading_github_repos {
            self.load_github_repos(cx);
        }
        cx.notify();
    }

    pub fn load_github_repos(&mut self, cx: &mut Context<Self>) {
        if self.loading_github_repos {
            return;
        }
        self.loading_github_repos = true;
        self.github_repos_error = None;
        let gh_token = self.github_token.clone().or_else(|| {
            std::env::var("GITHUB_TOKEN")
                .ok()
                .filter(|t| !t.trim().is_empty())
        });
        cx.notify();

        let rx = spawn_tokio(async move {
            let gh = GitHubClient::new(gh_token);
            gh.list_user_repos().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.loading_github_repos = false;
                match res {
                    Ok(repos) => {
                        this.github_repos = repos;
                        this.github_repos_error = None;
                    }
                    Err(err) => {
                        this.github_repos_error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn sync_project_settings_inputs(
        &mut self,
        project: &ProjectConfig,
        cx: &mut Context<Self>,
    ) {
        self.settings_display_name_input
            .update(cx, |i, cx| i.set_value(project.display_name.clone(), cx));
        self.settings_asset_pattern_input
            .update(cx, |i, cx| i.set_value(project.asset_pattern.clone(), cx));
        self.settings_default_changelog_input.update(cx, |i, cx| {
            i.set_value(project.default_changelog.clone().unwrap_or_default(), cx)
        });
        self.settings_webhook_url_input.update(cx, |i, cx| {
            i.set_value(project.discord_webhook_url.clone().unwrap_or_default(), cx)
        });
    }

    pub fn save_project_settings(&mut self, project_id: String, cx: &mut Context<Self>) {
        if self.saving_project_settings {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        let display_name = self
            .settings_display_name_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let asset_pattern = self
            .settings_asset_pattern_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let default_changelog = self
            .settings_default_changelog_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let webhook_url = self
            .settings_webhook_url_input
            .read(cx)
            .value()
            .trim()
            .to_string();

        if display_name.is_empty() {
            self.notify_toast(ToastKind::Error, "Display Name cannot be empty", cx);
            return;
        }

        let req = UpdateProjectRequest {
            display_name: Some(display_name),
            asset_pattern: Some(if asset_pattern.is_empty() {
                "*.jar".to_string()
            } else {
                asset_pattern
            }),
            default_changelog: Some(default_changelog),
            discord_webhook_url: Some(webhook_url),
        };

        self.saving_project_settings = true;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client
                .update_project(&project_id, &req)
                .await
                .map_err(|e| e.to_string())?;
            client.fetch_workspace().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.saving_project_settings = false;
                match res {
                    Ok(ws) => {
                        this.github_token = ws.github_token;
                        this.projects = ws.projects;
                        this.notify_toast(ToastKind::Success, "Project settings saved", cx);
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

    pub fn send_test_webhook(&mut self, project_id: String, cx: &mut Context<Self>) {
        if self.testing_webhook {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        let raw_url = self
            .settings_webhook_url_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let url_opt = if raw_url.is_empty() {
            None
        } else {
            Some(raw_url)
        };

        self.testing_webhook = true;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client
                .test_webhook(&project_id, url_opt.as_deref())
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.testing_webhook = false;
                match res {
                    Ok(()) => {
                        this.notify_toast(ToastKind::Success, "Test webhook delivered", cx);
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

    pub fn confirm_delete_project(&mut self, project_id: String, cx: &mut Context<Self>) {
        if self.deleting_project {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        self.deleting_project = true;
        let api_url = self.api_url.clone();
        let pid = project_id.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client.delete_project(&pid).await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.deleting_project = false;
                match res {
                    Ok(()) => {
                        this.projects.retain(|p| p.id != project_id);
                        this.close_active_modal(cx);
                        this.route = Route::Overview;
                        this.notify_toast(ToastKind::Success, "Project deleted", cx);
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
