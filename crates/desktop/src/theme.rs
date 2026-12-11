use gpui::{Hsla, Pixels, px, rgb, rgba};

pub const SIDEBAR_WIDTH: f32 = 252.0;
pub const HEADER_HEIGHT: f32 = 64.0;
pub const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

pub fn bg() -> Hsla {
    rgb(0x09090c).into()
}

pub fn sidebar_bg() -> Hsla {
    rgb(0x0c0b10).into()
}

pub fn surface() -> Hsla {
    rgb(0x121116).into()
}

pub fn surface_hover_card() -> Hsla {
    rgb(0x17161e).into()
}

pub fn surface_2() -> Hsla {
    rgb(0x1a1921).into()
}

pub fn surface_hover() -> Hsla {
    rgb(0x201f29).into()
}

pub fn inset_panel() -> Hsla {
    rgba(0x09090c99).into()
}

pub fn text() -> Hsla {
    rgb(0xf3f6fc).into()
}

pub fn heading() -> Hsla {
    rgb(0xffffff).into()
}

pub fn muted() -> Hsla {
    rgb(0x9897ad).into()
}

pub fn subtle() -> Hsla {
    rgb(0x66657a).into()
}

pub fn primary_blue() -> Hsla {
    rgb(0x1a6dff).into()
}

pub fn primary_blue_hover() -> Hsla {
    rgb(0x145ee6).into()
}

pub fn secondary_btn() -> Hsla {
    rgb(0x1a1922).into()
}

pub fn secondary_btn_hover() -> Hsla {
    rgb(0x23222e).into()
}

pub fn secondary_btn_text() -> Hsla {
    rgb(0xe4e4ef).into()
}

pub fn accent() -> Hsla {
    rgb(0x9cc4ff).into()
}

pub fn accent_bright() -> Hsla {
    rgb(0xcdeaff).into()
}

pub fn accent_indigo() -> Hsla {
    rgb(0x8296ff).into()
}

pub fn accent_soft() -> Hsla {
    rgba(0x8296ff1f).into()
}

pub fn success() -> Hsla {
    rgb(0x6ee7b7).into()
}

pub fn success_bg() -> Hsla {
    rgba(0x6ee7b71a).into()
}

pub fn danger() -> Hsla {
    rgb(0xfda4af).into()
}

pub fn danger_solid() -> Hsla {
    rgb(0xe13b56).into()
}

pub fn danger_solid_hover() -> Hsla {
    rgb(0xcc314a).into()
}

pub fn danger_bg() -> Hsla {
    rgba(0xfb71851a).into()
}

pub fn warning() -> Hsla {
    rgb(0xfcd34d).into()
}

pub fn warning_bg() -> Hsla {
    rgba(0xfcd34d1a).into()
}

pub fn border_subtle() -> Hsla {
    rgba(0xffffff0f).into()
}

pub fn border_card() -> Hsla {
    rgba(0xffffff0c).into()
}

pub fn border_card_hover() -> Hsla {
    rgba(0x9cc4ff33).into()
}

pub fn border_focus() -> Hsla {
    rgba(0x9cc4ff66).into()
}

pub fn modal_backdrop() -> Hsla {
    rgba(0x000000bf).into()
}

pub fn modal_backdrop_danger() -> Hsla {
    rgba(0x8813378c).into()
}

pub fn danger_border() -> Hsla {
    rgba(0xfb71854d).into()
}

pub fn radius_sm() -> Pixels {
    px(6.0)
}

pub fn radius_md() -> Pixels {
    px(10.0)
}

pub fn radius_lg() -> Pixels {
    px(12.0)
}

pub fn radius_xl() -> Pixels {
    px(16.0)
}

pub fn radius_2xl() -> Pixels {
    px(24.0)
}

pub fn radius_full() -> Pixels {
    px(9999.0)
}
