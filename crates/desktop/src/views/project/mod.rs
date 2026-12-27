mod releases;
mod settings;
mod targets;

use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgba};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button, button_with_icon, card, ui_icon};
use crate::route::{ProjectTab, Route};
use crate::state::CometApp;
use crate::theme;
use crate::web_auth;

pub fn render_project(
    app: &CometApp,
    repo_full_name: &str,
    cx: &mut Context<CometApp>,
) -> impl IntoElement {
    let Some(project) = app
        .projects
        .iter()
        .find(|p| p.repo_full_name == repo_full_name)
        .cloned()
    else {
        return card()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::heading())
                    .child("Project not found"),
            )
            .child(
                button(
                    "proj-back-overview",
                    "Back to Workspace",
                    ButtonVariant::Secondary,
                    ButtonSize::Sm,
                    false,
                )
                .on_click(cx.listener(|this, _ev, _window, cx| {
                    this.navigate(Route::Overview, cx);
                })),
            )
            .into_any_element();
    };

    let repo_for_pub = project.repo_full_name.clone();
    let repo_for_gh = project.repo_full_name.clone();
    let proj_id_for_add = project.id.clone();
    let active_tab = app.project_tab;

    let active_target_count = project.targets.iter().filter(|t| t.enabled).count();
    let release_list = app.project_releases.get(&project.repo_full_name);
    let release_count = release_list.map(|r| r.len()).unwrap_or(0);
    let latest_tag = release_list
        .and_then(|r| r.first())
        .map(|r| r.tag_name.clone());
    let history_count = app
        .merged_history()
        .iter()
        .filter(|h| h.repo.eq_ignore_ascii_case(&project.repo_full_name))
        .count();

    let initial = project
        .display_name
        .chars()
        .next()
        .unwrap_or('C')
        .to_uppercase()
        .to_string();

    let back_link = div()
        .id("proj-back-link")
        .flex()
        .items_center()
        .gap(px(6.0))
        .w(px(150.0))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme::muted())
        .hover(|s| s.text_color(theme::heading()))
        .cursor_pointer()
        .on_click(cx.listener(|this, _ev, _window, cx| {
            this.navigate(Route::Overview, cx);
        }))
        .child(ui_icon("arrow-left", 13.0, theme::muted()))
        .child("Back to Workspace");

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .min_w_0()
                .child(
                    div()
                        .w(px(48.0))
                        .h(px(48.0))
                        .flex_shrink_0()
                        .rounded(theme::radius_xl())
                        .bg(theme::accent_soft())
                        .text_color(theme::accent())
                        .text_size(px(19.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(initial),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(26.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::heading())
                                .truncate()
                                .child(SharedString::from(project.display_name.clone())),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .text_size(px(12.5))
                                .text_color(theme::muted())
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.0))
                                        .child(ui_icon("github", 13.0, theme::muted()))
                                        .child(SharedString::from(project.repo_full_name.clone())),
                                )
                                .child(div().text_color(theme::subtle()).child("·"))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.0))
                                        .child(
                                            div()
                                                .w(px(6.5))
                                                .h(px(6.5))
                                                .rounded(theme::radius_full())
                                                .bg(if active_target_count > 0 {
                                                    theme::success()
                                                } else {
                                                    theme::subtle()
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_color(if active_target_count > 0 {
                                                    theme::success()
                                                } else {
                                                    theme::muted()
                                                })
                                                .child(SharedString::from(format!(
                                                    "{active_target_count} active"
                                                ))),
                                        ),
                                )
                                .child(div().text_color(theme::subtle()).child("·"))
                                .child(SharedString::from(project.asset_pattern.clone()))
                                .when_some(latest_tag, |el, tag| {
                                    el.child(div().text_color(theme::subtle()).child("·"))
                                        .child(
                                            div()
                                                .px(px(7.0))
                                                .py(px(1.5))
                                                .rounded(theme::radius_sm())
                                                .bg(theme::accent_soft())
                                                .text_size(px(11.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme::accent())
                                                .child(SharedString::from(tag)),
                                        )
                                }),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    button_with_icon(
                        "proj-open-github",
                        "github",
                        "GitHub",
                        ButtonVariant::Secondary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(move |_ev, _window, _cx| {
                        let _ =
                            web_auth::open_browser(&format!("https://github.com/{repo_for_gh}"));
                    }),
                )
                .child(
                    button_with_icon(
                        "proj-quick-publish",
                        "rocket",
                        "Publish",
                        ButtonVariant::Secondary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.open_publish_for(repo_for_pub.clone(), None, cx);
                    })),
                )
                .child(
                    button_with_icon(
                        "proj-add-target",
                        "plus",
                        "Add Target",
                        ButtonVariant::Primary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.open_create_target_modal(proj_id_for_add.clone(), cx);
                    })),
                ),
        );

    let proj_for_settings_tab = project.clone();
    let tabs = div()
        .flex()
        .items_center()
        .gap(px(22.0))
        .border_b_1()
        .border_color(theme::border_subtle())
        .child(underline_tab(
            "ptab-targets",
            "Targets",
            Some(project.targets.len()),
            active_tab == ProjectTab::Targets,
            cx.listener(|this, _ev, _window, cx| {
                this.project_tab = ProjectTab::Targets;
                cx.notify();
            }),
        ))
        .child(underline_tab(
            "ptab-releases",
            "Releases",
            Some(release_count),
            active_tab == ProjectTab::Releases,
            cx.listener(|this, _ev, _window, cx| {
                this.project_tab = ProjectTab::Releases;
                cx.notify();
            }),
        ))
        .child(underline_tab(
            "ptab-history",
            "History",
            Some(history_count),
            active_tab == ProjectTab::History,
            cx.listener(|this, _ev, _window, cx| {
                this.project_tab = ProjectTab::History;
                this.reload_history(cx);
            }),
        ))
        .child(underline_tab(
            "ptab-settings",
            "Settings",
            None,
            active_tab == ProjectTab::Settings,
            cx.listener(move |this, _ev, _window, cx| {
                this.project_tab = ProjectTab::Settings;
                this.sync_project_settings_inputs(&proj_for_settings_tab, cx);
                cx.notify();
            }),
        ));

    let body = match active_tab {
        ProjectTab::Targets => targets::render_targets_tab(app, &project, cx).into_any_element(),
        ProjectTab::Releases => releases::render_releases_tab(app, &project, cx).into_any_element(),
        ProjectTab::History => releases::render_history_tab(app, &project).into_any_element(),
        ProjectTab::Settings => settings::render_settings_tab(app, &project, cx).into_any_element(),
    };

    let animated_body = animations::fade_up(
        div().child(body),
        SharedString::from(format!("project-tab-{}-{active_tab:?}", project.id)),
        240,
        8.0,
    );

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(back_link)
        .child(header)
        .child(tabs)
        .child(animated_body)
        .into_any_element()
}

pub(super) fn meta_kv(label: &'static str, value: &str) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme::subtle())
                .child(label),
        )
        .child(
            div()
                .text_size(px(13.0))
                .text_color(theme::text())
                .child(SharedString::from(if value.is_empty() {
                    "—".to_string()
                } else {
                    value.to_string()
                })),
        )
}

fn underline_tab(
    id: &'static str,
    label: &'static str,
    count: Option<usize>,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .pb(px(11.0))
        .border_b_2()
        .border_color(if active {
            theme::primary_blue()
        } else {
            gpui::transparent_black()
        })
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(7.0))
        .text_size(px(13.5))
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
        .hover(|s| s.text_color(theme::heading()))
        .on_click(on_click)
        .child(label)
        .when_some(count, |el, n| {
            el.child(
                div()
                    .px(px(7.0))
                    .py(px(1.0))
                    .rounded(theme::radius_full())
                    .bg(if active {
                        theme::accent_soft()
                    } else {
                        rgba(0xffffff0f).into()
                    })
                    .text_size(px(11.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active {
                        theme::accent()
                    } else {
                        theme::muted()
                    })
                    .child(n.to_string()),
            )
        })
}
