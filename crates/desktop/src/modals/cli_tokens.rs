use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgba};

use crate::components::{
    ButtonSize, ButtonVariant, ModalTone, button, button_with_icon, inset_panel, modal_overlay,
    ui_icon,
};
use crate::state::{CometApp, format_iso_date};
use crate::theme;

pub fn render_cli_tokens_modal(app: &CometApp, cx: &mut Context<CometApp>) -> AnyElement {
    let token_count = app.cli_tokens.len();

    let generate_section = div()
        .bg(rgba(0x09090c8c))
        .rounded(px(16.0))
        .p(px(18.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::muted())
                .child("Token name"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(app.cli_token_name_input.clone()),
                )
                .child(
                    button_with_icon(
                        "cli-token-create-btn",
                        "key",
                        if app.creating_cli_token {
                            "Generating..."
                        } else {
                            "Generate Token"
                        },
                        ButtonVariant::Primary,
                        ButtonSize::Md,
                        app.creating_cli_token,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.create_cli_token(cx);
                    })),
                ),
        )
        .when_some(app.newly_created_cli_token.as_ref(), |el, raw| {
            let raw_copy = raw.clone();
            el.child(
                div()
                    .mt(px(4.0))
                    .rounded(px(12.0))
                    .bg(theme::surface())
                    .border_1()
                    .border_color(rgba(0x1a6dff59))
                    .p(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::accent())
                            .child("Copy this token now — it won't be shown again."),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                inset_panel()
                                    .flex_1()
                                    .min_w_0()
                                    .py(px(8.0))
                                    .px(px(10.0))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme::heading())
                                            .truncate()
                                            .child(SharedString::from(raw.clone())),
                                    ),
                            )
                            .child(
                                button(
                                    "cli-token-copy-raw",
                                    "Copy Token",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Sm,
                                    false,
                                )
                                .on_click(cx.listener(
                                    move |this, _ev, _window, cx| {
                                        this.copy_to_clipboard(raw_copy.clone(), "CLI token", cx);
                                    },
                                )),
                            ),
                    ),
            )
        });

    let list_section = div()
        .bg(rgba(0x09090c8c))
        .rounded(px(16.0))
        .p(px(18.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::muted())
                        .child("Active tokens"),
                )
                .child(
                    div()
                        .px(px(9.0))
                        .py(px(2.0))
                        .rounded(theme::radius_full())
                        .bg(theme::surface())
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::muted())
                        .child(token_count.to_string()),
                ),
        )
        .child(if app.cli_tokens_loading && app.cli_tokens.is_empty() {
            inset_panel()
                .py(px(24.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child("Loading active tokens..."),
                )
                .into_any_element()
        } else if app.cli_tokens.is_empty() {
            inset_panel()
                .py(px(24.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child("No active CLI tokens yet."),
                )
                .into_any_element()
        } else {
            div()
                .id("cli-tokens-scroll")
                .max_h(px(250.0))
                .overflow_y_scroll()
                .track_scroll(app.cli_tokens_scroll.handle())
                .on_scroll(app.cli_tokens_scroll.wheel_handler())
                .flex()
                .flex_col()
                .gap(px(7.0))
                .children(app.cli_tokens.iter().enumerate().map(|(idx, tok)| {
                    let tok_id = tok.id.clone();
                    let is_revoking = app.revoking_cli_token_id.as_deref() == Some(tok.id.as_str());
                    let created_label = format!("Created {}", format_iso_date(&tok.created_at));
                    let used_label = match &tok.last_used_at {
                        Some(ts) => format!("Last used {}", format_iso_date(ts)),
                        None => "Never used".to_string(),
                    };

                    div()
                        .rounded(px(12.0))
                        .bg(theme::surface())
                        .border_1()
                        .border_color(rgba(0xffffff0a))
                        .px(px(13.0))
                        .py(px(10.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(11.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .w(px(32.0))
                                        .h(px(32.0))
                                        .flex_shrink_0()
                                        .rounded(px(9.0))
                                        .bg(rgba(0x09090cb3))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(ui_icon("key", 14.0, theme::accent())),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(theme::heading())
                                                .truncate()
                                                .child(SharedString::from(tok.name.clone())),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.5))
                                                .text_color(theme::subtle())
                                                .truncate()
                                                .child(SharedString::from(format!(
                                                    "{created_label} · {used_label}"
                                                ))),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("cli-tok-revoke-{idx}")))
                                .w(px(32.0))
                                .h(px(32.0))
                                .flex_shrink_0()
                                .rounded(px(8.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(theme::muted())
                                .hover(|s| s.bg(rgba(0xf43f5e26)))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _ev, _window, cx| {
                                    if !is_revoking {
                                        this.revoke_cli_token(tok_id.clone(), cx);
                                    }
                                }))
                                .child(ui_icon(
                                    "trash",
                                    15.0,
                                    if is_revoking {
                                        theme::subtle()
                                    } else {
                                        theme::danger()
                                    },
                                )),
                        )
                }))
                .into_any_element()
        });

    let body = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .when_some(app.cli_tokens_error.as_ref(), |el, err| {
            el.child(
                div()
                    .rounded(px(12.0))
                    .bg(theme::danger_bg())
                    .px(px(14.0))
                    .py(px(10.0))
                    .text_size(px(12.5))
                    .text_color(theme::danger())
                    .child(SharedString::from(err.clone())),
            )
        })
        .child(generate_section)
        .child(list_section);

    modal_overlay(
        "modal-cli-tokens",
        "CLI Tokens",
        Some("Generate or revoke personal tokens for Comet CLI and CI pipelines.".into()),
        ModalTone::Default,
        580.0,
        Some(&app.modal_scroll),
        body.into_any_element(),
        None,
        cx.listener(|this, _ev, _window, cx| {
            this.close_active_modal(cx);
        }),
    )
    .into_any_element()
}
