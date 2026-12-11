use std::time::Duration;

use gpui::{
    Animation, AnimationExt, FontWeight, div, ease_out_quint, linear_color_stop, linear_gradient,
    prelude::*, px, rgb,
};

use crate::animations;
use crate::components::comet_logo;
use crate::theme;

pub fn render_splash(status_text: &str) -> impl IntoElement {
    let streak = div()
        .w(px(220.0))
        .h(px(3.0))
        .rounded(theme::radius_full())
        .bg(linear_gradient(
            90.0,
            linear_color_stop(gpui::rgba(0x9cc4ff00), 0.0),
            linear_color_stop(rgb(0x9cc4ff), 1.0),
        ))
        .with_animation(
            "splash-streak",
            Animation::new(Duration::from_millis(850)).with_easing(ease_out_quint()),
            |el, delta| {
                let w = 24.0 + delta * 196.0;
                el.w(px(w)).opacity(delta)
            },
        );

    let logo_block = animations::fade_up(
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.0))
            .child(comet_logo(64.0))
            .child(
                div()
                    .text_size(px(28.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::heading())
                    .child("Comet"),
            )
            .child(
                div()
                    .text_size(px(13.5))
                    .text_color(theme::muted())
                    .child("Release Publishing Workspace"),
            ),
        "splash-logo-reveal",
        520,
        16.0,
    );

    let status_block = animations::fade_in(
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(animations::pulse_dot(
                div()
                    .w(px(7.0))
                    .h(px(7.0))
                    .rounded(theme::radius_full())
                    .bg(theme::accent()),
                "splash-dot",
            ))
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme::subtle())
                    .child(status_text.to_string()),
            ),
        "splash-status",
        650,
    );

    div()
        .size_full()
        .bg(theme::bg())
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(22.0))
        .child(logo_block)
        .child(streak)
        .child(status_block)
}
