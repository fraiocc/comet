use gpui::{Hsla, Svg, prelude::*, px, svg};

pub fn ui_icon(name: &'static str, size_px: f32, color: Hsla) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
}
