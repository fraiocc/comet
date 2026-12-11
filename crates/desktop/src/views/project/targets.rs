use comet_core::ProjectConfig;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel, target_badge,
};
use crate::modals::ActiveModal;
use crate::state::CometApp;
use crate::theme;

use super::meta_kv;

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
            .py(px(28.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::text())
                    .child("No publishing targets configured yet"),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme::muted())
                    .child("Add a Modrinth, Hangar, or CurseForge target to publish directly from Comet Desktop."),
            )
            .child(
                button(
                    "empty-add-target",
                    "+ Add Target",
                    ButtonVariant::Primary,
                    ButtonSize::Sm,
                    false,
                )
                .on_click(cx.listener(move |this, _ev, _window, cx| {
                    this.open_create_target_modal(pid.clone(), cx);
                })),
            )
            .into_any_element();
    }

    let proj_id = project.id.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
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

            card()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(target_badge(target.kind))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::heading())
                                        .child(SharedString::from(
                                            target.external_project_id.clone(),
                                        )),
                                )
                                .child(badge(
                                    if target.enabled {
                                        "Enabled"
                                    } else {
                                        "Disabled"
                                    },
                                    if target.enabled {
                                        BadgeTone::Success
                                    } else {
                                        BadgeTone::Neutral
                                    },
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    button(
                                        edit_id,
                                        "Edit",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Sm,
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            this.open_edit_target_modal(
                                                pid_for_edit.clone(),
                                                target_for_edit.clone(),
                                                cx,
                                            );
                                        },
                                    )),
                                )
                                .child(
                                    button(
                                        toggle_id,
                                        if toggling {
                                            "Updating..."
                                        } else if target.enabled {
                                            "Disable"
                                        } else {
                                            "Enable"
                                        },
                                        if target.enabled {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Primary
                                        },
                                        ButtonSize::Sm,
                                        toggling,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            this.toggle_target_enabled(
                                                tid.clone(),
                                                next_enabled,
                                                cx,
                                            );
                                        },
                                    )),
                                )
                                .child(
                                    button(
                                        del_id,
                                        "Delete",
                                        ButtonVariant::Danger,
                                        ButtonSize::Sm,
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            this.active_modal =
                                                Some(ActiveModal::ConfirmDeleteTarget {
                                                    project_id: pid_for_del.clone(),
                                                    target_id: tid_for_del.clone(),
                                                    kind: kind_for_del,
                                                    external_project_id: ext_for_del.clone(),
                                                });
                                            cx.notify();
                                        },
                                    )),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(16.0))
                        .child(meta_kv("Loaders", &target.loaders.join(", ")))
                        .child(meta_kv("Game Versions", &target.game_versions.join(", ")))
                        .when_some(target.channel.as_deref(), |el, ch| {
                            el.child(meta_kv("Channel", ch))
                        }),
                )
                .when(!target.platform_versions.is_empty(), |el| {
                    let mut platforms: Vec<(&String, &Vec<String>)> =
                        target.platform_versions.iter().collect();
                    platforms.sort_by_key(|(k, _)| k.as_str());
                    el.child(
                        inset_panel()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::accent())
                                    .child("Platform Versions"),
                            )
                            .children(platforms.into_iter().map(|(platform, versions)| {
                                div().text_size(px(12.0)).text_color(theme::muted()).child(
                                    SharedString::from(format!(
                                        "{}: {}",
                                        platform,
                                        versions.join(", ")
                                    )),
                                )
                            })),
                    )
                })
                .when(!target.loader_assets.is_empty(), |el| {
                    el.child(
                        inset_panel()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::accent())
                                    .child("Split-JAR Loader Overrides"),
                            )
                            .children(target.loader_assets.iter().map(|la| {
                                div().text_size(px(12.0)).text_color(theme::muted()).child(
                                    SharedString::from(format!(
                                        "{}  ->  {}",
                                        la.pattern,
                                        la.loaders.join(", ")
                                    )),
                                )
                            })),
                    )
                })
                .when(!target.dependencies.is_empty(), |el| {
                    el.child(div().flex().flex_wrap().gap(px(6.0)).children(
                        target.dependencies.iter().map(|dep| {
                            let name = dep.name.as_deref().unwrap_or(&dep.project_id);
                            let is_ext = dep
                                .external_url
                                .as_deref()
                                .is_some_and(|u| !u.trim().is_empty());
                            badge(
                                if is_ext {
                                    format!("{} ({} • External)", name, dep.dependency_type)
                                } else {
                                    format!("{} ({})", name, dep.dependency_type)
                                },
                                if is_ext {
                                    BadgeTone::Accent
                                } else {
                                    BadgeTone::Neutral
                                },
                            )
                        }),
                    ))
                })
        }))
        .into_any_element()
}
