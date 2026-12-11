use comet_core::TargetKind;
use comet_core::models::TargetDependency;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{BadgeTone, ButtonSize, ButtonVariant, badge, button, inset_panel};
use crate::state::CometApp;
use crate::theme;

use super::{DEP_TYPES, HANGAR_CHANNELS, TargetEditorState, pill_btn, section_box};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_right_column(
    app: &CometApp,
    ed: &TargetEditorState,
    kind: TargetKind,
    enabled: bool,
    filtered_game_versions: Vec<String>,
    show_velocity: bool,
    show_waterfall: bool,
    cx: &mut Context<CometApp>,
) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(16.0))
        // 1. Game Versions searchable multi-select
        .child(
            section_box("Game Versions")
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().flex_1().child(ed.game_version_search_input.clone()))
                        .child(badge(
                            format!("{} selected", ed.selected_game_versions.len()),
                            BadgeTone::Accent,
                        ))
                        .when(!ed.selected_game_versions.is_empty(), |el| {
                            el.child(
                                button(
                                    "te-clear-gv",
                                    "Clear",
                                    ButtonVariant::Ghost,
                                    ButtonSize::Sm,
                                    false,
                                )
                                .on_click(cx.listener(
                                    |this, _ev, _window, cx| {
                                        if let Some(editor) = this.target_editor.as_mut() {
                                            editor.selected_game_versions.clear();
                                            cx.notify();
                                        }
                                    },
                                )),
                            )
                        }),
                )
                .child(
                    div()
                        .id("te-gv-scroll")
                        .max_h(px(148.0))
                        .overflow_y_scroll()
                        .track_scroll(ed.game_versions_scroll.handle())
                        .on_scroll(ed.game_versions_scroll.wheel_handler())
                        .bg(theme::inset_panel())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .rounded(theme::radius_md())
                        .p(px(8.0))
                        .flex()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(filtered_game_versions.into_iter().map(|ver| {
                            let selected = ed.selected_game_versions.contains(&ver);
                            let ver_c = ver.clone();
                            pill_btn(
                                SharedString::from(format!("te-gv-{ver}")),
                                SharedString::from(ver),
                                selected,
                                false,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if let Some(editor) = this.target_editor.as_mut() {
                                        if let Some(pos) = editor
                                            .selected_game_versions
                                            .iter()
                                            .position(|v| v == &ver_c)
                                        {
                                            editor.selected_game_versions.remove(pos);
                                        } else {
                                            editor.selected_game_versions.push(ver_c.clone());
                                        }
                                        cx.notify();
                                    }
                                }),
                            )
                        })),
                ),
        )
        // 2. Automatic Velocity Versions picker
        .when(show_velocity, |el| {
            el.child(
                section_box("Velocity Versions").child(
                    div()
                        .id("te-vel-scroll")
                        .max_h(px(108.0))
                        .overflow_y_scroll()
                        .track_scroll(ed.velocity_versions_scroll.handle())
                        .on_scroll(ed.velocity_versions_scroll.wheel_handler())
                        .bg(theme::inset_panel())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .rounded(theme::radius_md())
                        .p(px(8.0))
                        .flex()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(app.minecraft_meta.velocity_versions.iter().map(|ver| {
                            let selected = ed.selected_velocity_versions.contains(ver);
                            let ver_c = ver.clone();
                            pill_btn(
                                SharedString::from(format!("te-vel-{ver}")),
                                SharedString::from(ver.clone()),
                                selected,
                                false,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if let Some(editor) = this.target_editor.as_mut() {
                                        if let Some(pos) = editor
                                            .selected_velocity_versions
                                            .iter()
                                            .position(|v| v == &ver_c)
                                        {
                                            editor.selected_velocity_versions.remove(pos);
                                        } else {
                                            editor.selected_velocity_versions.push(ver_c.clone());
                                        }
                                        cx.notify();
                                    }
                                }),
                            )
                        })),
                ),
            )
        })
        // 3. Automatic Waterfall / BungeeCord Versions picker
        .when(show_waterfall, |el| {
            el.child(
                section_box("Waterfall / BungeeCord Versions").child(
                    div()
                        .id("te-wf-scroll")
                        .max_h(px(108.0))
                        .overflow_y_scroll()
                        .track_scroll(ed.waterfall_versions_scroll.handle())
                        .on_scroll(ed.waterfall_versions_scroll.wheel_handler())
                        .bg(theme::inset_panel())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .rounded(theme::radius_md())
                        .p(px(8.0))
                        .flex()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(app.minecraft_meta.waterfall_versions.iter().map(|ver| {
                            let selected = ed.selected_waterfall_versions.contains(ver);
                            let ver_c = ver.clone();
                            pill_btn(
                                SharedString::from(format!("te-wf-{ver}")),
                                SharedString::from(ver.clone()),
                                selected,
                                false,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if let Some(editor) = this.target_editor.as_mut() {
                                        if let Some(pos) = editor
                                            .selected_waterfall_versions
                                            .iter()
                                            .position(|v| v == &ver_c)
                                        {
                                            editor.selected_waterfall_versions.remove(pos);
                                        } else {
                                            editor.selected_waterfall_versions.push(ver_c.clone());
                                        }
                                        cx.notify();
                                    }
                                }),
                            )
                        })),
                ),
            )
        })
        // 4. Hangar Release Channel
        .when(kind == TargetKind::Hangar, |el| {
            el.child(
                section_box("Release Channel").child(div().flex().gap(px(6.0)).children(
                    HANGAR_CHANNELS.iter().map(|ch| {
                        let ch_s = (*ch).to_string();
                        let active = ed.channel.eq_ignore_ascii_case(ch);
                        pill_btn(
                            SharedString::from(format!("te-ch-{ch}")),
                            SharedString::from(*ch),
                            active,
                            false,
                            cx.listener(move |this, _ev, _window, cx| {
                                if let Some(editor) = this.target_editor.as_mut() {
                                    editor.channel = ch_s.clone();
                                    cx.notify();
                                }
                            }),
                        )
                    }),
                )),
            )
        })
        // 5. Dependencies
        .child(
            section_box("Dependencies")
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme::subtle())
                                .child(format!("{} configured", ed.dependencies.len())),
                        )
                        .when(kind != TargetKind::CurseForge, |el| {
                            el.child(
                                button(
                                    "te-copy-prev-deps",
                                    if ed.loading_latest_deps {
                                        "Loading..."
                                    } else {
                                        "Same as previous version"
                                    },
                                    ButtonVariant::Secondary,
                                    ButtonSize::Sm,
                                    ed.loading_latest_deps,
                                )
                                .on_click(cx.listener(
                                    |this, _ev, _window, cx| {
                                        this.load_latest_target_dependencies(cx);
                                    },
                                )),
                            )
                        }),
                )
                .when(!ed.dependencies.is_empty(), |el| {
                    el.child(div().flex().flex_col().gap(px(6.0)).children(
                        ed.dependencies.iter().enumerate().map(|(idx, dep)| {
                            let label = dep.name.as_deref().unwrap_or(&dep.project_id).to_string();
                            let is_external = dep
                                .external_url
                                .as_deref()
                                .is_some_and(|u| !u.trim().is_empty());
                            inset_panel()
                                .py(px(7.0))
                                .px(px(10.0))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .flex_wrap()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme::heading())
                                                .child(SharedString::from(label)),
                                        )
                                        .child(badge(
                                            dep.dependency_type.clone(),
                                            BadgeTone::Neutral,
                                        ))
                                        .when(is_external, |el| {
                                            el.child(badge("External", BadgeTone::Accent))
                                        }),
                                )
                                .child(
                                    button(
                                        SharedString::from(format!("te-rm-dep-{idx}")),
                                        "×",
                                        ButtonVariant::Ghost,
                                        ButtonSize::Sm,
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            if let Some(editor) = this.target_editor.as_mut()
                                                && idx < editor.dependencies.len()
                                            {
                                                editor.dependencies.remove(idx);
                                                cx.notify();
                                            }
                                        },
                                    )),
                                )
                        }),
                    ))
                })
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(div().flex_1().child(ed.dep_project_id_input.clone()))
                        .child(div().flex_1().child(ed.dep_name_input.clone())),
                )
                .when(kind == TargetKind::Hangar, |el| {
                    el.child(ed.dep_external_url_input.clone())
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(div().flex().flex_wrap().gap(px(5.0)).children(
                            DEP_TYPES.iter().map(|dt| {
                                let dt_s = (*dt).to_string();
                                let active = ed.dep_type == *dt;
                                pill_btn(
                                    SharedString::from(format!("te-dt-{dt}")),
                                    SharedString::from(*dt),
                                    active,
                                    false,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        if let Some(editor) = this.target_editor.as_mut() {
                                            editor.dep_type = dt_s.clone();
                                            cx.notify();
                                        }
                                    }),
                                )
                            }),
                        ))
                        .child(
                            button(
                                "te-add-dep",
                                "+ Add Dep",
                                ButtonVariant::Secondary,
                                ButtonSize::Sm,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    if let Some(editor) = this.target_editor.as_mut() {
                                        let pid = editor
                                            .dep_project_id_input
                                            .read(cx)
                                            .value()
                                            .trim()
                                            .to_string();
                                        let name_raw = editor
                                            .dep_name_input
                                            .read(cx)
                                            .value()
                                            .trim()
                                            .to_string();
                                        let ext_raw = editor
                                            .dep_external_url_input
                                            .read(cx)
                                            .value()
                                            .trim()
                                            .to_string();
                                        if !pid.is_empty() || !name_raw.is_empty() {
                                            editor.dependencies.push(TargetDependency {
                                                project_id: if pid.is_empty() {
                                                    name_raw.clone()
                                                } else {
                                                    pid
                                                },
                                                name: if name_raw.is_empty() {
                                                    None
                                                } else {
                                                    Some(name_raw)
                                                },
                                                dependency_type: editor.dep_type.clone(),
                                                external_url: if ext_raw.is_empty() {
                                                    None
                                                } else {
                                                    Some(ext_raw)
                                                },
                                                hangar_project_id: None,
                                            });
                                            editor
                                                .dep_project_id_input
                                                .update(cx, |i, cx| i.clear(cx));
                                            editor.dep_name_input.update(cx, |i, cx| i.clear(cx));
                                            editor
                                                .dep_external_url_input
                                                .update(cx, |i, cx| i.clear(cx));
                                            cx.notify();
                                        }
                                    }
                                },
                            )),
                        ),
                ),
        )
        // 6. Changelog Override & Active/Paused toggle
        .child(
            section_box("Changelog Override & Status")
                .child(ed.description_override_input.clone())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme::muted())
                                .child("Target Status"),
                        )
                        .child(pill_btn(
                            "te-toggle-enabled",
                            if enabled { "Active" } else { "Paused" }.into(),
                            enabled,
                            false,
                            cx.listener(|this, _ev, _window, cx| {
                                if let Some(editor) = this.target_editor.as_mut() {
                                    editor.enabled = !editor.enabled;
                                    cx.notify();
                                }
                            }),
                        )),
                ),
        )
}
