mod config;
mod progress;

use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button, section_header};
use crate::state::CometApp;
use crate::theme;

pub fn render_publish(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    let selected_project = app
        .publish_repo
        .as_deref()
        .and_then(|r| app.projects.iter().find(|p| p.repo_full_name == r))
        .cloned();

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(section_header(
            "Publish Release",
            Some(SharedString::from(
                "Publish GitHub Releases or local .jar artifacts across all targets in parallel.",
            )),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    button(
                        "pub-toggle-dry-run",
                        if app.publish_dry_run {
                            "Dry Run: ON"
                        } else {
                            "Dry Run: OFF"
                        },
                        if app.publish_dry_run {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                        ButtonSize::Sm,
                        app.publish_running,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.publish_dry_run = !this.publish_dry_run;
                        cx.notify();
                    })),
                )
                .child(
                    button(
                        "pub-launch-btn",
                        if app.publish_running {
                            "Publishing..."
                        } else if app.publish_dry_run {
                            "Run Dry Preview"
                        } else {
                            "Publish Now"
                        },
                        ButtonVariant::Primary,
                        ButtonSize::Md,
                        app.publish_running || selected_project.is_none(),
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.start_publish(cx);
                    })),
                ),
        );

    let (project_picker, targets_section, source_section, changelog_section) =
        config::render_config_sections(app, selected_project.as_ref(), cx);
    let progress_section = progress::render_progress_section(app, cx);

    animations::fade_up(
        div()
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(header)
            .child(project_picker)
            .child(targets_section)
            .child(source_section)
            .child(changelog_section)
            .when_some(progress_section, |el, panel| el.child(panel)),
        "publish-view",
        280,
        8.0,
    )
}

pub(super) fn pill_choice(
    id: impl Into<gpui::ElementId>,
    label: SharedString,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(13.0))
        .py(px(6.0))
        .rounded(theme::radius_full())
        .bg(if active {
            theme::accent_soft()
        } else {
            theme::surface_2()
        })
        .border_1()
        .border_color(if active {
            theme::accent()
        } else {
            theme::border_subtle()
        })
        .hover(|s| s.bg(theme::surface_hover()))
        .cursor_pointer()
        .text_size(px(12.5))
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
        .on_click(on_click)
        .child(label)
}
