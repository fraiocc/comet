mod auth;
mod projects;
mod publish;
mod sync;
mod targets;
mod tokens;
mod tools;
mod updates;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use comet_core::{
    ArtifactMetadata, CliConfig, CliTokenInfo, CloudPublishRecord, DoctorReport,
    GeneratedChangelog, GitHubRepoSummary, LocalHistoryStore, LocalPublishRecord, MinecraftMeta,
    ProjectConfig, ProjectValidation, PublishOutcome, PublishResultItem, ReleaseInfo, TargetConfig,
    TargetKind, VersionType, WhoamiResponse,
};
use gpui::{
    ClipboardItem, Context, Entity, KeyDownEvent, Subscription, Window, div, prelude::*, px,
};

use crate::animations;
use crate::components::auth_shader::AuthAtmosphere;
use crate::components::sidebar::render_sidebar;
use crate::components::titlebar::render_titlebar;
use crate::components::{
    InputEvent, TextInput, ToastKind, ToastMessage, toast_banner, undo_toast_banner,
};
use crate::modals::ActiveModal;
use crate::modals::cli_tokens::render_cli_tokens_modal;
use crate::modals::confirm_delete::{render_confirm_delete_project, render_confirm_delete_target};
use crate::modals::new_project::render_new_project_modal;
use crate::modals::target_editor::{TargetEditorState, render_target_editor_modal};
use crate::route::{ChangelogMode, ProjectTab, PublishSource, Route, ToolTab};
use crate::runtime::spawn_tokio;
use crate::smooth_scroll::SmoothScroll;
use crate::theme;
use crate::updater::DesktopUpdate;
use crate::views;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetRunState {
    Pending,
    Running,
    Planned(Vec<String>),
    Succeeded {
        version_id: String,
        url: Option<String>,
    },
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct TargetProgress {
    pub kind: TargetKind,
    pub external_project_id: String,
    pub state: TargetRunState,
}

#[derive(Debug, Clone)]
pub struct PendingTargetDelete {
    pub seq: u64,
    pub project_id: String,
    pub target: TargetConfig,
    pub index: usize,
    pub remaining_secs: u8,
}

#[derive(Debug, Clone)]
pub struct DisplayHistoryEntry {
    pub repo: String,
    pub tag: String,
    pub asset: String,
    pub source_label: String,
    pub time_label: String,
    pub results: Vec<PublishResultItem>,
}

pub struct CometApp {
    pub route: Route,
    pub route_transition_seq: u64,
    pub splash_status: String,
    pub account: Option<WhoamiResponse>,
    pub token: Option<String>,
    pub api_url: String,
    pub github_token: Option<String>,
    pub projects: Vec<ProjectConfig>,
    pub workspace_loading: bool,

    pub main_scroll: SmoothScroll,
    pub sidebar_scroll: SmoothScroll,
    pub modal_scroll: SmoothScroll,
    pub repo_list_scroll: SmoothScroll,
    pub releases_scroll: SmoothScroll,
    pub publish_logs_scroll: SmoothScroll,

    pub toast: Option<ToastMessage>,
    pub toast_seq: u64,

    pub active_modal: Option<ActiveModal>,
    pub target_editor: Option<TargetEditorState>,
    pub pending_target_delete: Option<PendingTargetDelete>,
    pub undo_delete_seq: u64,

    pub minecraft_meta: MinecraftMeta,
    pub minecraft_meta_loaded: bool,

    pub available_update: Option<DesktopUpdate>,
    pub checking_updates: bool,
    pub updating_app: bool,
    pub update_progress: Option<f32>,
    pub update_detail: Option<String>,

    pub auth_shader: Entity<AuthAtmosphere>,
    pub auth_token_input: Entity<TextInput>,
    pub auth_loading: bool,
    pub auth_error: Option<String>,
    pub web_auth_waiting: bool,
    pub(super) web_auth_cancel: Option<tokio::sync::oneshot::Sender<()>>,

    pub overview_search: Entity<TextInput>,
    pub new_repo_search_input: Entity<TextInput>,
    pub github_repos: Vec<GitHubRepoSummary>,
    pub loading_github_repos: bool,
    pub github_repos_error: Option<String>,
    pub new_repo_input: Entity<TextInput>,
    pub new_name_input: Entity<TextInput>,
    pub new_pattern_input: Entity<TextInput>,
    pub creating_project: bool,

    pub project_tab: ProjectTab,
    pub project_releases: HashMap<String, Vec<ReleaseInfo>>,
    pub loading_releases_for: Option<String>,
    pub toggling_target: Option<String>,

    pub settings_display_name_input: Entity<TextInput>,
    pub settings_asset_pattern_input: Entity<TextInput>,
    pub settings_default_changelog_input: Entity<TextInput>,
    pub settings_webhook_url_input: Entity<TextInput>,
    pub saving_project_settings: bool,
    pub testing_webhook: bool,
    pub deleting_project: bool,

    pub publish_repo: Option<String>,
    pub publish_selected_targets: HashSet<String>,
    pub publish_source: PublishSource,
    pub publish_release_tag: Option<String>,
    pub publish_local_files: Vec<PathBuf>,
    pub publish_local_tag_input: Entity<TextInput>,
    pub publish_version_type: VersionType,
    pub publish_changelog_mode: ChangelogMode,
    pub publish_changelog_input: Entity<TextInput>,
    pub publish_dry_run: bool,
    pub publish_running: bool,
    pub publish_progress: Vec<TargetProgress>,
    pub publish_logs: Vec<String>,
    pub publish_outcome: Option<PublishOutcome>,

    pub inspect_path_input: Entity<TextInput>,
    pub inspect_result: Option<ArtifactMetadata>,
    pub inspect_error: Option<String>,

    pub changelog_repo_input: Entity<TextInput>,
    pub changelog_from_input: Entity<TextInput>,
    pub changelog_to_input: Entity<TextInput>,
    pub changelog_include_chores: bool,
    pub changelog_result: Option<GeneratedChangelog>,
    pub changelog_error: Option<String>,

    pub doctor_running: bool,
    pub doctor_report: Option<DoctorReport>,
    pub validating_projects: bool,
    pub validation_results: Vec<ProjectValidation>,

    pub history_records: Vec<LocalPublishRecord>,
    pub cloud_history: Vec<CloudPublishRecord>,
    pub history_filter_input: Entity<TextInput>,

    pub cli_tokens: Vec<CliTokenInfo>,
    pub cli_tokens_loading: bool,
    pub cli_tokens_error: Option<String>,
    pub cli_token_name_input: Entity<TextInput>,
    pub creating_cli_token: bool,
    pub newly_created_cli_token: Option<String>,
    pub revoking_cli_token_id: Option<String>,
    pub cli_tokens_scroll: SmoothScroll,
    pub unlinking_github: bool,

    pub(super) _subscriptions: Vec<Subscription>,
    pub(super) _target_editor_subscriptions: Vec<Subscription>,
}

impl CometApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let auth_shader = cx.new(AuthAtmosphere::new);
        let auth_token_input =
            cx.new(|cx| TextInput::new(cx, "Paste your Comet CLI token (cmt_...)", true));
        let overview_search =
            cx.new(|cx| TextInput::new(cx, "Search projects by name or repo...", false));
        let new_repo_search_input =
            cx.new(|cx| TextInput::new(cx, "Filter your GitHub repositories...", false));
        let new_repo_input = cx.new(|cx| TextInput::new(cx, "owner/repository", false));
        let new_name_input = cx.new(|cx| TextInput::new(cx, "Display Name (optional)", false));
        let new_pattern_input = cx.new(|cx| {
            let mut input = TextInput::new(cx, "*.jar", false);
            input.set_value("*.jar", cx);
            input
        });
        let settings_display_name_input =
            cx.new(|cx| TextInput::new(cx, "Project display name", false));
        let settings_asset_pattern_input = cx.new(|cx| TextInput::new(cx, "*.jar", false));
        let settings_default_changelog_input =
            cx.new(|cx| TextInput::new(cx, "Default changelog template (optional)", false));
        let settings_webhook_url_input =
            cx.new(|cx| TextInput::new(cx, "https://discord.com/api/webhooks/...", false));
        let publish_local_tag_input = cx.new(|cx| TextInput::new(cx, "v1.0.0", false));
        let publish_changelog_input =
            cx.new(|cx| TextInput::new(cx, "Custom release notes (Markdown)...", false));
        let inspect_path_input =
            cx.new(|cx| TextInput::new(cx, "Path to .jar artifact (or click Browse)...", false));
        let changelog_repo_input = cx.new(|cx| {
            let mut input = TextInput::new(cx, "Path to local Git repository...", false);
            if let Ok(cwd) = std::env::current_dir() {
                input.set_value(cwd.display().to_string(), cx);
            }
            input
        });
        let changelog_from_input =
            cx.new(|cx| TextInput::new(cx, "From tag/ref (auto latest tag if blank)", false));
        let changelog_to_input = cx.new(|cx| {
            let mut input = TextInput::new(cx, "HEAD", false);
            input.set_value("HEAD", cx);
            input
        });
        let history_filter_input =
            cx.new(|cx| TextInput::new(cx, "Filter history by repository...", false));
        let cli_token_name_input =
            cx.new(|cx| TextInput::new(cx, "e.g. Personal CLI, GitHub Actions...", false));

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe(
            &cli_token_name_input,
            |this, _input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Submit) {
                    this.create_cli_token(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe(
            &auth_token_input,
            |this, _input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Submit) {
                    this.submit_auth_token(cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe(
            &overview_search,
            |_this, _input, _event: &InputEvent, cx| {
                cx.notify();
            },
        ));
        subscriptions.push(cx.subscribe(
            &new_repo_search_input,
            |_this, _input, _event: &InputEvent, cx| {
                cx.notify();
            },
        ));
        subscriptions.push(cx.subscribe(
            &history_filter_input,
            |_this, _input, _event: &InputEvent, cx| {
                cx.notify();
            },
        ));
        subscriptions.push(cx.subscribe(
            &inspect_path_input,
            |this, _input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Submit) {
                    this.run_inspect_jar(cx);
                }
            },
        ));

        let history_records = LocalHistoryStore::load().unwrap_or_default();
        let cfg = CliConfig::load().unwrap_or_default();
        let api_url = cfg.resolve_api_url();

        let mut app = Self {
            route: Route::Splash,
            route_transition_seq: 0,
            splash_status: "Checking local credentials...".to_string(),
            account: None,
            token: None,
            api_url,
            github_token: None,
            projects: Vec::new(),
            workspace_loading: false,

            main_scroll: SmoothScroll::new(),
            sidebar_scroll: SmoothScroll::new(),
            modal_scroll: SmoothScroll::new(),
            repo_list_scroll: SmoothScroll::new(),
            releases_scroll: SmoothScroll::new(),
            publish_logs_scroll: SmoothScroll::new(),

            toast: None,
            toast_seq: 0,

            active_modal: None,
            target_editor: None,
            pending_target_delete: None,
            undo_delete_seq: 0,

            minecraft_meta: sync::fallback_minecraft_meta(),
            minecraft_meta_loaded: false,

            available_update: None,
            checking_updates: false,
            updating_app: false,
            update_progress: None,
            update_detail: None,

            auth_shader,
            auth_token_input,
            auth_loading: false,
            auth_error: None,
            web_auth_waiting: false,
            web_auth_cancel: None,

            overview_search,
            new_repo_search_input,
            github_repos: Vec::new(),
            loading_github_repos: false,
            github_repos_error: None,
            new_repo_input,
            new_name_input,
            new_pattern_input,
            creating_project: false,

            project_tab: ProjectTab::Targets,
            project_releases: HashMap::new(),
            loading_releases_for: None,
            toggling_target: None,

            settings_display_name_input,
            settings_asset_pattern_input,
            settings_default_changelog_input,
            settings_webhook_url_input,
            saving_project_settings: false,
            testing_webhook: false,
            deleting_project: false,

            publish_repo: None,
            publish_selected_targets: HashSet::new(),
            publish_source: PublishSource::GitHubRelease,
            publish_release_tag: None,
            publish_local_files: Vec::new(),
            publish_local_tag_input,
            publish_version_type: VersionType::Release,
            publish_changelog_mode: ChangelogMode::ReleaseNotes,
            publish_changelog_input,
            publish_dry_run: false,
            publish_running: false,
            publish_progress: Vec::new(),
            publish_logs: Vec::new(),
            publish_outcome: None,

            inspect_path_input,
            inspect_result: None,
            inspect_error: None,

            changelog_repo_input,
            changelog_from_input,
            changelog_to_input,
            changelog_include_chores: false,
            changelog_result: None,
            changelog_error: None,

            doctor_running: false,
            doctor_report: None,
            validating_projects: false,
            validation_results: Vec::new(),

            history_records,
            cloud_history: Vec::new(),
            history_filter_input,

            cli_tokens: Vec::new(),
            cli_tokens_loading: false,
            cli_tokens_error: None,
            cli_token_name_input,
            creating_cli_token: false,
            newly_created_cli_token: None,
            revoking_cli_token_id: None,
            cli_tokens_scroll: SmoothScroll::new(),
            unlinking_github: false,

            _subscriptions: subscriptions,
            _target_editor_subscriptions: Vec::new(),
        };

        app.bootstrap(cx);
        app
    }

    pub fn notify_toast(
        &mut self,
        kind: ToastKind,
        text: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        self.toast_seq += 1;
        let seq = self.toast_seq;
        self.toast = Some(ToastMessage {
            id: seq,
            kind,
            text: text.into(),
        });
        cx.notify();

        let rx = spawn_tokio(async move {
            tokio::time::sleep(Duration::from_secs(4)).await;
        });
        cx.spawn(async move |this, cx| {
            let _ = rx.await;
            let _ = this.update(cx, |this, cx| {
                if this.toast.as_ref().is_some_and(|t| t.id == seq) {
                    this.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn copy_to_clipboard(&mut self, text: String, label: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.notify_toast(ToastKind::Info, format!("Copied {label} to clipboard"), cx);
    }

    pub fn navigate(&mut self, route: Route, cx: &mut Context<Self>) {
        if let Route::Publish = &route {
            self.ensure_publish_selection(cx);
        }
        if let Route::Tools(ToolTab::History) = &route {
            self.reload_history(cx);
        }
        self.route = route;
        self.route_transition_seq = self.route_transition_seq.wrapping_add(1);
        self.main_scroll.reset();
        cx.notify();
    }

    pub fn open_project(&mut self, repo_full_name: String, cx: &mut Context<Self>) {
        self.project_tab = ProjectTab::Targets;
        self.route = Route::Project(repo_full_name.clone());
        self.route_transition_seq = self.route_transition_seq.wrapping_add(1);
        self.main_scroll.reset();
        if let Some(proj) = self
            .projects
            .iter()
            .find(|p| p.repo_full_name == repo_full_name)
            .cloned()
        {
            self.sync_project_settings_inputs(&proj, cx);
        }
        if !self.project_releases.contains_key(&repo_full_name) {
            self.fetch_releases_for(repo_full_name, cx);
        }
        cx.notify();
    }

    pub fn open_publish_for(
        &mut self,
        repo_full_name: String,
        tag: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.select_publish_repo(repo_full_name, cx);
        if let Some(t) = tag {
            self.publish_source = PublishSource::GitHubRelease;
            self.publish_release_tag = Some(t);
        }
        self.route = Route::Publish;
        cx.notify();
    }

    pub fn close_active_modal(&mut self, cx: &mut Context<Self>) {
        self.active_modal = None;
        self.target_editor = None;
        self.newly_created_cli_token = None;
        self.cli_tokens_error = None;
        self._target_editor_subscriptions.clear();
        cx.notify();
    }

    pub fn merged_history(&self) -> Vec<DisplayHistoryEntry> {
        let mut out = Vec::with_capacity(self.cloud_history.len() + self.history_records.len());
        let mut seen: HashSet<(String, String, String)> = HashSet::new();

        for rec in &self.cloud_history {
            let key = (
                rec.repo_full_name.to_ascii_lowercase(),
                rec.release_tag.clone(),
                rec.asset_name.clone(),
            );
            seen.insert(key);
            out.push(DisplayHistoryEntry {
                repo: rec.repo_full_name.clone(),
                tag: rec.release_tag.clone(),
                asset: rec.asset_name.clone(),
                source_label: rec.source.to_ascii_uppercase(),
                time_label: format_iso_date(&rec.created_at),
                results: rec.results.clone(),
            });
        }

        for rec in &self.history_records {
            let key = (
                rec.repo.to_ascii_lowercase(),
                rec.tag.clone(),
                rec.asset.clone(),
            );
            if seen.contains(&key) {
                continue;
            }
            out.push(DisplayHistoryEntry {
                repo: rec.repo.clone(),
                tag: rec.tag.clone(),
                asset: rec.asset.clone(),
                source_label: "LOCAL".to_string(),
                time_label: format_relative_time(rec.timestamp_unix),
                results: rec.results.clone(),
            });
        }

        out
    }
}

pub fn format_iso_date(iso: &str) -> String {
    let date_part = iso.split('T').next().unwrap_or(iso);
    let mut parts = date_part.split('-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return date_part.to_string();
    };
    let month_name = match month {
        "01" => "Jan",
        "02" => "Feb",
        "03" => "Mar",
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        "07" => "Jul",
        "08" => "Aug",
        "09" => "Sep",
        "10" => "Oct",
        "11" => "Nov",
        "12" => "Dec",
        _ => return date_part.to_string(),
    };
    let day_num = day.trim_start_matches('0');
    format!("{month_name} {day_num}, {year}")
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let b = bytes as f64;
    if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_relative_time(timestamp_unix: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if timestamp_unix == 0 || timestamp_unix > now {
        return "just now".to_string();
    }
    let diff = now - timestamp_unix;
    if diff < 60 {
        "just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else if diff < 86_400 * 30 {
        format!("{}d ago", diff / 86_400)
    } else {
        format!("{}mo ago", diff / (86_400 * 30))
    }
}

impl Render for CometApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.route.clone() {
            Route::Splash => views::splash::render_splash(&self.splash_status).into_any_element(),
            Route::Auth => views::auth::render_auth(self, cx).into_any_element(),
            route => {
                let content = match route {
                    Route::Overview => {
                        views::overview::render_overview(self, cx).into_any_element()
                    }
                    Route::Project(repo) => {
                        views::project::render_project(self, &repo, cx).into_any_element()
                    }
                    Route::Publish => views::publish::render_publish(self, cx).into_any_element(),
                    Route::Tools(tab) => {
                        views::tools::render_tools(self, tab, cx).into_any_element()
                    }
                    Route::Splash | Route::Auth => unreachable!(),
                };

                div()
                    .size_full()
                    .flex()
                    .bg(theme::bg())
                    .child(render_sidebar(self, cx))
                    .child(
                        div()
                            .id("main-scroll-area")
                            .flex_1()
                            .h_full()
                            .min_w_0()
                            .overflow_y_scroll()
                            .track_scroll(self.main_scroll.handle())
                            .on_scroll(self.main_scroll.wheel_handler())
                            .px(px(34.0))
                            .py(px(28.0))
                            .child(animations::fade_up(
                                div().w_full().max_w(px(1120.0)).mx_auto().child(content),
                                ("route-page", self.route_transition_seq),
                                260,
                                10.0,
                            )),
                    )
                    .into_any_element()
            }
        };

        let modal_el = self.active_modal.clone().map(|modal| match modal {
            ActiveModal::NewProject => render_new_project_modal(self, cx),
            ActiveModal::TargetEditor => render_target_editor_modal(self, cx),
            ActiveModal::CliTokens => render_cli_tokens_modal(self, cx),
            ActiveModal::ConfirmDeleteTarget {
                project_id,
                target_id,
                kind,
                external_project_id,
            } => render_confirm_delete_target(project_id, target_id, kind, external_project_id, cx),
            ActiveModal::ConfirmDeleteProject {
                project_id,
                display_name,
                repo_full_name,
            } => render_confirm_delete_project(self, project_id, display_name, repo_full_name, cx),
        });

        let undo_el = self.pending_target_delete.as_ref().map(|pending| {
            let label = format!(
                "Removed {} ({})",
                pending.target.kind, pending.target.external_project_id
            );
            undo_toast_banner(
                pending.seq,
                label,
                pending.remaining_secs,
                cx.listener(|this, _ev, _window, cx| {
                    this.undo_delete_target(cx);
                }),
            )
        });

        let titlebar = render_titlebar(self, window, cx);

        div()
            .size_full()
            .bg(theme::bg())
            .text_color(theme::text())
            .flex()
            .flex_col()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _window, cx| {
                if ev.keystroke.key == "escape" && this.active_modal.is_some() {
                    this.close_active_modal(cx);
                }
            }))
            .child(titlebar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .relative()
                    .child(body)
                    .when_some(modal_el, |el, modal| el.child(modal))
                    .when_some(undo_el, |el, undo| {
                        el.child(
                            div()
                                .absolute()
                                .bottom(px(22.0))
                                .left(px(theme::SIDEBAR_WIDTH + 24.0))
                                .child(undo),
                        )
                    })
                    .when_some(self.toast.as_ref(), |el, toast| {
                        let toast_id = toast.id;
                        el.child(div().absolute().bottom(px(22.0)).right(px(24.0)).child(
                            toast_banner(
                                ("toast-banner", toast_id),
                                toast,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if this.toast.as_ref().is_some_and(|t| t.id == toast_id) {
                                        this.toast = None;
                                        cx.notify();
                                    }
                                }),
                            ),
                        ))
                    }),
            )
    }
}
