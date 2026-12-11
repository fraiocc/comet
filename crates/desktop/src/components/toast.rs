use gpui::{ClickEvent, ElementId, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button};
use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub id: u64,
    pub kind: ToastKind,
    pub text: String,
}

pub fn toast_banner(id: impl Into<ElementId>, toast: &ToastMessage) -> gpui::AnyElement {
    let (accent_col, bg_col, label) = match toast.kind {
        ToastKind::Success => (theme::success(), theme::surface_2(), "OK"),
        ToastKind::Error => (theme::danger(), theme::surface_2(), "ERR"),
        ToastKind::Info => (theme::accent(), theme::surface_2(), "INFO"),
    };

    let banner = div()
        .px(px(14.0))
        .py(px(10.0))
        .rounded(theme::radius_lg())
        .bg(bg_col)
        .border_1()
        .border_color(accent_col)
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(accent_col)
                .child(label),
        )
        .child(
            div()
                .text_size(px(13.0))
                .text_color(theme::text())
                .child(SharedString::from(toast.text.clone())),
        );

    animations::fade_up(banner, id, 220, 8.0).into_any_element()
}

pub fn undo_toast_banner(
    seq: u64,
    label: impl Into<SharedString>,
    remaining_secs: u8,
    on_undo: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::AnyElement {
    let bar = animations::shrink_bar(
        div()
            .h(px(3.0))
            .rounded(theme::radius_full())
            .bg(theme::danger()),
        SharedString::from(format!("undo-bar-{seq}")),
        3000,
    );

    let inner = div()
        .w(px(360.0))
        .rounded(theme::radius_lg())
        .bg(theme::surface_2())
        .border_1()
        .border_color(theme::danger_border())
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.0))
                .py(px(10.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::heading())
                                .truncate()
                                .child(label.into()),
                        )
                        .child(div().text_size(px(11.5)).text_color(theme::muted()).child(
                            SharedString::from(format!("Deleting in {remaining_secs}s...")),
                        )),
                )
                .child(
                    button(
                        SharedString::from(format!("undo-btn-{seq}")),
                        "Undo",
                        ButtonVariant::Primary,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(on_undo),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(3.0))
                .bg(theme::inset_panel())
                .child(bar),
        );

    animations::fade_up(
        inner,
        SharedString::from(format!("undo-toast-{seq}")),
        200,
        10.0,
    )
    .into_any_element()
}
