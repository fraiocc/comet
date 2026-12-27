use gpui::{
    AnyElement, BoxShadow, ClickEvent, ElementId, FontWeight, SharedString, Window, div, hsla,
    point, prelude::*, px, rgba,
};

use crate::animations;
use crate::components::ui_icon;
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
        .px(px(32.0))
        .pt(px(26.0))
        .pb(px(18.0))
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child(title.into()),
                )
                .when_some(subtitle, |el, sub| {
                    el.child(
                        div()
                            .text_size(px(13.5))
                            .text_color(theme::muted())
                            .child(sub),
                    )
                }),
        )
        .child(
            div()
                .id(close_btn_id)
                .w(px(38.0))
                .h(px(38.0))
                .flex_shrink_0()
                .rounded(theme::radius_lg())
                .bg(rgba(0xffffff0d))
                .hover(|s| s.bg(theme::danger_bg()))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(move |ev, window, cx| {
                    on_close_btn(ev, window, cx);
                })
                .child(ui_icon("win-close", 15.0, theme::muted())),
        );

    let mut body_wrap = div()
        .id(body_scroll_id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(px(32.0))
        .py(px(22.0));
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
        .border_color(rgba(0xffffff12))
        .rounded(px(26.0))
        .shadow(vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.72),
            offset: point(px(0.0), px(28.0)),
            blur_radius: px(84.0),
            spread_radius: px(-8.0),
            inset: false,
        }])
        .flex()
        .flex_col()
        .overflow_hidden()
        .on_click(|_ev, _window, cx| {
            cx.stop_propagation();
        })
        .child(header)
        .child(div().mx(px(32.0)).h(px(1.0)).bg(rgba(0xffffff0d)))
        .child(body_wrap)
        .when_some(footer, |el, ft| {
            el.child(div().mx(px(32.0)).h(px(1.0)).bg(rgba(0xffffff0d)))
                .child(
                    div()
                        .px(px(32.0))
                        .py(px(18.0))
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
