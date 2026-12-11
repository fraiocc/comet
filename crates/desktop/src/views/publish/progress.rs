use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel, progress_bar,
    status_dot, target_badge,
};
use crate::state::{CometApp, TargetRunState};
use crate::theme;

pub(super) fn render_progress_section(
    app: &CometApp,
    cx: &mut Context<CometApp>,
) -> Option<AnyElement> {
    let progress_section =
        (!app.publish_progress.is_empty() || !app.publish_logs.is_empty()).then(|| {
            let total = app.publish_progress.len().max(1) as f32;
            let done = app
                .publish_progress
                .iter()
                .filter(|p| {
                    matches!(
                        p.state,
                        TargetRunState::Planned(_)
                            | TargetRunState::Succeeded { .. }
                            | TargetRunState::Failed(_)
                    )
                })
                .count() as f32;
            let ratio = if app.publish_running {
                (done / total).max(0.15)
            } else {
                done / total
            };

            animations::fade_up(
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
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::heading())
                                    .child(if app.publish_running {
                                        "Live Publish Progress"
                                    } else {
                                        "Publish Results"
                                    }),
                            )
                            .child(badge(
                                format!(
                                    "{}/{} complete",
                                    done as usize,
                                    app.publish_progress.len()
                                ),
                                if app.publish_running {
                                    BadgeTone::Accent
                                } else {
                                    BadgeTone::Success
                                },
                            )),
                    )
                    .child(progress_bar(
                        ratio,
                        if app.publish_running {
                            theme::primary_blue()
                        } else {
                            theme::success()
                        },
                    ))
                    .child(div().flex().flex_col().gap(px(8.0)).children(
                        app.publish_progress.iter().enumerate().map(|(i, item)| {
                            let (dot_col, animated, status_el) = match &item.state {
                                TargetRunState::Pending => (
                                    theme::subtle(),
                                    false,
                                    badge("Pending", BadgeTone::Neutral).into_any_element(),
                                ),
                                TargetRunState::Running => (
                                    theme::accent(),
                                    true,
                                    badge("Uploading...", BadgeTone::Accent).into_any_element(),
                                ),
                                TargetRunState::Planned(assets) => (
                                    theme::accent(),
                                    false,
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(badge("Dry Run Planned", BadgeTone::Accent))
                                        .children(
                                            assets
                                                .iter()
                                                .map(|a| badge(a.clone(), BadgeTone::Neutral)),
                                        )
                                        .into_any_element(),
                                ),
                                TargetRunState::Succeeded { version_id, url } => {
                                    let url_opt = url.clone();
                                    let row = div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(badge(
                                            format!("Published ({version_id})"),
                                            BadgeTone::Success,
                                        ))
                                        .when_some(url_opt, |el, u| {
                                            let u_copy = u.clone();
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
                                                        this.copy_to_clipboard(
                                                            u_copy.clone(),
                                                            "release URL",
                                                            cx,
                                                        );
                                                    },
                                                )),
                                            )
                                        })
                                        .into_any_element();
                                    (theme::success(), false, row)
                                }
                                TargetRunState::Failed(err) => (
                                    theme::danger(),
                                    false,
                                    badge(err.clone(), BadgeTone::Danger).into_any_element(),
                                ),
                            };

                            inset_panel()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(status_dot(
                                            SharedString::from(format!("pub-dot-{i}")),
                                            dot_col,
                                            animated,
                                        ))
                                        .child(target_badge(item.kind))
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .text_color(theme::heading())
                                                .child(SharedString::from(
                                                    item.external_project_id.clone(),
                                                )),
                                        ),
                                )
                                .child(status_el)
                        }),
                    ))
                    .when(!app.publish_logs.is_empty(), |el| {
                        el.child(
                            div()
                                .id("publish-logs-scroll")
                                .max_h(px(260.0))
                                .overflow_y_scroll()
                                .track_scroll(app.publish_logs_scroll.handle())
                                .on_scroll(app.publish_logs_scroll.wheel_handler())
                                .bg(theme::inset_panel())
                                .border_1()
                                .border_color(theme::border_subtle())
                                .rounded(theme::radius_lg())
                                .p(px(14.0))
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .children(app.publish_logs.iter().map(|line| {
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(theme::muted())
                                        .child(SharedString::from(line.clone()))
                                })),
                        )
                    }),
                "pub-progress-card",
                280,
                10.0,
            )
        });

    progress_section.map(|el| el.into_any_element())
}
