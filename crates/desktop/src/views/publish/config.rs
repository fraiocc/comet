use comet_core::{ProjectConfig, VersionType};
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel, target_badge,
};
use crate::route::{ChangelogMode, PublishSource};
use crate::state::CometApp;
use crate::theme;

use super::pill_choice;

pub(super) fn render_config_sections(
    app: &CometApp,
    selected_project: Option<&ProjectConfig>,
    cx: &mut Context<CometApp>,
) -> (gpui::Div, gpui::Div, gpui::Div, gpui::Div) {
    let project_picker = card()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::heading())
                .child("1. Select Project"),
        )
        .child(if app.projects.is_empty() {
            div()
                .text_size(px(13.0))
                .text_color(theme::muted())
                .child("No projects available. Connect a project in Overview first.")
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .children(app.projects.iter().map(|proj| {
                    let repo = proj.repo_full_name.clone();
                    let active = app.publish_repo.as_deref() == Some(repo.as_str());
                    let id = SharedString::from(format!("pub-repo-{}", proj.id));
                    pill_choice(
                        id,
                        SharedString::from(proj.display_name.clone()),
                        active,
                        cx.listener(move |this, _ev, _window, cx| {
                            this.select_publish_repo(repo.clone(), cx);
                        }),
                    )
                }))
                .into_any_element()
        });

    let targets_section = card()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::heading())
                .child("2. Targets"),
        )
        .child(match &selected_project {
            Some(proj) if !proj.targets.is_empty() => div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .children(proj.targets.iter().map(|t| {
                    let tid = t.id.clone();
                    let selected = app.publish_selected_targets.contains(&tid);
                    let id = SharedString::from(format!("pub-tgt-{}", t.id));
                    div()
                        .id(id)
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(theme::radius_lg())
                        .bg(if selected {
                            theme::surface_2()
                        } else {
                            theme::inset_panel()
                        })
                        .border_1()
                        .border_color(if selected {
                            theme::accent()
                        } else {
                            theme::border_subtle()
                        })
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .on_click(cx.listener(move |this, _ev, _window, cx| {
                            if this.publish_selected_targets.contains(&tid) {
                                this.publish_selected_targets.remove(&tid);
                            } else {
                                this.publish_selected_targets.insert(tid.clone());
                            }
                            cx.notify();
                        }))
                        .child(target_badge(t.kind))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(if selected {
                                    theme::heading()
                                } else {
                                    theme::muted()
                                })
                                .child(SharedString::from(t.external_project_id.clone())),
                        )
                }))
                .into_any_element(),
            _ => div()
                .text_size(px(13.0))
                .text_color(theme::muted())
                .child("Select a project with configured targets.")
                .into_any_element(),
        });

    let releases = app
        .publish_repo
        .as_deref()
        .and_then(|r| app.project_releases.get(r))
        .cloned()
        .unwrap_or_default();

    let source_section = card()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child("3. Release Artifact & Channel"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(pill_choice(
                            "src-gh",
                            "GitHub Release".into(),
                            app.publish_source == PublishSource::GitHubRelease,
                            cx.listener(|this, _ev, _window, cx| {
                                this.publish_source = PublishSource::GitHubRelease;
                                cx.notify();
                            }),
                        ))
                        .child(pill_choice(
                            "src-local",
                            "Local .jar Files".into(),
                            app.publish_source == PublishSource::LocalFiles,
                            cx.listener(|this, _ev, _window, cx| {
                                this.publish_source = PublishSource::LocalFiles;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .child(match app.publish_source {
            PublishSource::GitHubRelease => {
                if releases.is_empty() {
                    div()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child("No releases loaded yet — latest GitHub release will be resolved automatically.")
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(releases.iter().take(8).enumerate().map(|(i, rel)| {
                            let tag = rel.tag_name.clone();
                            let active = app.publish_release_tag.as_deref() == Some(tag.as_str());
                            pill_choice(
                                SharedString::from(format!("pub-rel-{i}")),
                                SharedString::from(rel.tag_name.clone()),
                                active,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.publish_release_tag = Some(tag.clone());
                                    cx.notify();
                                }),
                            )
                        }))
                        .into_any_element()
                }
            }
            PublishSource::LocalFiles => div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            button(
                                "pub-pick-jars",
                                "Browse .jar Files",
                                ButtonVariant::Secondary,
                                ButtonSize::Sm,
                                false,
                            )
                            .on_click(cx.listener(|this, _ev, _window, cx| {
                                this.pick_local_jars(cx);
                            })),
                        )
                        .child(div().w(px(180.0)).child(app.publish_local_tag_input.clone())),
                )
                .when(!app.publish_local_files.is_empty(), |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.0))
                            .children(app.publish_local_files.iter().map(|p| {
                                let name = p
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("artifact.jar")
                                    .to_string();
                                badge(name, BadgeTone::Accent)
                            })),
                    )
                })
                .into_any_element(),
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child("Version Type:"),
                )
                .child(pill_choice(
                    "vt-release",
                    "Release".into(),
                    app.publish_version_type == VersionType::Release,
                    cx.listener(|this, _ev, _window, cx| {
                        this.publish_version_type = VersionType::Release;
                        cx.notify();
                    }),
                ))
                .child(pill_choice(
                    "vt-beta",
                    "Beta".into(),
                    app.publish_version_type == VersionType::Beta,
                    cx.listener(|this, _ev, _window, cx| {
                        this.publish_version_type = VersionType::Beta;
                        cx.notify();
                    }),
                ))
                .child(pill_choice(
                    "vt-alpha",
                    "Alpha".into(),
                    app.publish_version_type == VersionType::Alpha,
                    cx.listener(|this, _ev, _window, cx| {
                        this.publish_version_type = VersionType::Alpha;
                        cx.notify();
                    }),
                )),
        );

    let changelog_section = card()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child("4. Changelog"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(pill_choice(
                            "cl-release",
                            "GitHub Release Notes".into(),
                            app.publish_changelog_mode == ChangelogMode::ReleaseNotes,
                            cx.listener(|this, _ev, _window, cx| {
                                this.publish_changelog_mode = ChangelogMode::ReleaseNotes;
                                cx.notify();
                            }),
                        ))
                        .child(pill_choice(
                            "cl-auto",
                            "Auto-Git Commits".into(),
                            app.publish_changelog_mode == ChangelogMode::AutoGit,
                            cx.listener(|this, _ev, _window, cx| {
                                this.publish_changelog_mode = ChangelogMode::AutoGit;
                                cx.notify();
                            }),
                        ))
                        .child(pill_choice(
                            "cl-custom",
                            "Custom".into(),
                            app.publish_changelog_mode == ChangelogMode::Custom,
                            cx.listener(|this, _ev, _window, cx| {
                                this.publish_changelog_mode = ChangelogMode::Custom;
                                cx.notify();
                            }),
                        )),
                ),
        )
        .when(app.publish_changelog_mode == ChangelogMode::AutoGit, |el| {
            let repo_path = app.changelog_repo_input.read(cx).value().trim().to_string();
            let display_path = if repo_path.is_empty() {
                "Current working directory".to_string()
            } else {
                repo_path
            };
            el.child(
                inset_panel()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::muted())
                            .truncate()
                            .child(SharedString::from(format!("Git repo: {display_path}"))),
                    )
                    .child(
                        button(
                            "pub-browse-git",
                            "Change Repo...",
                            ButtonVariant::Secondary,
                            ButtonSize::Sm,
                            false,
                        )
                        .on_click(cx.listener(|this, _ev, _window, cx| {
                            this.browse_changelog_repo(cx);
                        })),
                    ),
            )
        })
        .when(app.publish_changelog_mode == ChangelogMode::Custom, |el| {
            el.child(app.publish_changelog_input.clone())
        });

    (
        project_picker,
        targets_section,
        source_section,
        changelog_section,
    )
}
