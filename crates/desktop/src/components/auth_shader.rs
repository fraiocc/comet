use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    Bounds, Context, ObjectFit, Pixels, RenderImage, Window, canvas, div, img, point, prelude::*,
    px, quad, rgba, size,
};
use image::{Frame, RgbaImage};
use smallvec::smallvec;

const TEX_W: u32 = 192;
const TEX_H: u32 = 112;
const FRAME_INTERVAL: Duration = Duration::from_millis(42);

struct Star {
    u: f32,
    v: f32,
    radius: f32,
    speed: f32,
    phase: f32,
    brightness: f32,
}

pub struct AuthAtmosphere {
    start: Instant,
    last_frame: Instant,
    current_frame: Arc<RenderImage>,
    stars: Vec<Star>,
}

impl AuthAtmosphere {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let now = Instant::now();
        let current_frame = render_atmosphere_frame(0.0);
        let stars = build_stars();
        Self {
            start: now,
            last_frame: now,
            current_frame,
            stars,
        }
    }
}

impl Render for AuthAtmosphere {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let t = now.duration_since(self.start).as_secs_f32();

        if now.duration_since(self.last_frame) >= FRAME_INTERVAL {
            let next = render_atmosphere_frame(t);
            let prev = std::mem::replace(&mut self.current_frame, next);
            let _ = window.drop_image(prev);
            self.last_frame = now;
        }

        let entity = cx.entity().clone();
        window.on_next_frame(move |window, cx| {
            entity.update(cx, |_, cx| cx.notify());
            window.refresh();
        });

        let stars: Vec<(f32, f32, f32, f32)> = self
            .stars
            .iter()
            .map(|s| {
                let twinkle = 0.58 + 0.42 * (t * s.speed + s.phase).sin();
                (s.u, s.v, s.radius, (s.brightness * twinkle).clamp(0.0, 1.0))
            })
            .collect();

        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(
                img(self.current_frame.clone())
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                canvas(
                    |_bounds, _window, _cx| {},
                    move |bounds: Bounds<Pixels>, _, window, _cx| {
                        let w = f32::from(bounds.size.width);
                        let h = f32::from(bounds.size.height);
                        let ox = f32::from(bounds.origin.x);
                        let oy = f32::from(bounds.origin.y);

                        for &(u, v, radius, alpha) in &stars {
                            let sx = ox + u * w;
                            let sy = oy + v * h;
                            let glow_r = radius * 3.0;
                            let glow_a = ((alpha * 0.24) * 255.0) as u32;
                            let core_a = (alpha * 255.0) as u32;

                            window.paint_quad(paint_quad_circle(
                                sx - glow_r,
                                sy - glow_r,
                                glow_r * 2.0,
                                0xcdeaff00 | glow_a,
                            ));
                            window.paint_quad(paint_quad_circle(
                                sx - radius,
                                sy - radius,
                                radius * 2.0,
                                0xe8f3ff00 | core_a,
                            ));
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
    }
}

fn paint_quad_circle(x: f32, y: f32, diameter: f32, hex_rgba: u32) -> gpui::PaintQuad {
    quad(
        Bounds::new(point(px(x), px(y)), size(px(diameter), px(diameter))),
        px(diameter * 0.5),
        rgba(hex_rgba),
        px(0.0),
        gpui::transparent_black(),
        gpui::BorderStyle::Solid,
    )
}

fn build_stars() -> Vec<Star> {
    let mut stars = Vec::with_capacity(72);
    for i in 0..72u32 {
        let fi = i as f32;
        let u = fract_sin(fi * 12.9898 + 4.1414);
        let v = fract_sin(fi * 78.233 + 19.731);
        let r_sel = fract_sin(fi * 39.425 + 7.123);
        let radius = if r_sel > 0.86 {
            1.65
        } else if r_sel > 0.5 {
            1.15
        } else {
            0.85
        };
        let speed = 0.7 + fract_sin(fi * 53.17 + 1.9) * 1.9;
        let phase = fract_sin(fi * 91.7 + 3.3) * std::f32::consts::TAU;
        let brightness = if r_sel > 0.86 {
            0.92
        } else if r_sel > 0.5 {
            0.64
        } else {
            0.42
        };
        stars.push(Star {
            u,
            v,
            radius,
            speed,
            phase,
            brightness,
        });
    }
    stars
}

#[inline]
fn fract_sin(x: f32) -> f32 {
    let s = x.sin() * 43_758.547;
    s - s.floor()
}

#[inline]
fn hash21(x: f32, y: f32) -> f32 {
    let s = (x * 41.31 + y * 289.17).sin() * 26_737.367;
    s - s.floor()
}

#[inline]
fn noise(x: f32, y: f32) -> f32 {
    let ix = x.floor();
    let iy = y.floor();
    let mut fx = x - ix;
    let mut fy = y - iy;
    fx = fx * fx * (3.0 - 2.0 * fx);
    fy = fy * fy * (3.0 - 2.0 * fy);

    let a = hash21(ix, iy);
    let b = hash21(ix + 1.0, iy);
    let c = hash21(ix, iy + 1.0);
    let d = hash21(ix + 1.0, iy + 1.0);

    let ab = a + (b - a) * fx;
    let cd = c + (d - c) * fx;
    ab + (cd - ab) * fy
}

#[inline]
fn fbm(mut x: f32, mut y: f32) -> f32 {
    let mut v = 0.0;
    let mut a = 0.5;
    for _ in 0..4 {
        v += a * noise(x, y);
        let nx = (0.80 * x + 0.60 * y) * 2.02;
        let ny = (-0.60 * x + 0.80 * y) * 2.02;
        x = nx;
        y = ny;
        a *= 0.5;
    }
    v
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn render_atmosphere_frame(t: f32) -> Arc<RenderImage> {
    let w = TEX_W as usize;
    let h = TEX_H as usize;
    let aspect = TEX_W as f32 / TEX_H as f32;

    let focus_ax = -0.18 + (t * 0.12).sin() * 0.08;
    let focus_ay = 0.14 + (t * 0.10).cos() * 0.06;
    let focus_bx = 0.26 + (t * 0.09).cos() * 0.08;
    let focus_by = -0.18 + (t * 0.11).sin() * 0.06;

    let t_q1x = t * 0.032;
    let t_q1y = -t * 0.022;
    let t_q2x = -t * 0.025 + 3.4;
    let t_q2y = t * 0.018 + 1.9;
    let t_r1 = t * 0.02;
    let t_r2 = -t * 0.018;

    let mut pixels = vec![0u8; w * h * 4];

    for y in 0..h {
        let uv_y = 1.0 - (y as f32 + 0.5) / h as f32;
        let py = uv_y - 0.5;
        let base_r = 0.028 + (0.042 - 0.028) * uv_y;
        let base_g = 0.030 + (0.045 - 0.030) * uv_y;
        let base_b = 0.048 + (0.075 - 0.048) * uv_y;

        for x in 0..w {
            let uv_x = (x as f32 + 0.5) / w as f32;
            let px_coord = (uv_x - 0.5) * aspect;

            let qx = fbm(px_coord * 1.35 + t_q1x, py * 1.35 + t_q1y);
            let qy = fbm(px_coord * 1.45 + t_q2x, py * 1.45 + t_q2y);

            let rx = fbm(
                px_coord * 1.9 + 1.6 * qx + 1.7 + t_r1,
                py * 1.9 + 1.6 * qy + 9.2 + t_r1,
            );
            let ry = fbm(
                px_coord * 1.8 + 1.5 * qx + 8.3 + t_r2,
                py * 1.8 + 1.5 * qy + 2.8 + t_r2,
            );

            let mist = fbm(px_coord * 1.6 + rx * 1.4, py * 1.6 + ry * 1.4);

            let dax = px_coord - focus_ax;
            let day = (py - focus_ay) * 1.15;
            let glow_a = (-(dax * dax + day * day).sqrt() * 2.1).exp();

            let dbx = (px_coord - focus_bx) * 0.95;
            let dby = (py - focus_by) * 1.1;
            let glow_b = (-(dbx * dbx + dby * dby).sqrt() * 2.2).exp();

            let mut r = base_r;
            let mut g = base_g;
            let mut b = base_b;

            let cobalt = (mist * 0.55 + glow_a * 0.65) * 0.72;
            r += 0.09 * cobalt;
            g += 0.36 * cobalt;
            b += 0.96 * cobalt;

            let violet = (ry * 0.48 + glow_b * 0.55) * 0.52;
            r += 0.46 * violet;
            g += 0.32 * violet;
            b += 0.92 * violet;

            let cyan = (mist * glow_a * 1.75).clamp(0.0, 1.0).powf(1.8) * 0.85;
            r += 0.58 * cyan;
            g += 0.80 * cyan;
            b += 1.00 * cyan;

            let hx = px_coord - 0.02;
            let hy = py - 0.06;
            let halo_dist = (hx * hx + hy * hy).sqrt();
            let soft_orb = (-((halo_dist - 0.34).abs()) * 14.0).exp() * (0.45 + 0.55 * rx);
            r += 0.62 * soft_orb * 0.24;
            g += 0.82 * soft_orb * 0.24;
            b += 1.00 * soft_orb * 0.24;

            let p_len = (px_coord * px_coord + py * py).sqrt();
            let vignette = 0.72 + 0.28 * smoothstep(1.25, 0.28, p_len);
            r = (r * vignette).clamp(0.0, 1.0);
            g = (g * vignette).clamp(0.0, 1.0);
            b = (b * vignette).clamp(0.0, 1.0);

            let idx = (y * w + x) * 4;
            // GPUI RenderImage expects BGRA pixel layout on Windows/Metal/Vulkan
            pixels[idx] = (b * 255.0) as u8;
            pixels[idx + 1] = (g * 255.0) as u8;
            pixels[idx + 2] = (r * 255.0) as u8;
            pixels[idx + 3] = 255;
        }
    }

    let rgba_img = RgbaImage::from_raw(TEX_W, TEX_H, pixels).expect("atmosphere buffer size");
    Arc::new(RenderImage::new(smallvec![Frame::new(rgba_img)]))
}
