use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{BadgeTone, ButtonSize, ButtonVariant, badge, button, card};
use crate::state::CometApp;
use crate::theme;

pub(super) fn render_history_tab(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    let filter_raw = app
        .history_filter_input
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();
    let filtered: Vec<_> = app
        .merged_history()
        .into_iter()
        .filter(|rec| filter_raw.is_empty() || rec.repo.to_ascii_lowercase().contains(&filter_raw))
        .take(50)
        .collect();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(div().w(px(320.0)).child(app.history_filter_input.clone()))
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            button(
                                "hist-reload",
                                "Refresh",
                                ButtonVariant::Secondary,
                                ButtonSize::Sm,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    this.reload_history(cx);
                                },
                            )),
                        )
                        .child(
                            button(
                                "hist-clear",
                                "Clear Local",
                                ButtonVariant::Danger,
                                ButtonSize::Sm,
                                app.history_records.is_empty(),
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    this.clear_history(cx);
                                },
                            )),
                        ),
                ),
        )
        .child(if filtered.is_empty() {
            card()
                .child(
                    div()
                        .text_size(px(13.5))
                        .text_color(theme::muted())
                        .child("No publish history entries found."),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .children(filtered.into_iter().map(|rec| {
                    card()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_size(px(14.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::heading())
                                                .child(SharedString::from(rec.repo)),
                                        )
                                        .child(badge(rec.tag, BadgeTone::Accent))
                                        .child(badge(rec.source_label, BadgeTone::Neutral)),
                                )
                                .child(
                                    div().text_size(px(12.0)).text_color(theme::subtle()).child(
                                        SharedString::from(format!(
                                            "{} · {}",
                                            rec.asset, rec.time_label
                                        )),
                                    ),
                                ),
                        )
                        .child(div().flex().flex_wrap().gap(px(6.0)).children(
                            rec.results.into_iter().map(|r| {
                                let ok = r.status == "success";
                                badge(
                                    format!("{} ({}): {}", r.kind, r.external_project_id, r.status),
                                    if ok {
                                        BadgeTone::Success
                                    } else {
                                        BadgeTone::Danger
                                    },
                                )
                            }),
                        ))
                }))
                .into_any_element()
        })
}
