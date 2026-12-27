mod changelog;
mod diagnostics;
mod history;
mod inspector;

use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::section_header;
use crate::route::{Route, ToolTab};
use crate::state::CometApp;
use crate::theme;

pub fn render_tools(
    app: &CometApp,
    active_tab: ToolTab,
    cx: &mut Context<CometApp>,
) -> impl IntoElement {
    let header = section_header(
        "CLI Power Tools",
        Some(SharedString::from(
            "Inspect JAR metadata, generate Conventional Commits changelogs, validate targets, and review local history.",
        )),
    );

    let tabs = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .border_b_1()
        .border_color(theme::border_subtle())
        .pb(px(10.0))
        .child(tool_tab_btn(
            "tool-inspect",
            "JAR Inspector",
            active_tab == ToolTab::Inspect,
            cx.listener(|this, _ev, _window, cx| {
                this.navigate(Route::Tools(ToolTab::Inspect), cx);
            }),
        ))
        .child(tool_tab_btn(
            "tool-changelog",
            "Changelog Generator",
            active_tab == ToolTab::Changelog,
            cx.listener(|this, _ev, _window, cx| {
                this.navigate(Route::Tools(ToolTab::Changelog), cx);
            }),
        ))
        .child(tool_tab_btn(
            "tool-validate",
            "Validate & Doctor",
            active_tab == ToolTab::Validate,
            cx.listener(|this, _ev, _window, cx| {
                this.navigate(Route::Tools(ToolTab::Validate), cx);
            }),
        ))
        .child(tool_tab_btn(
            "tool-history",
            "Local History",
            active_tab == ToolTab::History,
            cx.listener(|this, _ev, _window, cx| {
                this.navigate(Route::Tools(ToolTab::History), cx);
            }),
        ));

    let body = match active_tab {
        ToolTab::Inspect => inspector::render_inspect_tab(app, cx).into_any_element(),
        ToolTab::Changelog => changelog::render_changelog_tab(app, cx).into_any_element(),
        ToolTab::Validate => diagnostics::render_validate_tab(app, cx).into_any_element(),
        ToolTab::History => history::render_history_tab(app, cx).into_any_element(),
    };

    let animated_body = animations::fade_up(
        div().child(body),
        SharedString::from(format!("tools-tab-body-{active_tab:?}")),
        240,
        8.0,
    );

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(header)
        .child(tabs)
        .child(animated_body)
}

pub(super) fn kv(label: &'static str, value: &str) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme::subtle())
                .child(label),
        )
        .child(
            div()
                .text_size(px(13.0))
                .text_color(theme::text())
                .child(SharedString::from(value.to_string())),
        )
}

fn tool_tab_btn(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(14.0))
        .py(px(7.0))
        .rounded(theme::radius_full())
        .bg(if active {
            theme::surface_2()
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(theme::surface_hover()))
        .cursor_pointer()
        .text_size(px(13.0))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(if active {
            theme::heading()
        } else {
            theme::muted()
        })
        .on_click(on_click)
        .child(label)
}
