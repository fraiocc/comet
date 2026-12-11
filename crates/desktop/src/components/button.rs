use gpui::{ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px};

use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    Md,
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
) -> Stateful<gpui::Div> {
    let (bg, hover_bg, text_color, border_color) = match variant {
        ButtonVariant::Primary => (
            theme::primary_blue(),
            theme::primary_blue_hover(),
            theme::heading(),
            theme::primary_blue(),
        ),
        ButtonVariant::Secondary => (
            theme::secondary_btn(),
            theme::secondary_btn_hover(),
            theme::secondary_btn_text(),
            theme::border_subtle(),
        ),
        ButtonVariant::Ghost => (
            gpui::transparent_black(),
            theme::surface_2(),
            theme::muted(),
            gpui::transparent_black(),
        ),
        ButtonVariant::Danger => (
            theme::danger_solid(),
            theme::danger_solid_hover(),
            theme::heading(),
            theme::danger_solid(),
        ),
    };

    let (px_val, py_val, text_px) = match size {
        ButtonSize::Sm => (px(14.0), px(6.0), px(12.5)),
        ButtonSize::Md => (px(18.0), px(9.0), px(13.5)),
    };

    let base = div()
        .id(id)
        .px(px_val)
        .py(py_val)
        .rounded(theme::radius_full())
        .bg(bg)
        .border_1()
        .border_color(border_color)
        .text_color(text_color)
        .text_size(text_px)
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .child(label.into());

    if disabled {
        base.opacity(0.45)
    } else {
        base.cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .active(|s| s.opacity(0.88))
    }
}
