use comet_core::{ProjectConfig, TargetKind};
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgba};

use crate::components::{ButtonSize, ButtonVariant, button_with_icon, card, inset_panel, ui_icon};
use crate::modals::ActiveModal;
use crate::state::CometApp;
use crate::theme;

fn kind_display(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Modrinth => "Modrinth",
        TargetKind::Hangar => "Hangar",
        TargetKind::CurseForge => "CurseForge",
    }
}

pub(super) fn render_targets_tab(
    app: &CometApp,
    project: &ProjectConfig,
    cx: &mut Context<CometApp>,
) -> impl IntoElement {
    if project.targets.is_empty() {
        let pid = project.id.clone();
        return card()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .py(px(36.0))
            .child(
                div()
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::heading())
                    .child("No targets configured yet"),
            )
            .child(
                div()
                    .text_size(px(13.0))
                    .text_color(theme::muted())
                    .child("Add Modrinth, Hangar, or CurseForge to start publishing."),
            )
            .child(
                div().mt(px(4.0)).child(
                    button_with_icon(
                        "empty-add-target",
                        "plus",
                        "Add Target",
                        ButtonVariant::Primary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.open_create_target_modal(pid.clone(), cx);
                    })),
                ),
            )
            .into_any_element();
    }

    let proj_id = project.id.clone();

    div()
        .flex()
        .flex_wrap()
        .gap(px(16.0))
        .children(project.targets.iter().map(|target| {
            let tid = target.id.clone();
            let next_enabled = !target.enabled;
            let toggling = app.toggling_target.as_deref() == Some(target.id.as_str());
            let toggle_id = SharedString::from(format!("toggle-target-{}", target.id));
            let edit_id = SharedString::from(format!("edit-target-{}", target.id));
            let del_id = SharedString::from(format!("del-target-{}", target.id));

            let target_for_edit = target.clone();
            let pid_for_edit = proj_id.clone();
            let pid_for_del = proj_id.clone();
            let tid_for_del = target.id.clone();
            let kind_for_del = target.kind;
            let ext_for_del = target.external_project_id.clone();

            let velocity_versions = target
                .platform_versions
                .get("velocity")
                .cloned()
                .unwrap_or_default();
            let waterfall_versions = target
                .platform_versions
                .get("waterfall")
                .cloned()
                .unwrap_or_default();

            card()
                .flex_1()
                .min_w(px(360.0))
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_size(px(17.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(theme::heading())
                                                .child(kind_display(target.kind)),
                                        )
                                        .child(
                                            div()
                                                .id(toggle_id)
                                                .px(px(8.0))
                                                .py(px(2.5))
                                                .rounded(theme::radius_full())
                                                .bg(if target.enabled {
                                                    theme::success_bg()
                                                } else {
                                                    rgba(0xffffff0f).into()
                                                })
                                                .hover(|s| s.opacity(0.82))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap(px(5.0))
                                                .on_click(cx.listener(
                                                    move |this, _ev, _window, cx| {
                                                        if !toggling {
                                                            this.toggle_target_enabled(
                                                                tid.clone(),
                                                                next_enabled,
                                                                cx,
                                                            );
                                                        }
                                                    },
                                                ))
                                                .child(
                                                    div()
                                                        .w(px(5.5))
                                                        .h(px(5.5))
                                                        .rounded(theme::radius_full())
                                                        .bg(if target.enabled {
                                                            theme::success()
                                                        } else {
                                                            theme::subtle()
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(if target.enabled {
                                                            theme::success()
                                                        } else {
                                                            theme::muted()
                                                        })
                                                        .child(if toggling {
                                                            "..."
                                                        } else if target.enabled {
                                                            "Active"
                                                        } else {
                                                            "Paused"
                                                        }),
                                                ),
                                        )
                                        .when_some(target.channel.clone(), |el, ch| {
                                            el.child(
                                                div()
                                                    .px(px(8.0))
                                                    .py(px(2.5))
                                                    .rounded(theme::radius_full())
                                                    .bg(rgba(0xffffff0f))
                                                    .text_size(px(11.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme::muted())
                                                    .child(SharedString::from(ch)),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(theme::muted())
                                        .truncate()
                                        .child(SharedString::from(
                                            target.external_project_id.clone(),
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .id(edit_id)
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .rounded(theme::radius_md())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|s| s.bg(rgba(0xffffff0f)))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _ev, _window, cx| {
                                            this.open_edit_target_modal(
                                                pid_for_edit.clone(),
                                                target_for_edit.clone(),
                                                cx,
                                            );
                                        }))
                                        .child(ui_icon("pencil", 15.0, theme::muted())),
                                )
                                .child(
                                    div()
                                        .id(del_id)
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .rounded(theme::radius_md())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .hover(|s| s.bg(theme::danger_bg()))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _ev, _window, cx| {
                                            this.active_modal =
                                                Some(ActiveModal::ConfirmDeleteTarget {
                                                    project_id: pid_for_del.clone(),
                                                    target_id: tid_for_del.clone(),
                                                    kind: kind_for_del,
                                                    external_project_id: ext_for_del.clone(),
                                                });
                                            cx.notify();
                                        }))
                                        .child(ui_icon("trash", 15.0, theme::muted())),
                                ),
                        ),
                )
                .child(
                    inset_panel()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(kv_pills_row(
                            "Loaders / Platforms",
                            target.loaders.to_vec(),
                            true,
                        ))
                        .when(!target.game_versions.is_empty(), |el| {
                            el.child(kv_pills_row(
                                "Game Versions",
                                target.game_versions.iter().take(12).cloned().collect(),
                                false,
                            ))
                        })
                        .when(!velocity_versions.is_empty(), |el| {
                            el.child(kv_pills_row("Velocity", velocity_versions, false))
                        })
                        .when(!waterfall_versions.is_empty(), |el| {
                            el.child(kv_pills_row("Waterfall", waterfall_versions, false))
                        })
                        .when(!target.loader_assets.is_empty(), |el| {
                            el.child(kv_pills_row(
                                "Split JARs",
                                target
                                    .loader_assets
                                    .iter()
                                    .map(|r| format!("{} → {}", r.loaders.join(", "), r.pattern))
                                    .collect(),
                                false,
                            ))
                        })
                        .when(!target.dependencies.is_empty(), |el| {
                            el.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .w(px(118.0))
                                            .text_size(px(11.5))
                                            .text_color(theme::muted())
                                            .child("Dependencies"),
                                    )
                                    .children(target.dependencies.iter().map(|dep| {
                                        let label = dep
                                            .name
                                            .clone()
                                            .unwrap_or_else(|| dep.project_id.clone());
                                        div()
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(theme::radius_sm())
                                            .bg(theme::surface())
                                            .flex()
                                            .items_center()
                                            .gap(px(5.0))
                                            .child(
                                                div()
                                                    .text_size(px(11.5))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme::heading())
                                                    .child(SharedString::from(label)),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .text_color(theme::subtle())
                                                    .child(SharedString::from(
                                                        dep.dependency_type.clone(),
                                                    )),
                                            )
                                    })),
                            )
                        }),
                )
        }))
        .into_any_element()
}

fn kv_pills_row(label: &'static str, values: Vec<String>, accent_tone: bool) -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .w(px(118.0))
                .text_size(px(11.5))
                .text_color(theme::muted())
                .child(label),
        )
        .children(values.into_iter().map(move |val| {
            div()
                .px(px(8.0))
                .py(px(2.5))
                .rounded(theme::radius_sm())
                .bg(if accent_tone {
                    theme::accent_soft()
                } else {
                    theme::surface()
                })
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if accent_tone {
                    theme::accent()
                } else {
                    theme::heading()
                })
                .child(SharedString::from(val))
        }))
}
