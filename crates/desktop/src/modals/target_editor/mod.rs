mod left;
mod right;

use std::collections::HashMap;

use comet_core::models::TargetDependency;
use comet_core::{LoaderAsset, ProviderProjectOption, TargetConfig, TargetKind};
use gpui::{AnyElement, Context, Entity, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{ButtonSize, ButtonVariant, ModalTone, TextInput, button, modal_overlay};
use crate::smooth_scroll::SmoothScroll;
use crate::state::CometApp;
use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaderCategory {
    Plugins,
    Mods,
}

pub const HANGAR_PLATFORMS: &[&str] = &["paper", "velocity", "waterfall"];
pub const HANGAR_CHANNELS: &[&str] = &["Release", "Beta", "Alpha"];
pub const DEP_TYPES: &[&str] = &["required", "optional", "incompatible", "embedded"];

pub struct TargetEditorState {
    pub project_id: String,
    pub editing_target_id: Option<String>,
    pub kind: TargetKind,
    pub enabled: bool,

    pub token_input: Entity<TextInput>,
    pub external_project_id_input: Entity<TextInput>,
    pub manual_id_mode: bool,

    pub loading_provider_projects: bool,
    pub provider_projects_error: Option<String>,
    pub provider_username: Option<String>,
    pub provider_projects: Vec<ProviderProjectOption>,
    pub provider_search_input: Entity<TextInput>,

    pub loader_category: LoaderCategory,
    pub selected_loaders: Vec<String>,

    pub loader_assets: Vec<LoaderAsset>,
    pub split_pattern_input: Entity<TextInput>,
    pub split_selected_loaders: Vec<String>,

    pub selected_game_versions: Vec<String>,
    pub game_version_search_input: Entity<TextInput>,
    pub selected_velocity_versions: Vec<String>,
    pub selected_waterfall_versions: Vec<String>,

    pub channel: String,

    pub dependencies: Vec<TargetDependency>,
    pub loading_latest_deps: bool,
    pub dep_project_id_input: Entity<TextInput>,
    pub dep_name_input: Entity<TextInput>,
    pub dep_type: String,
    pub dep_external_url_input: Entity<TextInput>,

    pub description_override_input: Entity<TextInput>,
    pub saving: bool,

    pub scroll_handle: SmoothScroll,
    pub provider_list_scroll: SmoothScroll,
    pub game_versions_scroll: SmoothScroll,
    pub velocity_versions_scroll: SmoothScroll,
    pub waterfall_versions_scroll: SmoothScroll,
}

impl TargetEditorState {
    pub fn new_create(project_id: String, cx: &mut Context<CometApp>) -> Self {
        let token_input = cx.new(|cx| TextInput::new(cx, "Paste platform API token...", true));
        let external_project_id_input =
            cx.new(|cx| TextInput::new(cx, "Project ID or slug (e.g. AANobbMI)", false));
        let provider_search_input =
            cx.new(|cx| TextInput::new(cx, "Filter discovered projects...", false));
        let split_pattern_input =
            cx.new(|cx| TextInput::new(cx, "Glob pattern (e.g. *-velocity*.jar)", false));
        let game_version_search_input =
            cx.new(|cx| TextInput::new(cx, "Filter game versions (e.g. 1.21)...", false));
        let dep_project_id_input =
            cx.new(|cx| TextInput::new(cx, "Project ID / Slug (e.g. vault)", false));
        let dep_name_input = cx.new(|cx| TextInput::new(cx, "Display name (optional)", false));
        let dep_external_url_input = cx.new(|cx| {
            TextInput::new(
                cx,
                "External URL (optional, Hangar external dependencies)",
                false,
            )
        });
        let description_override_input = cx
            .new(|cx| TextInput::new(cx, "Optional changelog override for this target...", false));

        Self {
            project_id,
            editing_target_id: None,
            kind: TargetKind::Modrinth,
            enabled: true,
            token_input,
            external_project_id_input,
            manual_id_mode: true,
            loading_provider_projects: false,
            provider_projects_error: None,
            provider_username: None,
            provider_projects: Vec::new(),
            provider_search_input,
            loader_category: LoaderCategory::Plugins,
            selected_loaders: vec!["paper".to_string()],
            loader_assets: Vec::new(),
            split_pattern_input,
            split_selected_loaders: Vec::new(),
            selected_game_versions: vec!["1.21.4".to_string()],
            game_version_search_input,
            selected_velocity_versions: Vec::new(),
            selected_waterfall_versions: Vec::new(),
            channel: "Release".to_string(),
            dependencies: Vec::new(),
            loading_latest_deps: false,
            dep_project_id_input,
            dep_name_input,
            dep_type: "required".to_string(),
            dep_external_url_input,
            description_override_input,
            saving: false,
            scroll_handle: SmoothScroll::new(),
            provider_list_scroll: SmoothScroll::new(),
            game_versions_scroll: SmoothScroll::new(),
            velocity_versions_scroll: SmoothScroll::new(),
            waterfall_versions_scroll: SmoothScroll::new(),
        }
    }

    pub fn from_existing(
        project_id: String,
        target: &TargetConfig,
        cx: &mut Context<CometApp>,
    ) -> Self {
        let mut state = Self::new_create(project_id, cx);
        state.editing_target_id = Some(target.id.clone());
        state.kind = target.kind;
        state.enabled = target.enabled;
        state.external_project_id_input.update(cx, |i, cx| {
            i.set_value(target.external_project_id.clone(), cx)
        });
        if !target.token.is_empty() {
            state
                .token_input
                .update(cx, |i, cx| i.set_value(target.token.clone(), cx));
        }
        state.selected_loaders = target.loaders.clone();
        if target
            .loaders
            .iter()
            .any(|l| matches!(l.as_str(), "fabric" | "neoforge" | "forge" | "quilt"))
        {
            state.loader_category = LoaderCategory::Mods;
        }
        state.loader_assets = target.loader_assets.clone();
        state.selected_game_versions = target.game_versions.clone();
        state.selected_velocity_versions = target
            .platform_versions
            .get("velocity")
            .cloned()
            .unwrap_or_default();
        state.selected_waterfall_versions = target
            .platform_versions
            .get("waterfall")
            .or_else(|| target.platform_versions.get("bungeecord"))
            .cloned()
            .unwrap_or_default();
        if let Some(ch) = &target.channel {
            state.channel = ch.clone();
        }
        state.dependencies = target.dependencies.clone();
        if let Some(desc) = &target.description_override {
            state
                .description_override_input
                .update(cx, |i, cx| i.set_value(desc.clone(), cx));
        }
        state
    }

    pub fn has_velocity_loader(&self) -> bool {
        self.selected_loaders
            .iter()
            .any(|l| l.eq_ignore_ascii_case("velocity"))
    }

    pub fn has_waterfall_loader(&self) -> bool {
        self.selected_loaders
            .iter()
            .any(|l| l.eq_ignore_ascii_case("waterfall") || l.eq_ignore_ascii_case("bungeecord"))
    }

    pub fn build_platform_versions(&self) -> HashMap<String, Vec<String>> {
        let mut map = HashMap::new();
        if self.has_velocity_loader() && !self.selected_velocity_versions.is_empty() {
            map.insert(
                "velocity".to_string(),
                self.selected_velocity_versions.clone(),
            );
        }
        if self.has_waterfall_loader() && !self.selected_waterfall_versions.is_empty() {
            let key = if self
                .selected_loaders
                .iter()
                .any(|l| l.eq_ignore_ascii_case("waterfall"))
            {
                "waterfall"
            } else {
                "bungeecord"
            };
            map.insert(key.to_string(), self.selected_waterfall_versions.clone());
        }
        map
    }
}

pub fn render_target_editor_modal(app: &CometApp, cx: &mut Context<CometApp>) -> AnyElement {
    let Some(ed) = app.target_editor.as_ref() else {
        return div().into_any_element();
    };

    let is_edit = ed.editing_target_id.is_some();
    let kind = ed.kind;
    let enabled = ed.enabled;
    let manual_id_mode = ed.manual_id_mode;
    let loading_projects = ed.loading_provider_projects;
    let provider_error = ed.provider_projects_error.clone();
    let provider_username = ed.provider_username.clone();
    let provider_search = ed
        .provider_search_input
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();
    let current_ext_id = ed
        .external_project_id_input
        .read(cx)
        .value()
        .trim()
        .to_string();

    let filtered_provider_projects: Vec<_> = ed
        .provider_projects
        .iter()
        .filter(|p| {
            provider_search.is_empty()
                || p.title.to_ascii_lowercase().contains(&provider_search)
                || p.slug.to_ascii_lowercase().contains(&provider_search)
                || p.id.to_ascii_lowercase().contains(&provider_search)
        })
        .cloned()
        .collect();

    let loader_options: Vec<String> = match kind {
        TargetKind::Hangar => HANGAR_PLATFORMS.iter().map(|s| (*s).to_string()).collect(),
        TargetKind::Modrinth | TargetKind::CurseForge => match ed.loader_category {
            LoaderCategory::Plugins => app.minecraft_meta.loaders.plugins.clone(),
            LoaderCategory::Mods => app.minecraft_meta.loaders.mods.clone(),
        },
    };

    let gv_search = ed
        .game_version_search_input
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();
    let filtered_game_versions: Vec<String> = app
        .minecraft_meta
        .game_versions
        .iter()
        .filter(|v| gv_search.is_empty() || v.to_ascii_lowercase().contains(&gv_search))
        .cloned()
        .collect();

    let show_velocity = ed.has_velocity_loader();
    let show_waterfall = ed.has_waterfall_loader();

    let left_col = left::render_left_column(
        app,
        ed,
        is_edit,
        kind,
        manual_id_mode,
        loading_projects,
        provider_error,
        provider_username,
        current_ext_id,
        filtered_provider_projects,
        loader_options,
        cx,
    );
    let right_col = right::render_right_column(
        app,
        ed,
        kind,
        enabled,
        filtered_game_versions,
        show_velocity,
        show_waterfall,
        cx,
    );

    let body = div()
        .flex()
        .gap(px(20.0))
        .items_start()
        .child(left_col)
        .child(right_col)
        .into_any_element();

    let saving = ed.saving;
    let footer = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            button(
                "te-cancel",
                "Cancel",
                ButtonVariant::Secondary,
                ButtonSize::Sm,
                saving,
            )
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.close_active_modal(cx);
            })),
        )
        .child(
            button(
                "te-save",
                if saving {
                    "Saving..."
                } else if is_edit {
                    "Save Target"
                } else {
                    "Create Target"
                },
                ButtonVariant::Primary,
                ButtonSize::Sm,
                saving,
            )
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.save_target_editor(cx);
            })),
        )
        .into_any_element();

    modal_overlay(
        "target-editor-modal",
        if is_edit {
            "Edit Publishing Target"
        } else {
            "Add Publishing Target"
        },
        Some(SharedString::from(
            "Configure platform credentials, loaders, versions, split-JAR rules, and dependencies.",
        )),
        ModalTone::Default,
        940.0,
        Some(&ed.scroll_handle),
        body,
        Some(footer),
        cx.listener(|this, _ev, _window, cx| {
            if !this.target_editor.as_ref().is_some_and(|e| e.saving) {
                this.close_active_modal(cx);
            }
        }),
    )
}

pub(super) fn section_box(title: &'static str) -> gpui::Div {
    div().flex().flex_col().gap(px(8.0)).child(
        div()
            .text_size(px(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::heading())
            .child(title),
    )
}

pub(super) fn pill_btn(
    id: impl Into<gpui::ElementId>,
    label: SharedString,
    active: bool,
    disabled: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let base = div()
        .id(id)
        .px(px(10.0))
        .py(px(5.0))
        .rounded(theme::radius_full())
        .bg(if active {
            theme::accent_soft()
        } else {
            theme::surface_2()
        })
        .border_1()
        .border_color(if active {
            theme::accent()
        } else {
            theme::border_subtle()
        })
        .text_size(px(12.0))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(if active {
            theme::accent_bright()
        } else {
            theme::muted()
        })
        .child(label);

    if disabled {
        base.opacity(0.45)
    } else {
        base.cursor_pointer()
            .hover(|s| s.bg(theme::surface_hover()))
            .on_click(on_click)
    }
}
