use gpui::{
    BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, SharedString, Window, div, hsla, point,
    prelude::*, px,
};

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

fn toast_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0.48),
        offset: point(px(0.0), px(10.0)),
        blur_radius: px(28.0),
        spread_radius: px(-4.0),
        inset: false,
    }]
}

pub fn toast_banner(
    id: impl Into<ElementId>,
    toast: &ToastMessage,
    on_dismiss: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::AnyElement {
    let (accent_col, badge_bg, border_col, icon, heading): (
        Hsla,
        Hsla,
        Hsla,
        &'static str,
        &'static str,
    ) = match toast.kind {
        ToastKind::Success => (
            theme::success(),
            theme::success_bg(),
            theme::border_card(),
            "✓",
            "Completed",
        ),
        ToastKind::Error => (
            theme::danger(),
            theme::danger_bg(),
            theme::danger_border(),
            "!",
            "Something went wrong",
        ),
        ToastKind::Info => (
            theme::accent(),
            theme::accent_soft(),
            theme::border_card(),
            "i",
            "Notice",
        ),
    };

    let progress = animations::shrink_bar(
        div().h(px(2.0)).bg(accent_col),
        SharedString::from(format!("toast-bar-{}", toast.id)),
        4000,
    );

    let banner = div()
        .min_w(px(290.0))
        .max_w(px(420.0))
        .rounded(px(14.0))
        .bg(theme::surface())
        .border_1()
        .border_color(border_col)
        .shadow(toast_shadow())
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.0))
                .py(px(12.0))
                .flex()
                .items_start()
                .gap(px(11.0))
                .child(
                    div()
                        .w(px(26.0))
                        .h(px(26.0))
                        .mt(px(1.0))
                        .flex_shrink_0()
                        .rounded(theme::radius_md())
                        .bg(badge_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(accent_col)
                        .child(icon),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child(heading),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme::muted())
                                .child(SharedString::from(toast.text.clone())),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("toast-close-{}", toast.id)))
                        .w(px(22.0))
                        .h(px(22.0))
                        .flex_shrink_0()
                        .rounded(theme::radius_sm())
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(11.5))
                        .text_color(theme::subtle())
                        .hover(|s| s.bg(theme::surface_hover()).text_color(theme::heading()))
                        .cursor_pointer()
                        .on_click(on_dismiss)
                        .child("✕"),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(2.0))
                .bg(theme::inset_panel())
                .child(progress),
        );

    animations::fade_up(banner, id, 220, 10.0).into_any_element()
}

pub fn undo_toast_banner(
    seq: u64,
    label: impl Into<SharedString>,
    remaining_secs: u8,
    on_undo: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::AnyElement {
    let bar = animations::shrink_bar(
        div().h(px(2.0)).bg(theme::danger()),
        SharedString::from(format!("undo-bar-{seq}")),
        3000,
    );

    let inner = div()
        .w(px(370.0))
        .rounded(px(14.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::danger_border())
        .shadow(toast_shadow())
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.0))
                .py(px(12.0))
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
                                .w(px(26.0))
                                .h(px(26.0))
                                .flex_shrink_0()
                                .rounded(theme::radius_md())
                                .bg(theme::danger_bg())
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::danger())
                                .child("!"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::heading())
                                        .truncate()
                                        .child(label.into()),
                                )
                                .child(div().text_size(px(11.5)).text_color(theme::muted()).child(
                                    SharedString::from(format!("Deleting in {remaining_secs}s...")),
                                )),
                        ),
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
                .h(px(2.0))
                .bg(theme::inset_panel())
                .child(bar),
        );

    animations::fade_up(
        inner,
        SharedString::from(format!("undo-toast-{seq}")),
        220,
        10.0,
    )
    .into_any_element()
}
