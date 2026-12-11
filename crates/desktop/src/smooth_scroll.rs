use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{App, ScrollDelta, ScrollEvent, ScrollHandle, Window, point, px};

const LINE_HEIGHT_PX: f32 = 46.0;
const PIXEL_MULTIPLIER: f32 = 1.15;
const DAMPING_RATE: f32 = 14.0;
const STOP_EPSILON_PX: f32 = 0.35;

struct SmoothScrollState {
    current_y: f32,
    target_y: f32,
    animating: bool,
    last_frame: Instant,
}

#[derive(Clone)]
pub struct SmoothScroll {
    handle: ScrollHandle,
    state: Rc<RefCell<SmoothScrollState>>,
}

impl SmoothScroll {
    pub fn new() -> Self {
        Self {
            handle: ScrollHandle::new(),
            state: Rc::new(RefCell::new(SmoothScrollState {
                current_y: 0.0,
                target_y: 0.0,
                animating: false,
                last_frame: Instant::now(),
            })),
        }
    }

    pub fn handle(&self) -> &ScrollHandle {
        &self.handle
    }

    pub fn reset(&self) {
        let mut st = self.state.borrow_mut();
        st.current_y = 0.0;
        st.target_y = 0.0;
        st.animating = false;
        drop(st);
        self.handle.set_offset(point(px(0.0), px(0.0)));
    }

    pub fn wheel_handler(&self) -> impl Fn(&ScrollEvent, &mut Window, &mut App) + 'static {
        let smooth = self.clone();
        move |ev: &ScrollEvent, window: &mut Window, cx: &mut App| {
            smooth.handle_wheel(ev, window, cx);
        }
    }

    fn handle_wheel(&self, ev: &ScrollEvent, window: &mut Window, cx: &mut App) {
        let dy = match ev.delta {
            ScrollDelta::Lines(lines) => lines.y * LINE_HEIGHT_PX,
            ScrollDelta::Pixels(pixels) => f32::from(pixels.y) * PIXEL_MULTIPLIER,
        };
        if dy.abs() < 0.01 {
            return;
        }

        let max_y = f32::from(self.handle.max_offset().y).abs();
        if max_y <= 0.5 {
            return;
        }

        let mut st = self.state.borrow_mut();
        let actual_y = f32::from(self.handle.offset().y);
        if !st.animating {
            st.current_y = actual_y;
            st.target_y = actual_y;
        }

        let next_target = (st.target_y + dy).clamp(-max_y, 0.0);
        if (next_target - st.target_y).abs() < 0.01 && !st.animating {
            return;
        }

        cx.stop_propagation();
        st.target_y = next_target;

        if !st.animating {
            st.animating = true;
            st.last_frame = Instant::now();
            drop(st);
            schedule_step(self.clone(), window);
        }
    }
}

impl Default for SmoothScroll {
    fn default() -> Self {
        Self::new()
    }
}

fn schedule_step(smooth: SmoothScroll, window: &mut Window) {
    window.on_next_frame(move |window, _cx| {
        let now = Instant::now();
        let (done, next_y) = {
            let mut st = smooth.state.borrow_mut();
            if !st.animating {
                return;
            }
            let max_y = f32::from(smooth.handle.max_offset().y).abs();
            st.target_y = st.target_y.clamp(-max_y, 0.0);

            let dt = now
                .duration_since(st.last_frame)
                .as_secs_f32()
                .clamp(0.001, 0.05);
            st.last_frame = now;

            let alpha = 1.0 - (-dt * DAMPING_RATE).exp();
            st.current_y += (st.target_y - st.current_y) * alpha;

            if (st.target_y - st.current_y).abs() <= STOP_EPSILON_PX {
                st.current_y = st.target_y;
                st.animating = false;
                (true, st.current_y)
            } else {
                (false, st.current_y)
            }
        };

        smooth.handle.set_offset(point(px(0.0), px(next_y)));
        window.refresh();

        if !done {
            schedule_step(smooth, window);
        }
    });
}
