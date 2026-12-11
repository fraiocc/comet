use std::path::PathBuf;

use comet_core::{
    CometClient, GitHubClient, PublishEvent, PublishOptions, PublishOutcome,
    PublishSource as CorePublishSource, execute_publish, generate_from_git,
};
use gpui::Context;

use crate::components::ToastKind;
use crate::route::{ChangelogMode, PublishSource};
use crate::runtime::{spawn_tokio, spawn_tokio_stream};

use super::{CometApp, TargetProgress, TargetRunState, format_bytes};

impl CometApp {
    pub fn ensure_publish_selection(&mut self, cx: &mut Context<Self>) {
        if self.publish_repo.is_none()
            && let Some(first) = self.projects.first()
        {
            let repo = first.repo_full_name.clone();
            self.select_publish_repo(repo, cx);
        }
    }

    pub fn select_publish_repo(&mut self, repo_full_name: String, cx: &mut Context<Self>) {
        self.publish_repo = Some(repo_full_name.clone());
        self.publish_selected_targets.clear();
        self.publish_release_tag = None;
        self.publish_outcome = None;
        self.publish_progress.clear();
        self.publish_logs.clear();

        if let Some(project) = self
            .projects
            .iter()
            .find(|p| p.repo_full_name == repo_full_name)
        {
            for t in &project.targets {
                if t.enabled {
                    self.publish_selected_targets.insert(t.id.clone());
                }
            }
        }

        if let Some(releases) = self.project_releases.get(&repo_full_name) {
            if let Some(first) = releases.first() {
                self.publish_release_tag = Some(first.tag_name.clone());
            }
        } else {
            self.fetch_releases_for(repo_full_name, cx);
        }
        cx.notify();
    }

    pub fn pick_local_jars(&mut self, cx: &mut Context<Self>) {
        let rx = spawn_tokio(async move {
            rfd::FileDialog::new()
                .add_filter("Java Archives", &["jar", "zip"])
                .pick_files()
        });

        cx.spawn(async move |this, cx| {
            let Ok(Some(files)) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.publish_local_files = files;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn start_publish(&mut self, cx: &mut Context<Self>) {
        if self.publish_running {
            return;
        }
        let Some(repo) = self.publish_repo.clone() else {
            self.notify_toast(ToastKind::Error, "Select a project first", cx);
            return;
        };
        let Some(project) = self
            .projects
            .iter()
            .find(|p| p.repo_full_name == repo)
            .cloned()
        else {
            self.notify_toast(ToastKind::Error, "Selected project not found", cx);
            return;
        };

        let targets: Vec<_> = project
            .targets
            .iter()
            .filter(|t| self.publish_selected_targets.contains(&t.id))
            .cloned()
            .collect();
        if targets.is_empty() {
            self.notify_toast(ToastKind::Error, "Select at least one target", cx);
            return;
        }

        let source = match self.publish_source {
            PublishSource::GitHubRelease => {
                if let Some(tag) = &self.publish_release_tag
                    && let Some(release) = self
                        .project_releases
                        .get(&repo)
                        .and_then(|list| list.iter().find(|r| &r.tag_name == tag))
                        .cloned()
                {
                    CorePublishSource::ExistingRelease(release)
                } else {
                    CorePublishSource::GitHubRelease {
                        tag: self.publish_release_tag.clone(),
                    }
                }
            }
            PublishSource::LocalFiles => {
                if self.publish_local_files.is_empty() {
                    self.notify_toast(ToastKind::Error, "Pick at least one local .jar file", cx);
                    return;
                }
                let tag_raw = self
                    .publish_local_tag_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                let tag = if tag_raw.is_empty() {
                    None
                } else {
                    Some(tag_raw)
                };
                CorePublishSource::LocalFiles {
                    paths: self.publish_local_files.clone(),
                    tag,
                }
            }
        };

        let (initial_changelog, auto_git_dir) = match self.publish_changelog_mode {
            ChangelogMode::ReleaseNotes => {
                let text = if let Some(tag) = &self.publish_release_tag
                    && let Some(release) = self
                        .project_releases
                        .get(&repo)
                        .and_then(|list| list.iter().find(|r| &r.tag_name == tag))
                {
                    release.body.clone()
                } else {
                    project.default_changelog.clone().unwrap_or_default()
                };
                (text, None)
            }
            ChangelogMode::AutoGit => {
                let repo_dir_raw = self
                    .changelog_repo_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                let dir = if repo_dir_raw.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(repo_dir_raw))
                };
                (String::new(), Some(dir))
            }
            ChangelogMode::Custom => (
                self.publish_changelog_input.read(cx).value().to_string(),
                None,
            ),
        };

        self.publish_running = true;
        self.publish_outcome = None;
        self.publish_logs = vec!["Starting publish pipeline...".to_string()];
        self.publish_progress = targets
            .iter()
            .map(|t| TargetProgress {
                kind: t.kind,
                external_project_id: t.external_project_id.clone(),
                state: TargetRunState::Pending,
            })
            .collect();
        cx.notify();

        let version_type = Some(self.publish_version_type);
        let dry_run = self.publish_dry_run;
        let client = self
            .token
            .as_ref()
            .map(|t| CometClient::new(&self.api_url, t));
        let gh_token = self.github_token.clone().or_else(|| {
            std::env::var("GITHUB_TOKEN")
                .ok()
                .filter(|t| !t.trim().is_empty())
        });
        let gh = GitHubClient::new(gh_token);

        enum StreamMsg {
            Log(String),
            Event(PublishEvent),
            Done(Result<PublishOutcome, String>),
        }

        let mut rx = spawn_tokio_stream(move |tx| {
            Box::pin(async move {
                let changelog = if let Some(dir) = auto_git_dir {
                    let _ = tx.send(StreamMsg::Log(
                        "Generating changelog from Git commits...".to_string(),
                    ));
                    match generate_from_git(dir.as_deref(), None, "HEAD", 50, None, false) {
                        Ok(gen_cl) => {
                            let _ = tx.send(StreamMsg::Log(format!(
                                "Generated changelog from {} commits.",
                                gen_cl.commit_count
                            )));
                            gen_cl.markdown
                        }
                        Err(err) => {
                            let _ = tx.send(StreamMsg::Log(format!(
                                "Auto-changelog skipped ({err}); using empty changelog."
                            )));
                            String::new()
                        }
                    }
                } else {
                    initial_changelog
                };

                let options = PublishOptions {
                    project,
                    targets,
                    source,
                    changelog,
                    version_type,
                    sequential: false,
                    dry_run,
                    record_history: !dry_run,
                    source_label: "desktop".to_string(),
                };

                let event_tx = tx.clone();
                let res = execute_publish(client.as_ref(), Some(&gh), options, move |ev| {
                    let _ = event_tx.send(StreamMsg::Event(ev));
                })
                .await
                .map_err(|e| e.to_string());
                let _ = tx.send(StreamMsg::Done(res));
            })
        });

        cx.spawn(async move |this, cx| {
            while let Some(msg) = rx.recv().await {
                let stop = this
                    .update(cx, |this, cx| match msg {
                        StreamMsg::Log(line) => {
                            this.publish_logs.push(line);
                            cx.notify();
                            false
                        }
                        StreamMsg::Event(ev) => {
                            this.apply_publish_event(ev);
                            cx.notify();
                            false
                        }
                        StreamMsg::Done(res) => {
                            this.publish_running = false;
                            match res {
                                Ok(outcome) => {
                                    if outcome.dry_run {
                                        for plan in &outcome.plans {
                                            let planned_assets: Vec<String> = plan
                                                .assets
                                                .iter()
                                                .map(|a| {
                                                    if a.loaders.is_empty() {
                                                        a.asset.name.clone()
                                                    } else {
                                                        format!(
                                                            "{} [{}]",
                                                            a.asset.name,
                                                            a.loaders.join(", ")
                                                        )
                                                    }
                                                })
                                                .collect();
                                            this.publish_logs.push(format!(
                                                "[dry-run] {} ({}): {}",
                                                plan.target.kind,
                                                plan.target.external_project_id,
                                                planned_assets.join(" + ")
                                            ));
                                            if let Some(p) =
                                                this.publish_progress.iter_mut().find(|p| {
                                                    p.kind == plan.target.kind
                                                        && p.external_project_id
                                                            == plan.target.external_project_id
                                                })
                                            {
                                                p.state = TargetRunState::Planned(planned_assets);
                                            }
                                        }
                                    }
                                    let msg = if outcome.dry_run {
                                        format!("Dry run planned for {} target(s)", outcome.total)
                                    } else if outcome.failed == 0 {
                                        format!(
                                            "Published {} to {} target(s)",
                                            outcome.tag_name, outcome.succeeded
                                        )
                                    } else {
                                        format!(
                                            "Published with {} failure(s) ({}/{})",
                                            outcome.failed, outcome.succeeded, outcome.total
                                        )
                                    };
                                    let kind = if outcome.failed == 0 {
                                        ToastKind::Success
                                    } else {
                                        ToastKind::Error
                                    };
                                    this.publish_outcome = Some(outcome);
                                    this.reload_history(cx);
                                    this.notify_toast(kind, msg, cx);
                                }
                                Err(err) => {
                                    this.publish_logs.push(format!("Error: {err}"));
                                    this.notify_toast(ToastKind::Error, err, cx);
                                }
                            }
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(true);
                if stop {
                    break;
                }
            }
        })
        .detach();
    }

    fn apply_publish_event(&mut self, ev: PublishEvent) {
        match ev {
            PublishEvent::ResolvingRelease { repo } => {
                self.publish_logs
                    .push(format!("Resolving release for {repo}..."));
            }
            PublishEvent::ReleaseResolved {
                tag,
                asset_name,
                asset_size,
            } => {
                self.publish_logs.push(format!(
                    "Resolved {tag} — {asset_name} ({})",
                    format_bytes(asset_size)
                ));
            }
            PublishEvent::DownloadingAsset {
                asset_name,
                downloaded,
                total,
            } => {
                if total > 0 && downloaded >= total {
                    self.publish_logs
                        .push(format!("Downloaded {asset_name} ({})", format_bytes(total)));
                }
            }
            PublishEvent::AssetDownloaded {
                asset_name,
                size,
                sha256,
            } => {
                let short = &sha256[..sha256.len().min(12)];
                self.publish_logs.push(format!(
                    "Verified {asset_name} ({}, sha256:{short}...)",
                    format_bytes(size)
                ));
            }
            PublishEvent::LoaderWarning {
                target,
                asset_name,
                message,
                ..
            } => {
                self.publish_logs
                    .push(format!("Warning [{target}] {asset_name}: {message}"));
            }
            PublishEvent::TargetStarted {
                target,
                external_project_id,
            } => {
                self.publish_logs
                    .push(format!("Publishing to {target} ({external_project_id})..."));
                if let Some(p) = self
                    .publish_progress
                    .iter_mut()
                    .find(|p| p.kind == target && p.external_project_id == external_project_id)
                {
                    p.state = TargetRunState::Running;
                }
            }
            PublishEvent::TargetSucceeded {
                target,
                external_project_id,
                version_id,
                url,
            } => {
                self.publish_logs
                    .push(format!("Published to {target} ({version_id})"));
                if let Some(p) = self
                    .publish_progress
                    .iter_mut()
                    .find(|p| p.kind == target && p.external_project_id == external_project_id)
                {
                    p.state = TargetRunState::Succeeded { version_id, url };
                }
            }
            PublishEvent::TargetFailed {
                target,
                external_project_id,
                error,
            } => {
                self.publish_logs.push(format!(
                    "Failed on {target} ({external_project_id}): {error}"
                ));
                if let Some(p) = self
                    .publish_progress
                    .iter_mut()
                    .find(|p| p.kind == target && p.external_project_id == external_project_id)
                {
                    p.state = TargetRunState::Failed(error);
                }
            }
            PublishEvent::HistoryRecorded { discord_sent } => {
                if discord_sent {
                    self.publish_logs
                        .push("Recorded history and dispatched Discord webhook.".to_string());
                } else {
                    self.publish_logs
                        .push("Recorded publish history.".to_string());
                }
            }
        }
    }
}
