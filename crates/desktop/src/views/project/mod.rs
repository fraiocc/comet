mod releases;
mod settings;
mod targets;

use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button, card, section_header};
use crate::route::{ProjectTab, Route};
use crate::state::CometApp;
use crate::theme;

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
                    "Back to Overview",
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
    let repo_for_refresh = project.repo_full_name.clone();
    let proj_id_for_add = project.id.clone();
    let active_tab = app.project_tab;

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(section_header(
            project.display_name.clone(),
            Some(SharedString::from(project.repo_full_name.clone())),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    button(
                        "proj-add-target",
                        "+ Add Target",
                        ButtonVariant::Secondary,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.open_create_target_modal(proj_id_for_add.clone(), cx);
                    })),
                )
                .child(
                    button(
                        "proj-refresh-releases",
                        "Refresh Releases",
                        ButtonVariant::Secondary,
                        ButtonSize::Sm,
                        app.loading_releases_for.as_deref() == Some(repo_full_name),
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.fetch_releases_for(repo_for_refresh.clone(), cx);
                    })),
                )
                .child(
                    button(
                        "proj-quick-publish",
                        "Publish Release",
                        ButtonVariant::Primary,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.open_publish_for(repo_for_pub.clone(), None, cx);
                    })),
                ),
        );

    let proj_for_settings_tab = project.clone();
    let tabs = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .border_b_1()
        .border_color(theme::border_subtle())
        .pb(px(10.0))
        .child(tab_button(
            "ptab-targets",
            "Targets",
            active_tab == ProjectTab::Targets,
            cx.listener(|this, _ev, _window, cx| {
                this.project_tab = ProjectTab::Targets;
                cx.notify();
            }),
        ))
        .child(tab_button(
            "ptab-releases",
            "GitHub Releases",
            active_tab == ProjectTab::Releases,
            cx.listener(|this, _ev, _window, cx| {
                this.project_tab = ProjectTab::Releases;
                cx.notify();
            }),
        ))
        .child(tab_button(
            "ptab-history",
            "History",
            active_tab == ProjectTab::History,
            cx.listener(|this, _ev, _window, cx| {
                this.project_tab = ProjectTab::History;
                this.reload_history(cx);
            }),
        ))
        .child(tab_button(
            "ptab-settings",
            "Settings & Badge",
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

fn tab_button(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(14.0))
        .py(px(7.0))
        .rounded(theme::radius_full())
        .bg(if active {
            theme::surface_2()
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(theme::surface_hover()))
        .cursor_pointer()
        .text_size(px(13.0))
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
        .on_click(on_click)
        .child(label)
}
