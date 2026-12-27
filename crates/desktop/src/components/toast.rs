use gpui::{
    BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, SharedString, Window, div, hsla, point,
    prelude::*, px, rgba,
};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button, ui_icon};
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
        color: hsla(0.0, 0.0, 0.0, 0.62),
        offset: point(px(0.0), px(14.0)),
        blur_radius: px(36.0),
        spread_radius: px(-6.0),
        inset: false,
    }]
}

pub fn toast_banner(
    id: impl Into<ElementId>,
    toast: &ToastMessage,
    on_dismiss: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::AnyElement {
    let (accent_col, badge_bg, border_col): (Hsla, Hsla, Hsla) = match toast.kind {
        ToastKind::Success => (
            theme::success(),
            theme::success_bg(),
            rgba(0xffffff14).into(),
        ),
        ToastKind::Error => (theme::danger(), theme::danger_bg(), theme::danger_border()),
        ToastKind::Info => (
            theme::accent(),
            theme::accent_soft(),
            rgba(0xffffff14).into(),
        ),
    };

    let icon_el = match toast.kind {
        ToastKind::Success => ui_icon("check", 13.0, accent_col).into_any_element(),
        ToastKind::Error => div()
            .text_size(px(12.5))
            .font_weight(FontWeight::BOLD)
            .text_color(accent_col)
            .child("!")
            .into_any_element(),
        ToastKind::Info => ui_icon("rocket", 12.5, accent_col).into_any_element(),
    };

    let progress = animations::shrink_bar(
        div().h(px(2.0)).bg(accent_col),
        SharedString::from(format!("toast-bar-{}", toast.id)),
        4000,
    );

    let banner = div()
        .min_w(px(280.0))
        .max_w(px(400.0))
        .rounded(px(16.0))
        .bg(theme::surface_2())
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
                .items_center()
                .gap(px(11.0))
                .child(
                    div()
                        .w(px(28.0))
                        .h(px(28.0))
                        .flex_shrink_0()
                        .rounded(theme::radius_full())
                        .bg(badge_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_el),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::heading())
                        .child(SharedString::from(toast.text.clone())),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("toast-close-{}", toast.id)))
                        .w(px(24.0))
                        .h(px(24.0))
                        .flex_shrink_0()
                        .rounded(theme::radius_full())
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(rgba(0xffffff10)))
                        .cursor_pointer()
                        .on_click(on_dismiss)
                        .child(ui_icon("win-close", 11.0, theme::muted())),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(2.0))
                .bg(rgba(0xffffff08))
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
        .w(px(376.0))
        .rounded(px(16.0))
        .bg(theme::surface_2())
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
                                .w(px(28.0))
                                .h(px(28.0))
                                .flex_shrink_0()
                                .rounded(theme::radius_full())
                                .bg(theme::danger_bg())
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(ui_icon("trash", 13.0, theme::danger())),
                        )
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
                                    SharedString::from(format!("Deleting in {remaining_secs}s")),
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
        .child(div().w_full().h(px(2.0)).bg(rgba(0xffffff08)).child(bar));

    animations::fade_up(
        inner,
        SharedString::from(format!("undo-toast-{seq}")),
        220,
        10.0,
    )
    .into_any_element()
}
