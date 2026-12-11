use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel};
use crate::state::{CometApp, format_bytes};
use crate::theme;

use super::kv;

pub(super) fn render_inspect_tab(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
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
                        .child("Inspect Minecraft Mod / Plugin JAR"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(div().flex_1().child(app.inspect_path_input.clone()))
                        .child(
                            button(
                                "inspect-browse",
                                "Browse...",
                                ButtonVariant::Secondary,
                                ButtonSize::Md,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    this.browse_inspect_jar(cx);
                                },
                            )),
                        )
                        .child(
                            button(
                                "inspect-run",
                                "Inspect",
                                ButtonVariant::Primary,
                                ButtonSize::Md,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    this.run_inspect_jar(cx);
                                },
                            )),
                        ),
                )
                .when_some(app.inspect_error.as_ref(), |el, err| {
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
        .when_some(app.inspect_result.as_ref(), |el, meta| {
            let sha_copy = meta.sha256.clone();
            el.child(animations::fade_up(
                card()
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
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .text_size(px(16.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::heading())
                                            .child(SharedString::from(
                                                meta.name
                                                    .clone()
                                                    .unwrap_or_else(|| meta.file_name.clone()),
                                            )),
                                    )
                                    .when_some(meta.version.as_ref(), |el, v| {
                                        el.child(badge(v.clone(), BadgeTone::Accent))
                                    }),
                            )
                            .child(badge(format_bytes(meta.size_bytes), BadgeTone::Neutral)),
                    )
                    .child(
                        div().flex().flex_wrap().gap(px(6.0)).children(
                            meta.loaders
                                .iter()
                                .map(|l| badge(l.clone(), BadgeTone::Success)),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(20.0))
                            .when_some(meta.id.as_deref(), |el, id| el.child(kv("ID", id)))
                            .when_some(meta.api_version.as_deref(), |el, v| {
                                el.child(kv("API Version", v))
                            })
                            .when(!meta.authors.is_empty(), |el| {
                                el.child(kv("Authors", &meta.authors.join(", ")))
                            })
                            .when(!meta.descriptors_found.is_empty(), |el| {
                                el.child(kv("Descriptors", &meta.descriptors_found.join(", ")))
                            }),
                    )
                    .when(!meta.dependencies.is_empty(), |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(theme::subtle())
                                        .child("Dependencies"),
                                )
                                .child(
                                    div().flex().flex_wrap().gap(px(6.0)).children(
                                        meta.dependencies
                                            .iter()
                                            .map(|d| badge(d.clone(), BadgeTone::Neutral)),
                                    ),
                                ),
                        )
                    })
                    .child(
                        inset_panel()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(theme::subtle())
                                            .child("SHA-256"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme::accent())
                                            .truncate()
                                            .child(SharedString::from(meta.sha256.clone())),
                                    ),
                            )
                            .child(
                                button(
                                    "copy-jar-sha256",
                                    "Copy SHA-256",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Sm,
                                    false,
                                )
                                .on_click(cx.listener(
                                    move |this, _ev, _window, cx| {
                                        this.copy_to_clipboard(sha_copy.clone(), "SHA-256", cx);
                                    },
                                )),
                            ),
                    ),
                "inspect-result-card",
                260,
                10.0,
            ))
        })
}
