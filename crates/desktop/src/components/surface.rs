use gpui::{Div, FontWeight, SharedString, div, prelude::*, px};

use crate::theme;

pub fn card() -> Div {
    div()
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border_card())
        .rounded(theme::radius_xl())
        .p(px(20.0))
}

pub fn inset_panel() -> Div {
    div()
        .bg(theme::inset_panel())
        .border_1()
        .border_color(theme::border_subtle())
        .rounded(theme::radius_lg())
        .p(px(14.0))
}

pub fn section_header(title: impl Into<SharedString>, subtitle: Option<SharedString>) -> Div {
    let mut header = div().flex().flex_col().gap(px(4.0)).child(
        div()
            .text_size(px(22.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::heading())
            .child(title.into()),
    );

    if let Some(sub) = subtitle {
        header = header.child(
            div()
                .text_size(px(13.5))
                .text_color(theme::muted())
                .child(sub),
        );
    }

    header
}
