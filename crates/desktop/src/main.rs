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

use std::borrow::Cow;

use gpui::{
    App, AppContext, AssetSource, Bounds, Result, SharedString, TitlebarOptions, WindowBounds,
    WindowOptions, px, size,
};

use crate::state::CometApp;

struct EmbeddedAssets;

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "icons/win-minimize.svg" => Some(include_bytes!("../assets/icons/win-minimize.svg")),
            "icons/win-maximize.svg" => Some(include_bytes!("../assets/icons/win-maximize.svg")),
            "icons/win-restore.svg" => Some(include_bytes!("../assets/icons/win-restore.svg")),
            "icons/win-close.svg" => Some(include_bytes!("../assets/icons/win-close.svg")),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec![
            "icons/win-minimize.svg".into(),
            "icons/win-maximize.svg".into(),
            "icons/win-restore.svg".into(),
            "icons/win-close.svg".into(),
        ])
    }
}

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

    gpui_platform::application()
        .with_assets(EmbeddedAssets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(960.0), px(640.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Comet".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..Default::default()
            };

            cx.open_window(options, |_window, cx| cx.new(CometApp::new))
                .detach();
            cx.activate(true);
        });
}
