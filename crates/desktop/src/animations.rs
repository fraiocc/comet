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

pub fn fade_up_delayed(
    el: Div,
    id: impl Into<ElementId>,
    duration_ms: u64,
    delay_ms: u64,
    offset_px: f32,
) -> AnimationElement<Div> {
    let total_ms = (duration_ms + delay_ms).max(1);
    let delay_frac = delay_ms as f32 / total_ms as f32;
    let active_frac = (1.0 - delay_frac).max(0.001);

    el.with_animation(
        id,
        Animation::new(Duration::from_millis(total_ms)),
        move |div, t| {
            let local = ((t - delay_frac) / active_frac).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - local).powi(5);
            let y = (1.0 - eased) * offset_px;
            div.opacity(eased).mt(px(y))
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
        Animation::new(Duration::from_millis(260)).with_easing(ease_out_quint()),
        |div, delta| {
            let y = (1.0 - delta) * 16.0;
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
