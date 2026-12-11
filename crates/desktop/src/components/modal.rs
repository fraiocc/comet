use gpui::{
    AnyElement, ClickEvent, ElementId, FontWeight, SharedString, Window, div, prelude::*, px,
};

use crate::animations;
use crate::components::{ButtonSize, ButtonVariant, button};
use crate::smooth_scroll::SmoothScroll;
use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalTone {
    Default,
    Danger,
}

#[allow(clippy::too_many_arguments)]
pub fn modal_overlay(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    tone: ModalTone,
    max_width: f32,
    scroll_handle: Option<&SmoothScroll>,
    body: AnyElement,
    footer: Option<AnyElement>,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let backdrop_col = match tone {
        ModalTone::Default => theme::modal_backdrop(),
        ModalTone::Danger => theme::modal_backdrop_danger(),
    };
    let panel_border = match tone {
        ModalTone::Default => theme::border_card(),
        ModalTone::Danger => theme::danger_border(),
    };
    let id_el: ElementId = id.into();
    let backdrop_id = SharedString::from(format!("modal-backdrop-{id_el:?}"));
    let panel_id = SharedString::from(format!("modal-panel-{id_el:?}"));
    let anim_backdrop_id = SharedString::from(format!("modal-anim-bg-{id_el:?}"));
    let anim_panel_id = SharedString::from(format!("modal-anim-panel-{id_el:?}"));
    let body_scroll_id = SharedString::from(format!("modal-scroll-{id_el:?}"));
    let close_btn_id = SharedString::from(format!("modal-close-{id_el:?}"));

    let on_close_rc = std::rc::Rc::new(on_close);
    let on_close_btn = on_close_rc.clone();

    let header = div()
        .px(px(22.0))
        .py(px(18.0))
        .border_b_1()
        .border_color(theme::border_subtle())
        .flex()
        .items_start()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(16.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child(title.into()),
                )
                .when_some(subtitle, |el, sub| {
                    el.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme::muted())
                            .child(sub),
                    )
                }),
        )
        .child(
            button(
                close_btn_id,
                "✕",
                ButtonVariant::Ghost,
                ButtonSize::Sm,
                false,
            )
            .on_click(move |ev, window, cx| {
                on_close_btn(ev, window, cx);
            }),
        );

    let mut body_wrap = div()
        .id(body_scroll_id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(px(22.0))
        .py(px(18.0));
    if let Some(scroll) = scroll_handle {
        body_wrap = body_wrap
            .track_scroll(scroll.handle())
            .on_scroll(scroll.wheel_handler());
    }
    let body_wrap = body_wrap.child(body);

    let panel = div()
        .id(panel_id)
        .w(px(max_width))
        .max_w_full()
        .max_h(px(740.0))
        .bg(theme::surface())
        .border_1()
        .border_color(panel_border)
        .rounded(theme::radius_2xl())
        .flex()
        .flex_col()
        .overflow_hidden()
        .on_click(|_ev, _window, cx| {
            cx.stop_propagation();
        })
        .child(header)
        .child(body_wrap)
        .when_some(footer, |el, ft| {
            el.child(
                div()
                    .px(px(22.0))
                    .py(px(14.0))
                    .border_t_1()
                    .border_color(theme::border_subtle())
                    .bg(theme::sidebar_bg())
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(10.0))
                    .child(ft),
            )
        });

    let backdrop = div()
        .id(backdrop_id)
        .size_full()
        .bg(backdrop_col)
        .p(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .on_click(move |ev, window, cx| {
            on_close_rc(ev, window, cx);
        })
        .child(animations::modal_enter(div().child(panel), anim_panel_id));

    div()
        .absolute()
        .inset_0()
        .child(animations::fade_in(
            div().size_full().child(backdrop),
            anim_backdrop_id,
            180,
        ))
        .into_any_element()
}
