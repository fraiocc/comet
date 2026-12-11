use comet_core::ValidationSeverity;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel, target_badge,
};
use crate::state::CometApp;
use crate::theme;

pub(super) fn render_validate_tab(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            card()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            div()
                                .text_size(px(14.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("Live Diagnostics & Target Validation"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme::muted())
                                .child("Verify ~/.comet/config.toml, API connectivity, GitHub releases, and live platform tokens."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            button(
                                "run-doctor-btn",
                                if app.doctor_running {
                                    "Running Doctor..."
                                } else {
                                    "Run Doctor"
                                },
                                ButtonVariant::Secondary,
                                ButtonSize::Sm,
                                app.doctor_running,
                            )
                            .on_click(cx.listener(|this, _ev, _window, cx| {
                                this.run_doctor_check(cx);
                            })),
                        )
                        .child(
                            button(
                                "run-validate-btn",
                                if app.validating_projects {
                                    "Validating..."
                                } else {
                                    "Validate All Targets"
                                },
                                ButtonVariant::Primary,
                                ButtonSize::Sm,
                                app.validating_projects,
                            )
                            .on_click(cx.listener(|this, _ev, _window, cx| {
                                this.run_validate_all(cx);
                            })),
                        ),
                ),
        )
        .when_some(app.doctor_report.as_ref(), |el, report| {
            el.child(
                animations::fade_up(
                    card()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("Doctor Report"),
                        )
                        .children(report.items.iter().map(|item| {
                            let tone = match item.severity {
                                ValidationSeverity::Ok => BadgeTone::Success,
                                ValidationSeverity::Warning => BadgeTone::Warning,
                                ValidationSeverity::Error => BadgeTone::Danger,
                            };
                            let sev_label = match item.severity {
                                ValidationSeverity::Ok => "OK",
                                ValidationSeverity::Warning => "WARN",
                                ValidationSeverity::Error => "ERR",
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
                                        .child(badge(sev_label, tone))
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme::heading())
                                                .child(SharedString::from(item.label.clone())),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(theme::muted())
                                        .child(SharedString::from(item.detail.clone())),
                                )
                        })),
                    "doctor-report-card",
                    240,
                    8.0,
                ),
            )
        })
        .when(!app.validation_results.is_empty(), |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .children(app.validation_results.iter().map(|pv| {
                        card()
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
                                            .text_size(px(14.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::heading())
                                            .child(SharedString::from(format!(
                                                "{} ({})",
                                                pv.display_name, pv.repo_full_name
                                            ))),
                                    )
                                    .when_some(pv.release_message.as_ref(), |el, msg| {
                                        let tone = match pv.release_check_ok {
                                            Some(true) => BadgeTone::Success,
                                            Some(false) => BadgeTone::Danger,
                                            None => BadgeTone::Neutral,
                                        };
                                        el.child(badge(msg.clone(), tone))
                                    }),
                            )
                            .children(pv.targets.iter().map(|tv| {
                                inset_panel()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(target_badge(tv.kind))
                                            .child(
                                                div()
                                                    .text_size(px(13.0))
                                                    .text_color(theme::heading())
                                                    .child(SharedString::from(
                                                        tv.external_project_id.clone(),
                                                    )),
                                            ),
                                    )
                                    .child(badge(
                                        tv.message.clone(),
                                        if tv.ok {
                                            BadgeTone::Success
                                        } else {
                                            BadgeTone::Danger
                                        },
                                    ))
                            }))
                    })),
            )
        })
}
