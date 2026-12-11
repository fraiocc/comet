#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod animations;
mod components;
mod modals;
mod route;
mod runtime;
mod smooth_scroll;
mod state;
mod theme;
mod updater;
mod views;
mod web_auth;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use crate::state::CometApp;

fn main() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new(
                    "warn,comet_desktop=info,gpui_platform_windows=off,gpui_renderer_d3d11=warn",
                )
            }),
        )
        .try_init();

    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(960.0), px(640.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("Comet".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };

        cx.open_window(options, |_window, cx| cx.new(CometApp::new))
            .detach();
        cx.activate(true);
    });
}
