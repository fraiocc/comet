use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt, Div, ElementId, Styled, ease_out_quint, px, relative,
};

pub fn fade_up(
    el: Div,
    id: impl Into<ElementId>,
    duration_ms: u64,
    offset_px: f32,
) -> AnimationElement<Div> {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(duration_ms)).with_easing(ease_out_quint()),
        move |div, delta| {
            let y = (1.0 - delta) * offset_px;
            div.opacity(delta).mt(px(y))
        },
    )
}

pub fn fade_in(el: Div, id: impl Into<ElementId>, duration_ms: u64) -> AnimationElement<Div> {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(duration_ms)).with_easing(ease_out_quint()),
        |div, delta| div.opacity(delta),
    )
}

pub fn modal_enter(el: Div, id: impl Into<ElementId>) -> AnimationElement<Div> {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
        |div, delta| {
            let y = (1.0 - delta) * 14.0;
            div.opacity(delta).mt(px(y))
        },
    )
}

pub fn shrink_bar(el: Div, id: impl Into<ElementId>, duration_ms: u64) -> AnimationElement<Div> {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(duration_ms)),
        |div, delta| div.w(relative((1.0 - delta).max(0.0))),
    )
}

pub fn pulse_dot(el: Div, id: impl Into<ElementId>) -> AnimationElement<Div> {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(1400))
            .repeat()
            .with_easing(gpui::pulsating_between(0.35, 1.0)),
        |div, delta| div.opacity(delta),
    )
}
