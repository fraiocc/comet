use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button, card, comet_logo, inset_panel};
use crate::route::{Route, ToolTab};
use crate::state::CometApp;
use crate::theme;

pub fn render_auth(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    let loading = app.auth_loading;
    let error = app.auth_error.clone();

    let auth_card = card()
        .w(px(460.0))
        .p(px(28.0))
        .rounded(theme::radius_2xl())
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.0))
                .child(comet_logo(48.0))
                .child(
                    div()
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::heading())
                        .child("Connect to Comet"),
                )
                .child(
                    div()
                        .text_size(px(13.5))
                        .text_color(theme::muted())
                        .text_center()
                        .child("Sign in with your Comet CLI token to sync projects, targets, and one-click publishing."),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text())
                        .child("CLI Token"),
                )
                .child(app.auth_token_input.clone())
                .when_some(error, |el, msg| {
                    el.child(
                        div()
                            .px(px(12.0))
                            .py(px(8.0))
                            .rounded(theme::radius_md())
                            .bg(theme::danger_bg())
                            .text_size(px(12.5))
                            .text_color(theme::danger())
                            .child(SharedString::from(msg)),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    button(
                        "auth-connect-btn",
                        if loading { "Connecting..." } else { "Connect Workspace" },
                        ButtonVariant::Primary,
                        ButtonSize::Md,
                        loading,
                    )
                    .flex_1()
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.submit_auth_token(cx);
                    })),
                )
                .child(
                    button(
                        "auth-local-tools-btn",
                        "Local Tools",
                        ButtonVariant::Secondary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Tools(ToolTab::Inspect), cx);
                    })),
                ),
        )
        .child(
            inset_panel()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::accent())
                        .child("Where do I get a token?"),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme::muted())
                        .child("Generate a personal CLI token at comet.fraio.cc/dashboard/settings. It is stored locally in ~/.comet/config.toml."),
                ),
        );

    div()
        .size_full()
        .bg(theme::bg())
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .child(animations::fade_up(auth_card, "auth-card-enter", 420, 14.0))
}
