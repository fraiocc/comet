mod config;
mod progress;

use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgba};

use crate::components::{ButtonSize, ButtonVariant, button_with_icon, section_header};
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
        .items_end()
        .justify_between()
        .gap(px(16.0))
        .child(section_header(
            "Publish Release",
            Some(SharedString::from(
                "Ship GitHub Releases or local .jar builds across your configured targets in parallel.",
            )),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .id("pub-toggle-dry-run")
                        .px(px(14.0))
                        .py(px(8.5))
                        .rounded(theme::radius_full())
                        .bg(if app.publish_dry_run {
                            theme::accent_soft()
                        } else {
                            theme::secondary_btn()
                        })
                        .hover(|s| s.bg(theme::secondary_btn_hover()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .on_click(cx.listener(|this, _ev, _window, cx| {
                            if !this.publish_running {
                                this.publish_dry_run = !this.publish_dry_run;
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .w(px(7.0))
                                .h(px(7.0))
                                .rounded(theme::radius_full())
                                .bg(if app.publish_dry_run {
                                    theme::accent()
                                } else {
                                    theme::subtle()
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if app.publish_dry_run {
                                    theme::accent_bright()
                                } else {
                                    theme::muted()
                                })
                                .child(if app.publish_dry_run {
                                    "Dry Run: ON"
                                } else {
                                    "Dry Run"
                                }),
                        ),
                )
                .child(
                    button_with_icon(
                        "pub-launch-btn",
                        "rocket",
                        if app.publish_running {
                            "Publishing..."
                        } else if app.publish_dry_run {
                            "Run Dry Preview"
                        } else {
                            "Publish Release"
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

    let (left_col, right_col) = config::render_config_columns(app, selected_project.as_ref(), cx);
    let progress_section = progress::render_progress_section(app, cx);

    div()
        .flex()
        .flex_col()
        .gap(px(22.0))
        .child(header)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(18.0))
                .child(left_col)
                .child(right_col),
        )
        .when_some(progress_section, |el, panel| el.child(panel))
}

pub(super) fn segmented_choice(
    id: impl Into<gpui::ElementId>,
    label: SharedString,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(12.0))
        .py(px(6.0))
        .rounded(theme::radius_full())
        .bg(if active {
            rgba(0xffffff16).into()
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(rgba(0xffffff0f)).text_color(theme::heading()))
        .cursor_pointer()
        .text_size(px(12.0))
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
