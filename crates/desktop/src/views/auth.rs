use gpui::{BoxShadow, Context, FontWeight, SharedString, div, hsla, point, prelude::*, px, rgba};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button, card, comet_logo, inset_panel};
use crate::route::{Route, ToolTab};
use crate::state::CometApp;
use crate::theme;

pub fn render_auth(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    let loading = app.auth_loading;
    let waiting_browser = app.web_auth_waiting;
    let error = app.auth_error.clone();

    let auth_card = card()
        .w(px(460.0))
        .p(px(28.0))
        .rounded(theme::radius_2xl())
        .bg(rgba(0x111017e0))
        .border_color(rgba(0xffffff1c))
        .shadow(vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.55),
            offset: point(px(0.0), px(18.0)),
            blur_radius: px(42.0),
            spread_radius: px(-8.0),
            inset: false,
        }])
        .flex()
        .flex_col()
        .gap(px(18.0))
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
                        .child(
                            "Sign in through your browser or paste a personal CLI token to sync your workspace.",
                        ),
                ),
        )
        .child(if waiting_browser {
            inset_panel()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("Waiting for browser sign-in..."),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme::muted())
                                .child("Click \"Open with Comet\" in your browser to finish."),
                        ),
                )
                .child(
                    button(
                        "auth-cancel-browser",
                        "Cancel",
                        ButtonVariant::Secondary,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.cancel_browser_auth(cx);
                    })),
                )
                .into_any_element()
        } else {
            button(
                "auth-browser-btn",
                if loading {
                    "Connecting..."
                } else {
                    "Continue in Browser"
                },
                ButtonVariant::Primary,
                ButtonSize::Md,
                loading,
            )
            .w_full()
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.start_browser_auth(cx);
            }))
            .into_any_element()
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(div().flex_1().h(px(1.0)).bg(theme::border_subtle()))
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::subtle())
                        .child("or paste a CLI token"),
                )
                .child(div().flex_1().h(px(1.0)).bg(theme::border_subtle())),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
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
                        if loading {
                            "Connecting..."
                        } else {
                            "Connect with Token"
                        },
                        ButtonVariant::Secondary,
                        ButtonSize::Md,
                        loading || waiting_browser,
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
                        ButtonVariant::Ghost,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Tools(ToolTab::Inspect), cx);
                    })),
                ),
        );

    div()
        .size_full()
        .bg(theme::bg())
        .relative()
        .overflow_hidden()
        .child(div().absolute().inset_0().child(app.auth_shader.clone()))
        .child(
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p(px(24.0))
                .child(animations::fade_up(auth_card, "auth-card-enter", 420, 14.0)),
        )
}
