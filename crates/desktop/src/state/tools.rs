use std::path::PathBuf;

use comet_core::{
    CliConfig, GitHubClient, LocalHistoryStore, generate_from_git, inspect_file, run_doctor,
    validate_project,
};
use gpui::Context;

use crate::components::ToastKind;
use crate::runtime::spawn_tokio;

use super::CometApp;

impl CometApp {
    pub fn browse_inspect_jar(&mut self, cx: &mut Context<Self>) {
        let rx = spawn_tokio(async move {
            rfd::FileDialog::new()
                .add_filter("Java Archives", &["jar", "zip"])
                .pick_file()
        });

        cx.spawn(async move |this, cx| {
            let Ok(Some(path)) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.inspect_path_input
                    .update(cx, |i, cx| i.set_value(path.display().to_string(), cx));
                this.run_inspect_jar(cx);
            });
        })
        .detach();
    }

    pub fn run_inspect_jar(&mut self, cx: &mut Context<Self>) {
        let raw = self.inspect_path_input.read(cx).value().trim().to_string();
        if raw.is_empty() {
            self.inspect_error = Some("Enter or pick a .jar file path first.".to_string());
            cx.notify();
            return;
        }
        let path = PathBuf::from(raw);
        match inspect_file(&path) {
            Ok(meta) => {
                self.inspect_result = Some(meta);
                self.inspect_error = None;
            }
            Err(err) => {
                self.inspect_result = None;
                self.inspect_error = Some(err.to_string());
            }
        }
        cx.notify();
    }

    pub fn browse_changelog_repo(&mut self, cx: &mut Context<Self>) {
        let rx = spawn_tokio(async move { rfd::FileDialog::new().pick_folder() });

        cx.spawn(async move |this, cx| {
            let Ok(Some(dir)) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.changelog_repo_input
                    .update(cx, |i, cx| i.set_value(dir.display().to_string(), cx));
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_generate_changelog(&mut self, cx: &mut Context<Self>) {
        let repo_raw = self
            .changelog_repo_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let from_raw = self
            .changelog_from_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let to_raw = self.changelog_to_input.read(cx).value().trim().to_string();
        let include_chores = self.changelog_include_chores;

        let dir = if repo_raw.is_empty() {
            None
        } else {
            Some(PathBuf::from(repo_raw))
        };
        let from = if from_raw.is_empty() {
            None
        } else {
            Some(from_raw)
        };
        let to = if to_raw.is_empty() {
            "HEAD".to_string()
        } else {
            to_raw
        };

        let rx = spawn_tokio(async move {
            generate_from_git(
                dir.as_deref(),
                from.as_deref(),
                &to,
                100,
                None,
                include_chores,
            )
            .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok(generated) => {
                        this.changelog_result = Some(generated);
                        this.changelog_error = None;
                    }
                    Err(err) => {
                        this.changelog_result = None;
                        this.changelog_error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_doctor_check(&mut self, cx: &mut Context<Self>) {
        if self.doctor_running {
            return;
        }
        self.doctor_running = true;
        let repo_raw = self
            .changelog_repo_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let dir = if repo_raw.is_empty() {
            None
        } else {
            Some(PathBuf::from(repo_raw))
        };
        cx.notify();

        let rx = spawn_tokio(async move {
            let cfg = CliConfig::load().unwrap_or_default();
            run_doctor(&cfg, dir.as_deref()).await
        });

        cx.spawn(async move |this, cx| {
            let Ok(report) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.doctor_running = false;
                this.doctor_report = Some(report);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_validate_all(&mut self, cx: &mut Context<Self>) {
        if self.validating_projects {
            return;
        }
        let projects = self.projects.clone();
        if projects.is_empty() {
            self.notify_toast(ToastKind::Info, "No projects to validate", cx);
            return;
        }
        self.validating_projects = true;
        self.validation_results.clear();
        let gh_token = self.github_token.clone().or_else(|| {
            std::env::var("GITHUB_TOKEN")
                .ok()
                .filter(|t| !t.trim().is_empty())
        });
        cx.notify();

        let rx = spawn_tokio(async move {
            let gh = GitHubClient::new(gh_token);
            let mut out = Vec::with_capacity(projects.len());
            for project in &projects {
                out.push(validate_project(project, Some(&gh)).await);
            }
            out
        });

        cx.spawn(async move |this, cx| {
            let Ok(results) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.validating_projects = false;
                this.validation_results = results;
                this.notify_toast(ToastKind::Success, "Target validation complete", cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn reload_history(&mut self, cx: &mut Context<Self>) {
        self.history_records = LocalHistoryStore::load().unwrap_or_default();
        self.refresh_cloud_history(cx);
        cx.notify();
    }

    pub fn clear_history(&mut self, cx: &mut Context<Self>) {
        match LocalHistoryStore::clear() {
            Ok(()) => {
                self.history_records.clear();
                self.notify_toast(ToastKind::Info, "Local history cleared", cx);
            }
            Err(err) => {
                self.notify_toast(ToastKind::Error, err.to_string(), cx);
            }
        }
        cx.notify();
    }
}
