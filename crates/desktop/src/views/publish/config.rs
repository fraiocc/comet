use comet_core::{ProjectConfig, TargetKind, VersionType};
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgba};

use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel, ui_icon,
};
use crate::route::{ChangelogMode, PublishSource};
use crate::state::CometApp;
use crate::theme;

use super::segmented_choice;

fn kind_label(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Modrinth => "Modrinth",
        TargetKind::Hangar => "Hangar",
        TargetKind::CurseForge => "CurseForge",
    }
}

pub(super) fn render_config_columns(
    app: &CometApp,
    selected_project: Option<&ProjectConfig>,
    cx: &mut Context<CometApp>,
) -> (gpui::Div, gpui::Div) {
    let releases = app
        .publish_repo
        .as_deref()
        .and_then(|r| app.project_releases.get(r))
        .cloned()
        .unwrap_or_default();

    let left_col = card()
        .flex_1()
        .min_w(px(360.0))
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child("Repository"),
                )
                .child(if app.projects.is_empty() {
                    inset_panel()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child("No projects connected yet. Add a project in Workspace first.")
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(app.projects.iter().map(|proj| {
                            let repo = proj.repo_full_name.clone();
                            let active = app.publish_repo.as_deref() == Some(repo.as_str());
                            let initial = proj
                                .display_name
                                .chars()
                                .next()
                                .unwrap_or('C')
                                .to_uppercase()
                                .to_string();
                            let id = SharedString::from(format!("pub-repo-{}", proj.id));

                            div()
                                .id(id)
                                .px(px(11.0))
                                .py(px(7.0))
                                .rounded(theme::radius_lg())
                                .bg(if active {
                                    theme::accent_soft()
                                } else {
                                    theme::inset_panel()
                                })
                                .hover(|s| s.bg(theme::surface_hover()))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .on_click(cx.listener(move |this, _ev, _window, cx| {
                                    this.select_publish_repo(repo.clone(), cx);
                                }))
                                .child(
                                    div()
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .rounded(theme::radius_sm())
                                        .bg(if active {
                                            theme::primary_blue()
                                        } else {
                                            theme::surface_2()
                                        })
                                        .text_color(theme::heading())
                                        .text_size(px(10.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(initial),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(if active {
                                            theme::heading()
                                        } else {
                                            theme::muted()
                                        })
                                        .child(SharedString::from(proj.display_name.clone())),
                                )
                        }))
                        .into_any_element()
                }),
        )
        .child(div().h(px(1.0)).w_full().bg(theme::border_subtle()))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("Release Artifact"),
                        )
                        .child(
                            div()
                                .p(px(3.0))
                                .rounded(theme::radius_full())
                                .bg(theme::inset_panel())
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .child(segmented_choice(
                                    "src-gh",
                                    "GitHub Release".into(),
                                    app.publish_source == PublishSource::GitHubRelease,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.publish_source = PublishSource::GitHubRelease;
                                        cx.notify();
                                    }),
                                ))
                                .child(segmented_choice(
                                    "src-local",
                                    "Local .jar".into(),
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
                            inset_panel()
                                .text_size(px(12.0))
                                .text_color(theme::muted())
                                .child("Latest GitHub release will be resolved automatically.")
                                .into_any_element()
                        } else {
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(6.0))
                                .children(releases.iter().take(8).map(|rel| {
                                    let tag = rel.tag_name.clone();
                                    let active =
                                        app.publish_release_tag.as_deref() == Some(tag.as_str());
                                    let id = SharedString::from(format!("pub-tag-{tag}"));
                                    div()
                                        .id(id)
                                        .px(px(11.0))
                                        .py(px(5.5))
                                        .rounded(theme::radius_md())
                                        .bg(if active {
                                            theme::accent_soft()
                                        } else {
                                            theme::inset_panel()
                                        })
                                        .hover(|s| s.bg(theme::surface_hover()))
                                        .cursor_pointer()
                                        .text_size(px(12.0))
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(if active {
                                            theme::accent_bright()
                                        } else {
                                            theme::muted()
                                        })
                                        .on_click(cx.listener(move |this, _ev, _window, cx| {
                                            this.publish_release_tag = Some(tag.clone());
                                            cx.notify();
                                        }))
                                        .child(SharedString::from(rel.tag_name.clone()))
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
                                    .on_click(cx.listener(
                                        |this, _ev, _window, cx| {
                                            this.pick_local_jars(cx);
                                        },
                                    )),
                                )
                                .child(div().flex_1().child(app.publish_local_tag_input.clone())),
                        )
                        .when(!app.publish_local_files.is_empty(), |el| {
                            el.child(div().flex().flex_wrap().gap(px(6.0)).children(
                                app.publish_local_files.iter().map(|p| {
                                    let name = p
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or("artifact.jar")
                                        .to_string();
                                    badge(name, BadgeTone::Accent)
                                }),
                            ))
                        })
                        .into_any_element(),
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .pt(px(4.0))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme::muted())
                                .child("Release Channel"),
                        )
                        .child(
                            div()
                                .p(px(3.0))
                                .rounded(theme::radius_full())
                                .bg(theme::inset_panel())
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .child(segmented_choice(
                                    "vt-release",
                                    "Release".into(),
                                    app.publish_version_type == VersionType::Release,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.publish_version_type = VersionType::Release;
                                        cx.notify();
                                    }),
                                ))
                                .child(segmented_choice(
                                    "vt-beta",
                                    "Beta".into(),
                                    app.publish_version_type == VersionType::Beta,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.publish_version_type = VersionType::Beta;
                                        cx.notify();
                                    }),
                                ))
                                .child(segmented_choice(
                                    "vt-alpha",
                                    "Alpha".into(),
                                    app.publish_version_type == VersionType::Alpha,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.publish_version_type = VersionType::Alpha;
                                        cx.notify();
                                    }),
                                )),
                        ),
                ),
        );

    let selected_count = app.publish_selected_targets.len();
    let total_targets = selected_project.map(|p| p.targets.len()).unwrap_or(0);

    let right_col = card()
        .flex_1()
        .min_w(px(360.0))
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("Targets"),
                        )
                        .child(div().text_size(px(11.5)).text_color(theme::muted()).child(
                            SharedString::from(format!(
                                "{selected_count}/{total_targets} selected"
                            )),
                        )),
                )
                .child(match selected_project {
                    Some(proj) if !proj.targets.is_empty() => div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .children(proj.targets.iter().map(|t| {
                            let tid = t.id.clone();
                            let selected = app.publish_selected_targets.contains(&tid);
                            let id = SharedString::from(format!("pub-tgt-{}", t.id));
                            let loaders_summary = t.loaders.join(", ");

                            div()
                                .id(id)
                                .px(px(12.0))
                                .py(px(10.0))
                                .rounded(theme::radius_lg())
                                .bg(if selected {
                                    theme::surface_2()
                                } else {
                                    theme::inset_panel()
                                })
                                .hover(|s| s.bg(theme::surface_hover()))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .on_click(cx.listener(move |this, _ev, _window, cx| {
                                    if this.publish_selected_targets.contains(&tid) {
                                        this.publish_selected_targets.remove(&tid);
                                    } else {
                                        this.publish_selected_targets.insert(tid.clone());
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(10.0))
                                        .min_w_0()
                                        .child(
                                            div()
                                                .w(px(18.0))
                                                .h(px(18.0))
                                                .flex_shrink_0()
                                                .rounded(px(5.0))
                                                .bg(if selected {
                                                    theme::primary_blue()
                                                } else {
                                                    rgba(0xffffff10).into()
                                                })
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .when(selected, |el| {
                                                    el.child(ui_icon(
                                                        "check",
                                                        11.0,
                                                        theme::heading(),
                                                    ))
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(if selected {
                                                            theme::heading()
                                                        } else {
                                                            theme::muted()
                                                        })
                                                        .child(kind_label(t.kind)),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.5))
                                                        .text_color(theme::muted())
                                                        .truncate()
                                                        .child(SharedString::from(
                                                            t.external_project_id.clone(),
                                                        )),
                                                ),
                                        ),
                                )
                                .when(!loaders_summary.is_empty(), |el| {
                                    el.child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(theme::subtle())
                                            .truncate()
                                            .child(SharedString::from(loaders_summary)),
                                    )
                                })
                        }))
                        .into_any_element(),
                    _ => inset_panel()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child("Select a project with configured targets.")
                        .into_any_element(),
                }),
        )
        .child(div().h(px(1.0)).w_full().bg(theme::border_subtle()))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("Changelog"),
                        )
                        .child(
                            div()
                                .p(px(3.0))
                                .rounded(theme::radius_full())
                                .bg(theme::inset_panel())
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .child(segmented_choice(
                                    "cl-release",
                                    "Release Notes".into(),
                                    app.publish_changelog_mode == ChangelogMode::ReleaseNotes,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.publish_changelog_mode = ChangelogMode::ReleaseNotes;
                                        cx.notify();
                                    }),
                                ))
                                .child(segmented_choice(
                                    "cl-auto",
                                    "Auto-Git".into(),
                                    app.publish_changelog_mode == ChangelogMode::AutoGit,
                                    cx.listener(|this, _ev, _window, cx| {
                                        this.publish_changelog_mode = ChangelogMode::AutoGit;
                                        cx.notify();
                                    }),
                                ))
                                .child(segmented_choice(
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
                                    "Change...",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Sm,
                                    false,
                                )
                                .on_click(cx.listener(
                                    |this, _ev, _window, cx| {
                                        this.browse_changelog_repo(cx);
                                    },
                                )),
                            ),
                    )
                })
                .when(app.publish_changelog_mode == ChangelogMode::Custom, |el| {
                    el.child(app.publish_changelog_input.clone())
                }),
        );

    (left_col, right_col)
}
