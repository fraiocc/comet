use comet_core::{LoaderAsset, ProviderProjectOption, TargetKind};
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{BadgeTone, ButtonSize, ButtonVariant, badge, button, inset_panel};
use crate::state::CometApp;
use crate::theme;

use super::{LoaderCategory, TargetEditorState, pill_btn, section_box};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_left_column(
    _app: &CometApp,
    ed: &TargetEditorState,
    is_edit: bool,
    kind: TargetKind,
    manual_id_mode: bool,
    loading_projects: bool,
    provider_error: Option<String>,
    provider_username: Option<String>,
    current_ext_id: String,
    filtered_provider_projects: Vec<ProviderProjectOption>,
    loader_options: Vec<String>,
    cx: &mut Context<CometApp>,
) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(16.0))
        // 1. Platform selector
        .child(
            section_box("Platform").child(
                div().flex().gap(px(8.0)).children(
                    [
                        TargetKind::Modrinth,
                        TargetKind::Hangar,
                        TargetKind::CurseForge,
                    ]
                    .into_iter()
                    .map(|k| {
                        let label = match k {
                            TargetKind::Modrinth => "Modrinth",
                            TargetKind::Hangar => "Hangar",
                            TargetKind::CurseForge => "CurseForge",
                        };
                        let active = kind == k;
                        pill_btn(
                            SharedString::from(format!("te-kind-{label}")),
                            label.into(),
                            active,
                            is_edit,
                            cx.listener(move |this, _ev, _window, cx| {
                                if let Some(editor) = this.target_editor.as_mut()
                                    && editor.editing_target_id.is_none()
                                {
                                    editor.kind = k;
                                    editor.provider_projects.clear();
                                    editor.provider_username = None;
                                    editor.provider_projects_error = None;
                                    if k == TargetKind::Hangar {
                                        editor.selected_loaders = vec!["paper".to_string()];
                                    }
                                    cx.notify();
                                }
                            }),
                        )
                    }),
                ),
            ),
        )
        // 2. API Token + Load Projects
        .child(
            section_box("API Token & Project Discovery")
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().flex_1().child(ed.token_input.clone()))
                        .when(kind != TargetKind::CurseForge, |el| {
                            el.child(
                                button(
                                    "te-load-projects",
                                    if loading_projects {
                                        "Loading..."
                                    } else {
                                        "Load Projects"
                                    },
                                    ButtonVariant::Secondary,
                                    ButtonSize::Sm,
                                    loading_projects,
                                )
                                .on_click(cx.listener(
                                    |this, _ev, _window, cx| {
                                        this.load_provider_projects(cx);
                                    },
                                )),
                            )
                        }),
                )
                .when(is_edit, |el| {
                    el.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::subtle())
                            .child("Existing token is pre-filled. Edit to rotate your API token."),
                    )
                })
                .when_some(provider_error, |el, err| {
                    el.child(
                        div()
                            .px(px(10.0))
                            .py(px(6.0))
                            .rounded(theme::radius_md())
                            .bg(theme::danger_bg())
                            .text_size(px(12.0))
                            .text_color(theme::danger())
                            .child(SharedString::from(err)),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(div().text_size(px(12.0)).text_color(theme::muted()).child(
                            if let Some(user) = provider_username {
                                SharedString::from(format!("Signed in as {user}"))
                            } else {
                                SharedString::from("Target Project ID / Slug")
                            },
                        ))
                        .when(!ed.provider_projects.is_empty(), |el| {
                            el.child(
                                button(
                                    "te-toggle-manual-id",
                                    if manual_id_mode {
                                        "Pick from List"
                                    } else {
                                        "Enter ID Manually"
                                    },
                                    ButtonVariant::Ghost,
                                    ButtonSize::Sm,
                                    false,
                                )
                                .on_click(cx.listener(
                                    |this, _ev, _window, cx| {
                                        if let Some(editor) = this.target_editor.as_mut() {
                                            editor.manual_id_mode = !editor.manual_id_mode;
                                            cx.notify();
                                        }
                                    },
                                )),
                            )
                        }),
                )
                .child(if manual_id_mode || ed.provider_projects.is_empty() {
                    ed.external_project_id_input.clone().into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(ed.provider_search_input.clone())
                        .child(
                            div()
                                .id("te-provider-projects-scroll")
                                .max_h(px(150.0))
                                .overflow_y_scroll()
                                .track_scroll(ed.provider_list_scroll.handle())
                                .on_scroll(ed.provider_list_scroll.wheel_handler())
                                .bg(theme::inset_panel())
                                .border_1()
                                .border_color(theme::border_subtle())
                                .rounded(theme::radius_md())
                                .p(px(6.0))
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .children(filtered_provider_projects.into_iter().enumerate().map(
                                    |(i, proj)| {
                                        let pick_val = if kind == TargetKind::Hangar {
                                            proj.slug.clone()
                                        } else {
                                            proj.id.clone()
                                        };
                                        let active = current_ext_id == pick_val
                                            || current_ext_id == proj.slug
                                            || current_ext_id == proj.id;
                                        div()
                                            .id(SharedString::from(format!("te-prov-proj-{i}")))
                                            .px(px(10.0))
                                            .py(px(7.0))
                                            .rounded(theme::radius_sm())
                                            .bg(if active {
                                                theme::accent_soft()
                                            } else {
                                                gpui::transparent_black()
                                            })
                                            .hover(|s| s.bg(theme::surface_hover()))
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(8.0))
                                            .on_click(cx.listener(move |this, _ev, _window, cx| {
                                                if let Some(editor) = this.target_editor.as_mut() {
                                                    editor.external_project_id_input.update(
                                                        cx,
                                                        |inp, cx| {
                                                            inp.set_value(pick_val.clone(), cx)
                                                        },
                                                    );
                                                    cx.notify();
                                                }
                                            }))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .text_size(px(12.5))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(theme::heading())
                                                            .truncate()
                                                            .child(SharedString::from(
                                                                proj.title.clone(),
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(11.0))
                                                            .text_color(theme::subtle())
                                                            .truncate()
                                                            .child(SharedString::from(format!(
                                                                "{} ({})",
                                                                proj.slug, proj.id
                                                            ))),
                                                    ),
                                            )
                                            .when(!proj.project_type.is_empty(), |el| {
                                                el.child(badge(
                                                    proj.project_type.clone(),
                                                    BadgeTone::Neutral,
                                                ))
                                            })
                                    },
                                )),
                        )
                        .into_any_element()
                }),
        )
        // 3. Loaders / Platforms
        .child(
            section_box(if kind == TargetKind::Hangar {
                "Platforms"
            } else {
                "Loaders"
            })
            .when(kind != TargetKind::Hangar, |el| {
                el.child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(pill_btn(
                            "te-cat-plugins",
                            "Plugins".into(),
                            ed.loader_category == LoaderCategory::Plugins,
                            false,
                            cx.listener(|this, _ev, _window, cx| {
                                if let Some(editor) = this.target_editor.as_mut() {
                                    editor.loader_category = LoaderCategory::Plugins;
                                    cx.notify();
                                }
                            }),
                        ))
                        .child(pill_btn(
                            "te-cat-mods",
                            "Mods".into(),
                            ed.loader_category == LoaderCategory::Mods,
                            false,
                            cx.listener(|this, _ev, _window, cx| {
                                if let Some(editor) = this.target_editor.as_mut() {
                                    editor.loader_category = LoaderCategory::Mods;
                                    cx.notify();
                                }
                            }),
                        )),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .children(loader_options.into_iter().map(|loader| {
                        let selected = ed
                            .selected_loaders
                            .iter()
                            .any(|l| l.eq_ignore_ascii_case(&loader));
                        let loader_c = loader.clone();
                        pill_btn(
                            SharedString::from(format!("te-loader-{loader}")),
                            SharedString::from(loader),
                            selected,
                            false,
                            cx.listener(move |this, _ev, _window, cx| {
                                if let Some(editor) = this.target_editor.as_mut() {
                                    if let Some(pos) = editor
                                        .selected_loaders
                                        .iter()
                                        .position(|l| l.eq_ignore_ascii_case(&loader_c))
                                    {
                                        editor.selected_loaders.remove(pos);
                                    } else {
                                        editor.selected_loaders.push(loader_c.clone());
                                    }
                                    cx.notify();
                                }
                            }),
                        )
                    })),
            ),
        )
        // 4. Split JARs per Loader
        .child(
            section_box("Split JARs per Loader")
                .when(!ed.loader_assets.is_empty(), |el| {
                    el.child(div().flex().flex_col().gap(px(6.0)).children(
                        ed.loader_assets.iter().enumerate().map(|(idx, rule)| {
                            inset_panel()
                                .py(px(8.0))
                                .px(px(10.0))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(div().text_size(px(12.0)).text_color(theme::text()).child(
                                    SharedString::from(format!(
                                        "{}  →  {}",
                                        rule.pattern,
                                        rule.loaders.join(", ")
                                    )),
                                ))
                                .child(
                                    button(
                                        SharedString::from(format!("te-rm-split-{idx}")),
                                        "×",
                                        ButtonVariant::Ghost,
                                        ButtonSize::Sm,
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            if let Some(editor) = this.target_editor.as_mut()
                                                && idx < editor.loader_assets.len()
                                            {
                                                editor.loader_assets.remove(idx);
                                                cx.notify();
                                            }
                                        },
                                    )),
                                )
                        }),
                    ))
                })
                .child(ed.split_pattern_input.clone())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(div().flex().flex_wrap().gap(px(5.0)).children(
                            ed.selected_loaders.iter().map(|loader| {
                                let active = ed.split_selected_loaders.contains(loader);
                                let l_c = loader.clone();
                                pill_btn(
                                    SharedString::from(format!("te-split-l-{loader}")),
                                    SharedString::from(loader.clone()),
                                    active,
                                    false,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        if let Some(editor) = this.target_editor.as_mut() {
                                            if let Some(pos) = editor
                                                .split_selected_loaders
                                                .iter()
                                                .position(|x| x == &l_c)
                                            {
                                                editor.split_selected_loaders.remove(pos);
                                            } else {
                                                editor.split_selected_loaders.push(l_c.clone());
                                            }
                                            cx.notify();
                                        }
                                    }),
                                )
                            }),
                        ))
                        .child(
                            button(
                                "te-add-split",
                                "+ Add Rule",
                                ButtonVariant::Secondary,
                                ButtonSize::Sm,
                                false,
                            )
                            .on_click(cx.listener(
                                |this, _ev, _window, cx| {
                                    if let Some(editor) = this.target_editor.as_mut() {
                                        let pat = editor
                                            .split_pattern_input
                                            .read(cx)
                                            .value()
                                            .trim()
                                            .to_string();
                                        if !pat.is_empty()
                                            && !editor.split_selected_loaders.is_empty()
                                        {
                                            let loaders =
                                                std::mem::take(&mut editor.split_selected_loaders);
                                            editor.loader_assets.push(LoaderAsset {
                                                pattern: pat,
                                                loaders,
                                            });
                                            editor
                                                .split_pattern_input
                                                .update(cx, |i, cx| i.clear(cx));
                                            cx.notify();
                                        }
                                    }
                                },
                            )),
                        ),
                ),
        )
}
