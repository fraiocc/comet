use gpui::{AnyElement, Context, FontWeight, Hsla, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, badge, button, card, progress_bar, status_dot,
    target_badge,
};
use crate::state::{CometApp, TargetProgress, TargetRunState};
use crate::theme;
use crate::web_auth;

pub(super) fn render_progress_section(
    app: &CometApp,
    cx: &mut Context<CometApp>,
) -> Option<AnyElement> {
    if app.publish_progress.is_empty() && app.publish_logs.is_empty() {
        return None;
    }

    let total_count = app.publish_progress.len();
    let succeeded_count = app
        .publish_progress
        .iter()
        .filter(|p| {
            matches!(
                p.state,
                TargetRunState::Succeeded { .. } | TargetRunState::Planned(_)
            )
        })
        .count();
    let failed_count = app
        .publish_progress
        .iter()
        .filter(|p| matches!(p.state, TargetRunState::Failed(_)))
        .count();
    let done_count = succeeded_count + failed_count;

    let ratio = if total_count == 0 {
        if app.publish_running { 0.25 } else { 1.0 }
    } else if app.publish_running {
        (done_count as f32 / total_count as f32).max(0.14)
    } else {
        done_count as f32 / total_count as f32
    };
    let pct_label = format!("{}%", (ratio * 100.0).round() as u32);

    let (header_icon, header_bg, header_fg, title_text, bar_col) = if app.publish_running {
        (
            "↑",
            theme::accent_soft(),
            theme::accent(),
            "Publishing Release",
            theme::primary_blue(),
        )
    } else if failed_count > 0 && succeeded_count == 0 {
        (
            "!",
            theme::danger_bg(),
            theme::danger(),
            "Publish Failed",
            theme::danger(),
        )
    } else if failed_count > 0 {
        (
            "!",
            theme::warning_bg(),
            theme::warning(),
            "Completed with Warnings",
            theme::warning(),
        )
    } else if app.publish_dry_run {
        (
            "✓",
            theme::accent_soft(),
            theme::accent(),
            "Dry-Run Plan Ready",
            theme::primary_blue(),
        )
    } else {
        (
            "✓",
            theme::success_bg(),
            theme::success(),
            "Release Published",
            theme::success(),
        )
    };

    let all_logs_text = app.publish_logs.join("\n");

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(11.0))
                .child(
                    div()
                        .w(px(30.0))
                        .h(px(30.0))
                        .rounded(theme::radius_md())
                        .bg(header_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(header_fg)
                        .child(header_icon),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_size(px(14.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child(title_text),
                        )
                        .child(div().text_size(px(11.5)).text_color(theme::muted()).child(
                            SharedString::from(format!(
                                "{done_count} of {total_count} target(s) finished"
                            )),
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .when(failed_count > 0, |el| {
                    el.child(badge(format!("{failed_count} failed"), BadgeTone::Danger))
                })
                .child(badge(
                    pct_label,
                    if app.publish_running {
                        BadgeTone::Accent
                    } else if failed_count > 0 {
                        BadgeTone::Danger
                    } else {
                        BadgeTone::Success
                    },
                )),
        );

    let progress_track = progress_bar(ratio, bar_col);

    let target_cards = div().flex().flex_wrap().gap(px(10.0)).children(
        app.publish_progress
            .iter()
            .enumerate()
            .map(|(i, item)| render_target_card(i, item, cx)),
    );

    let log_panel = (!app.publish_logs.is_empty()).then(|| {
        let log_count = app.publish_logs.len();
        let copy_payload = all_logs_text.clone();
        div()
            .rounded(theme::radius_lg())
            .bg(theme::inset_panel())
            .border_1()
            .border_color(theme::border_subtle())
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(14.0))
                    .py(px(9.0))
                    .border_b_1()
                    .border_color(theme::border_subtle())
                    .bg(theme::sidebar_bg())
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
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child("Activity Log"),
                            )
                            .child(badge(format!("{log_count} events"), BadgeTone::Neutral)),
                    )
                    .child(
                        button(
                            "pub-copy-logs",
                            "Copy Log",
                            ButtonVariant::Ghost,
                            ButtonSize::Sm,
                            false,
                        )
                        .on_click(cx.listener(
                            move |this, _ev, _window, cx| {
                                this.copy_to_clipboard(copy_payload.clone(), "publish log", cx);
                            },
                        )),
                    ),
            )
            .child(
                div()
                    .id("publish-logs-scroll")
                    .max_h(px(230.0))
                    .overflow_y_scroll()
                    .track_scroll(app.publish_logs_scroll.handle())
                    .on_scroll(app.publish_logs_scroll.wheel_handler())
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .children(app.publish_logs.iter().enumerate().map(|(idx, line)| {
                        let (dot_col, text_col) = classify_log_line(line);
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .child(
                                div()
                                    .w(px(20.0))
                                    .flex_shrink_0()
                                    .text_size(px(10.5))
                                    .text_color(theme::subtle())
                                    .child(SharedString::from(format!("{:02}", idx + 1))),
                            )
                            .child(
                                div()
                                    .w(px(5.0))
                                    .h(px(5.0))
                                    .flex_shrink_0()
                                    .rounded(theme::radius_full())
                                    .bg(dot_col),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(12.0))
                                    .text_color(text_col)
                                    .child(SharedString::from(line.clone())),
                            )
                    })),
            )
    });

    Some(
        animations::fade_up(
            card()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(header)
                .child(progress_track)
                .when(!app.publish_progress.is_empty(), |el| {
                    el.child(target_cards)
                })
                .when_some(log_panel, |el, panel| el.child(panel)),
            "pub-progress-card",
            260,
            10.0,
        )
        .into_any_element(),
    )
}

fn render_target_card(
    i: usize,
    item: &TargetProgress,
    cx: &mut Context<CometApp>,
) -> impl IntoElement + use<> {
    let (border_col, dot_col, animated, state_badge) = match &item.state {
        TargetRunState::Pending => (
            theme::border_subtle(),
            theme::subtle(),
            false,
            badge("Queued", BadgeTone::Neutral),
        ),
        TargetRunState::Running => (
            theme::accent(),
            theme::accent(),
            true,
            badge("Uploading...", BadgeTone::Accent),
        ),
        TargetRunState::Planned(_) => (
            theme::border_card(),
            theme::accent(),
            false,
            badge("Planned", BadgeTone::Accent),
        ),
        TargetRunState::Succeeded { .. } => (
            theme::success_bg(),
            theme::success(),
            false,
            badge("Published", BadgeTone::Success),
        ),
        TargetRunState::Failed(_) => (
            theme::danger_border(),
            theme::danger(),
            false,
            badge("Failed", BadgeTone::Danger),
        ),
    };

    let detail_el: Option<AnyElement> = match &item.state {
        TargetRunState::Pending => Some(
            div()
                .text_size(px(11.5))
                .text_color(theme::subtle())
                .child("Waiting for upload slot...")
                .into_any_element(),
        ),
        TargetRunState::Running => Some(
            div()
                .text_size(px(11.5))
                .text_color(theme::accent())
                .child("Uploading release artifact & metadata...")
                .into_any_element(),
        ),
        TargetRunState::Planned(assets) => Some(
            div()
                .flex()
                .flex_wrap()
                .gap(px(5.0))
                .children(assets.iter().map(|a| badge(a.clone(), BadgeTone::Neutral)))
                .into_any_element(),
        ),
        TargetRunState::Succeeded { version_id, url } => {
            let url_open = url.clone();
            let url_copy = url.clone();
            Some(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::muted())
                            .truncate()
                            .child(SharedString::from(format!("Version · {version_id}"))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .when_some(url_open, |el, u| {
                                el.child(
                                    button(
                                        SharedString::from(format!("open-url-{i}")),
                                        "Open",
                                        ButtonVariant::Ghost,
                                        ButtonSize::Sm,
                                        false,
                                    )
                                    .on_click(
                                        move |_ev, _window, _cx| {
                                            let _ = web_auth::open_browser(&u);
                                        },
                                    ),
                                )
                            })
                            .when_some(url_copy, |el, u| {
                                el.child(
                                    button(
                                        SharedString::from(format!("copy-url-{i}")),
                                        "Copy URL",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Sm,
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            this.copy_to_clipboard(u.clone(), "release URL", cx);
                                        },
                                    )),
                                )
                            }),
                    )
                    .into_any_element(),
            )
        }
        TargetRunState::Failed(err) => Some(
            div()
                .px(px(10.0))
                .py(px(7.0))
                .rounded(theme::radius_md())
                .bg(theme::danger_bg())
                .text_size(px(11.5))
                .text_color(theme::danger())
                .child(SharedString::from(err.clone()))
                .into_any_element(),
        ),
    };

    div()
        .flex_1()
        .min_w(px(280.0))
        .p(px(14.0))
        .rounded(theme::radius_lg())
        .bg(theme::inset_panel())
        .border_1()
        .border_color(border_col)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .min_w_0()
                        .child(status_dot(
                            SharedString::from(format!("pub-dot-{i}")),
                            dot_col,
                            animated,
                        ))
                        .child(target_badge(item.kind))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::heading())
                                .truncate()
                                .child(SharedString::from(item.external_project_id.clone())),
                        ),
                )
                .child(state_badge),
        )
        .when_some(detail_el, |el, detail| el.child(detail))
}

fn classify_log_line(line: &str) -> (Hsla, Hsla) {
    let lower = line.to_ascii_lowercase();
    if lower.contains("failed") || lower.contains("error") {
        (theme::danger(), theme::danger())
    } else if lower.contains("published") || lower.contains("verified") || lower.contains("done") {
        (theme::success(), theme::text())
    } else if lower.contains("publishing")
        || lower.contains("downloading")
        || lower.contains("resolved")
    {
        (theme::accent(), theme::text())
    } else {
        (theme::subtle(), theme::muted())
    }
}
