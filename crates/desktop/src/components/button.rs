use gpui::{ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px, rgba};

use crate::components::ui_icon;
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
    build_button(id, None, label, variant, size, disabled)
}

pub fn button_with_icon(
    id: impl Into<ElementId>,
    icon_name: &'static str,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
) -> Stateful<gpui::Div> {
    build_button(id, Some(icon_name), label, variant, size, disabled)
}

fn build_button(
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
) -> Stateful<gpui::Div> {
    let (bg, hover_bg, text_color) = match variant {
        ButtonVariant::Primary => (
            theme::primary_blue(),
            theme::primary_blue_hover(),
            theme::heading(),
        ),
        ButtonVariant::Secondary => (
            theme::secondary_btn(),
            theme::secondary_btn_hover(),
            theme::secondary_btn_text(),
        ),
        ButtonVariant::Ghost => (
            gpui::transparent_black(),
            rgba(0xffffff0f).into(),
            theme::muted(),
        ),
        ButtonVariant::Danger => (
            theme::danger_solid(),
            theme::danger_solid_hover(),
            theme::heading(),
        ),
    };

    let (px_val, py_val, text_px, icon_px) = match size {
        ButtonSize::Sm => (px(14.0), px(7.0), px(12.5), 13.5),
        ButtonSize::Md => (px(18.0), px(9.5), px(13.5), 15.0),
    };

    let base = div()
        .id(id)
        .px(px_val)
        .py(py_val)
        .rounded(theme::radius_full())
        .bg(bg)
        .text_color(text_color)
        .text_size(text_px)
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .when_some(icon_name, |el, name| {
            el.child(ui_icon(name, icon_px, text_color))
        })
        .child(label.into());

    if disabled {
        base.opacity(0.45)
    } else {
        base.cursor_pointer()
            .hover(move |s| s.bg(hover_bg).text_color(theme::heading()))
            .active(|s| s.opacity(0.88))
    }
}
