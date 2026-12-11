use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel};
use crate::state::CometApp;
use crate::theme;

pub(super) fn render_changelog_tab(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            card()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .text_size(px(14.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child("Conventional Commits Changelog Generator"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(div().flex_1().child(app.changelog_repo_input.clone()))
                        .child(
                            button(
                                "cl-browse-repo",
                                "Browse Repo...",
                                ButtonVariant::Secondary,
                                ButtonSize::Md,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    this.browse_changelog_repo(cx);
                                },
                            )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(div().flex_1().child(app.changelog_from_input.clone()))
                        .child(div().w(px(180.0)).child(app.changelog_to_input.clone()))
                        .child(
                            button(
                                "cl-toggle-chores",
                                if app.changelog_include_chores {
                                    "Include Chores: ON"
                                } else {
                                    "Include Chores: OFF"
                                },
                                ButtonVariant::Secondary,
                                ButtonSize::Md,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    this.changelog_include_chores = !this.changelog_include_chores;
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            button(
                                "cl-generate",
                                "Generate",
                                ButtonVariant::Primary,
                                ButtonSize::Md,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    this.run_generate_changelog(cx);
                                },
                            )),
                        ),
                )
                .when_some(app.changelog_error.as_ref(), |el, err| {
                    el.child(
                        div()
                            .px(px(12.0))
                            .py(px(8.0))
                            .rounded(theme::radius_md())
                            .bg(theme::danger_bg())
                            .text_size(px(12.5))
                            .text_color(theme::danger())
                            .child(SharedString::from(err.clone())),
                    )
                }),
        )
        .when_some(app.changelog_result.as_ref(), |el, generated| {
            let md_copy = generated.markdown.clone();
            let range_label = format!(
                "{}..{} ({} commits)",
                generated.from_ref.as_deref().unwrap_or("root"),
                generated.to_ref,
                generated.commit_count
            );

            el.child(animations::fade_up(
                card()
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
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::heading())
                                            .child("Generated Markdown"),
                                    )
                                    .child(badge(range_label, BadgeTone::Accent)),
                            )
                            .child(
                                button(
                                    "cl-copy-md",
                                    "Copy Markdown",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Sm,
                                    false,
                                )
                                .on_click(cx.listener(
                                    move |this, _ev, _window, cx| {
                                        this.copy_to_clipboard(md_copy.clone(), "changelog", cx);
                                    },
                                )),
                            ),
                    )
                    .child(inset_panel().flex().flex_col().gap(px(4.0)).children(
                        generated.markdown.lines().map(|line| {
                            let is_heading = line.starts_with('#');
                            div()
                                .text_size(px(if is_heading { 13.5 } else { 12.5 }))
                                .font_weight(if is_heading {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if is_heading {
                                    theme::heading()
                                } else {
                                    theme::text()
                                })
                                .child(SharedString::from(line.to_string()))
                        }),
                    )),
                "cl-result-card",
                260,
                10.0,
            ))
        })
}
