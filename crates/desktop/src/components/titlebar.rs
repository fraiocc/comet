use gpui::{
    Context, FontWeight, SharedString, Window, WindowControlArea, div, prelude::*, px, rgba, svg,
};

use crate::components::comet_logo;
use crate::route::{Route, ToolTab};
use crate::state::CometApp;
use crate::theme;

pub const TITLEBAR_HEIGHT: f32 = 36.0;

pub fn render_titlebar(
    app: &CometApp,
    window: &Window,
    cx: &mut Context<CometApp>,
) -> impl IntoElement + use<> {
    let route_label: Option<String> = match &app.route {
        Route::Splash => None,
        Route::Auth => Some("Sign in".to_string()),
        Route::Overview => Some("Overview".to_string()),
        Route::Publish => Some("Publish".to_string()),
        Route::Project(repo) => Some(repo.clone()),
        Route::Tools(tab) => Some(match tab {
            ToolTab::Inspect => "CLI Tools · Inspector".to_string(),
            ToolTab::Changelog => "CLI Tools · Changelog".to_string(),
            ToolTab::Validate => "CLI Tools · Doctor".to_string(),
            ToolTab::History => "CLI Tools · History".to_string(),
        }),
    };

    let is_maximized = window.is_maximized();

    div()
        .h(px(TITLEBAR_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .bg(theme::sidebar_bg())
        .border_b_1()
        .border_color(theme::border_subtle())
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex_1()
                .h_full()
                .px(px(14.0))
                .flex()
                .items_center()
                .gap(px(9.0))
                .window_control_area(WindowControlArea::Drag)
                .child(comet_logo(18.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child("Comet"),
                )
                .when_some(route_label, |el, label| {
                    el.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::subtle())
                            .child("/"),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::muted())
                            .child(SharedString::from(label)),
                    )
                }),
        )
        .child(
            div()
                .h_full()
                .flex()
                .items_center()
                .child(
                    div()
                        .id("titlebar-version-pill")
                        .mr(px(8.0))
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(theme::radius_full())
                        .bg(theme::surface_2())
                        .hover(|s| s.bg(theme::surface_hover()))
                        .cursor_pointer()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::muted())
                        .on_click(cx.listener(|this, _ev, _window, cx| {
                            this.check_for_updates(true, cx);
                        }))
                        .child(if app.checking_updates {
                            SharedString::from("Checking...")
                        } else {
                            SharedString::from(theme::APP_VERSION)
                        }),
                )
                .child(
                    div()
                        .id("win-btn-min")
                        .w(px(46.0))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(theme::muted())
                        .hover(|s| s.bg(theme::surface_hover()).text_color(theme::heading()))
                        .cursor_pointer()
                        .on_click(|_ev, window, _cx| {
                            window.minimize_window();
                        })
                        .child(
                            svg()
                                .path("icons/win-minimize.svg")
                                .size(px(14.0))
                                .text_color(theme::text()),
                        ),
                )
                .child(
                    div()
                        .id("win-btn-max")
                        .w(px(46.0))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(theme::muted())
                        .hover(|s| s.bg(theme::surface_hover()).text_color(theme::heading()))
                        .cursor_pointer()
                        .on_click(|_ev, window, _cx| {
                            window.zoom_window();
                        })
                        .child(
                            svg()
                                .path(if is_maximized {
                                    "icons/win-restore.svg"
                                } else {
                                    "icons/win-maximize.svg"
                                })
                                .size(px(14.0))
                                .text_color(theme::text()),
                        ),
                )
                .child(
                    div()
                        .id("win-btn-close")
                        .w(px(46.0))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(theme::muted())
                        .hover(|s| s.bg(rgba(0xe81123cc)).text_color(theme::heading()))
                        .cursor_pointer()
                        .on_click(|_ev, window, _cx| {
                            window.remove_window();
                        })
                        .child(
                            svg()
                                .path("icons/win-close.svg")
                                .size(px(14.0))
                                .text_color(theme::text()),
                        ),
                ),
        )
}
