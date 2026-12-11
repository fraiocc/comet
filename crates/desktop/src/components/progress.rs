use gpui::{Div, ElementId, Hsla, div, prelude::*, px, relative};

use crate::animations;
use crate::theme;

pub fn progress_bar(progress: f32, color: Hsla) -> Div {
    let clamped = progress.clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(6.0))
        .rounded(theme::radius_full())
        .bg(theme::surface_2())
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(clamped))
                .rounded(theme::radius_full())
                .bg(color),
        )
}

pub fn status_dot(id: impl Into<ElementId>, color: Hsla, animated: bool) -> gpui::AnyElement {
    let dot = div()
        .w(px(8.0))
        .h(px(8.0))
        .rounded(theme::radius_full())
        .bg(color);

    if animated {
        animations::pulse_dot(dot, id).into_any_element()
    } else {
        dot.into_any_element()
    }
}
