use std::sync::{Arc, OnceLock};

use gpui::{Div, Image, ImageFormat, ObjectFit, img, prelude::*, px};

const LOGO_PNG: &[u8] = include_bytes!("../../assets/icon.png");

fn logo_image() -> Arc<Image> {
    static IMAGE: OnceLock<Arc<Image>> = OnceLock::new();
    Arc::clone(
        IMAGE.get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, LOGO_PNG.to_vec()))),
    )
}

pub fn comet_logo(size_px: f32) -> Div {
    let radius = size_px * 0.26;
    let inner = size_px * 0.84;

    gpui::div()
        .w(px(size_px))
        .h(px(size_px))
        .rounded(px(radius))
        .bg(crate::theme::surface_2())
        .border_1()
        .border_color(crate::theme::border_card())
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .child(
            img(logo_image())
                .w(px(inner))
                .h(px(inner))
                .object_fit(ObjectFit::Contain),
        )
}
