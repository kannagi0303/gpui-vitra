use super::*;
use crate::motion::{Motion, bezier, blank, icon};
use std::cell::OnceCell;

const EASE: [f32; 4] = [0.25, 0.1, 0.25, 1.];
const EASE_OUT: [f32; 4] = [0., 0., 0.58, 1.];

// The time and easing belong to this particular motion. Changing the toolbar's
// speed or effect while a window is moving must not retime its current frame.
#[derive(Default)]
struct Timeline {
    started: Option<Instant>,
    duration_ms: f32,
    offset: f32,
    forward: bool,
    curve: [f32; 4],
}

impl Timeline {
    fn time(&self) -> f32 {
        self.started.map_or(1., |start| {
            (self.offset + start.elapsed().as_secs_f32() * 1000. / self.duration_ms).min(1.)
        })
    }

    fn sample(&self, t: f32) -> f32 {
        if t >= 1. {
            return f32::from(self.forward);
        }
        let [a, b, c, d] = self.curve;
        let p = bezier(t, a, b, c, d).clamp(0., 1.);
        if self.forward { p } else { 1. - p }
    }

    fn play(&mut self, forward: bool, from: f32, duration_ms: f32, curve: [f32; 4]) {
        self.forward = forward;
        self.curve = curve;
        self.duration_ms = duration_ms;
        let done = if forward { from } else { 1. - from };
        // Invert the destination timing curve on reversal. Keeping the same
        // eased position also preserves rotation, scale and opacity.
        let [a, b, c, d] = curve;
        self.offset = bezier(done, b, a, d, c);
        self.started = (duration_ms > 0. && done < 1.).then(Instant::now);
    }
}

#[derive(Default)]
pub(super) struct Opening {
    clock: Timeline,
    style: usize,
    origin: OnceCell<[f32; 2]>,
    burst: bool,
    pub center: std::cell::Cell<Option<(f32, f32)>>,
}

impl Opening {
    pub fn set(&mut self, visible: bool, replay: bool, style: usize, slow: bool, reduce: bool) {
        if self.clock.forward == visible && !replay {
            if reduce {
                self.finish();
            }
            return;
        }
        let from = if replay && visible { 0. } else { self.value() };
        if from == 0. || from == 1. {
            self.style = style;
            self.origin = OnceCell::new();
        }
        self.burst = visible && from == 0.;
        let (duration, curve) = if visible {
            (spec::OPEN_MS[self.style] as f32, spec::OPEN_EASING)
        } else {
            // WAAPI's reverse direction turns ease-in into a reversed ease-out.
            (225., EASE_OUT)
        };
        let speed = if reduce {
            0.
        } else if slow {
            4.
        } else {
            1.
        };
        self.clock.play(visible, from, duration * speed, curve);
    }

    pub fn finish(&mut self) {
        self.clock.started = None;
    }

    pub fn value(&self) -> f32 {
        self.clock.sample(self.clock.time())
    }

    pub fn running(&self) -> bool {
        self.clock.time() < 1.
    }
}

#[derive(Default)]
pub(super) struct Hover(Timeline);

impl Hover {
    pub fn set(&mut self, hovered: bool, reduce: bool) {
        if self.0.forward != hovered || reduce {
            self.0
                .play(hovered, self.value(), if reduce { 0. } else { 180. }, EASE);
        }
    }

    pub fn value(&self) -> f32 {
        self.0.sample(self.0.time())
    }

    pub fn running(&self) -> bool {
        self.0.time() < 1.
    }

    pub fn layout(&self, size: f32) -> (f32, f32) {
        let p = self.value();
        (size * (1. + 0.06 * p), -3. * p)
    }
}

impl Motion {
    pub fn animate(
        &self,
        window: Div,
        opening: &Opening,
        icon_center: [f32; 2],
        [x, y, w, h]: [f32; 4],
    ) -> Div {
        let t = opening.clock.time();
        if t >= 1. {
            opening
                .center
                .set(opening.clock.forward.then_some((x + w * 0.5, y + h * 0.5)));
            return if opening.clock.forward { window } else { div() };
        }
        // Like getBoundingClientRect() at launch, sample the hovered icon
        // once, so moving the pointer away cannot steer a running trajectory.
        let [ax, ay] = *opening.origin.get_or_init(|| icon_center);
        let p = opening.clock.sample(t);
        let keys = &spec::OPEN_KEYS[opening.style];
        let pair = keys.windows(2).find(|k| p <= k[1][0]).unwrap();
        let f = (p - pair[0][0]) / (pair[1][0] - pair[0][0]);
        let k = |i: usize| pair[0][i] + (pair[1][i] - pair[0][i]) * f;
        let (cx, cy) = (x + w * 0.5, y + h * 0.5);
        let mut a = blank();
        a[1] = [cx + (ax - cx) * k(1), cy + (ay - cy) * k(1), w, h];
        opening.center.set(Some((a[1][0], a[1][1])));
        a[2] = [k(2), k(3), k(4).to_radians(), k(5).to_radians()];
        // CSS interpolates an omitted property across the surrounding keys
        // which define it, independently of the transform keyframe intervals.
        let mid = keys[1][0];
        let alpha = if opening.style == 1 { 1. } else { 0.94 };
        let opacity = if p <= mid {
            alpha * p / mid
        } else {
            alpha + (1. - alpha) * (p - mid) / (1. - mid)
        };
        let radius = if opening.style == 0 {
            90. - 77. * p
        } else {
            13.
        };
        a[3] = [cx, cy, opacity, radius.min(w.min(h) * 0.5)];
        // The final perspective(950px) -> none segment blends reciprocal depth.
        if opening.style == 1 {
            a[4][0] = ((1. - p) / (1. - keys[2][0])).min(1.) / 950.;
        }
        let layer = div()
            .absolute()
            .inset_0()
            .child(self.capture(4))
            .child(window)
            .child(self.capture(5))
            .child(self.capture(6))
            .child(self.pass(7, a));
        if opening.burst {
            burst(layer, t, [ax, ay], [cx, cy, w])
        } else {
            layer
        }
    }
}

fn burst(mut layer: Div, t: f32, [ax, ay]: [f32; 2], [cx, cy, w]: [f32; 3]) -> Div {
    for (i, color) in spec::COLORS.into_iter().enumerate() {
        let i = i as f32;
        let u = (t - 0.024 * i) / 0.83;
        if !(0.0..1.).contains(&u) {
            continue;
        }
        let u = bezier(u, 0., 0., 0.58, 1.);
        let m = (u / 0.36).min(1.);
        let n = ((u - 0.36) / 0.64).max(0.);
        let dx = cx - ax + (i - 2.) * w * 0.17;
        let dy = cy - ay;
        let x = dx * (0.53 * m + 0.47 * n);
        let y = (dy * 0.42 + (i - 2.) * 16.) * (m - n) + (dy + (i * 4.).sin() * 90.) * n;
        // The source particle is 5 by 6 px, scaled around its centre.
        let width = 1. + 4. * m;
        let height = 1.2 + 8.4 * m - 3.6 * n;
        layer = layer.child(
            div()
                .absolute()
                .left(px(ax + x + (5. - width) * 0.5))
                .top(px(ay + y + (6. - height) * 0.5))
                .rounded_full()
                .w(px(width))
                .h(px(height))
                .shadow(vec![
                    gpui::BoxShadow::new(px(0.), px(0.), rgb(color).into()).blur_radius(px(19.)),
                ])
                .opacity(0.95 * (m - n))
                .bg(rgb(color)),
        )
    }
    layer
}

pub(super) fn tile(i: usize, size: f32, glass: bool) -> Div {
    animated_tile(i, size, glass, Default::default())
}

pub(super) fn animated_tile(
    i: usize,
    size: f32,
    glass: bool,
    pose: gpui_vitra::motion::MotionTransform,
) -> Div {
    let color = if i == 6 {
        0x142136
    } else {
        spec::COLORS[(i + 1) % 5]
    };
    let radius = px(size * 0.3);
    let tile = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(radius)
        .bg(rgb(color))
        .when(glass, |tile| {
            use gpui::{BoxShadow, linear_color_stop as stop, linear_gradient};
            // GPUI gradients have two stops. Split the highlight and shade at
            // the prototype's transparent stop to preserve the base colour.
            tile.shadow(vec![
                BoxShadow::new(px(0.), px(1.), rgba(0xffffffcc).into())
                    .blur_radius(px(2.))
                    .inset(),
                BoxShadow::new(px(0.), px(-2.), rgba(0x00000022).into())
                    .blur_radius(px(5.))
                    .inset(),
                BoxShadow::new(px(0.), px(6.), rgba(0x07112633).into()).blur_radius(px(15.)),
            ])
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .bg(linear_gradient(
                        145.,
                        stop(rgba(0xffffff66), 0.),
                        stop(rgba(0xffffff00), 0.51),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .bg(linear_gradient(
                        145.,
                        stop(rgba(0x00000000), 0.51),
                        stop(rgba(0x00000022), 1.),
                    )),
            )
        });
    if i == 6 {
        let scale = if size == 20. {
            0.46
        } else {
            (size / 38.).min(1.) * pose.scale.x
        };
        return tile.child(
            div().flex().items_center().gap(px(2. * scale)).children(
                spec::COLORS
                    .into_iter()
                    .zip(spec::MARK)
                    .map(|(color, height)| {
                        div()
                            .rounded_full()
                            .w(px(5. * scale))
                            .h(px(f32::from(height) * scale))
                            .bg(rgb(color))
                    }),
            ),
        );
    }
    let name = [
        "buttons",
        "selection",
        "fields",
        "layers",
        "windows",
        "lens",
    ][i];
    let glyph = if size == 20. { 14. } else { size * 0.55 };
    tile.child(transform_icon(icon(name, glyph, gpui::white()), pose))
}

pub(super) fn transform_icon(
    svg: gpui::Svg,
    pose: gpui_vitra::motion::MotionTransform,
) -> gpui::Svg {
    if pose == gpui_vitra::motion::MotionTransform::identity() {
        return svg;
    }
    svg.with_transformation(
        gpui::Transformation::rotate(gpui::radians(pose.rotation_radians))
            .with_scaling(gpui::size(pose.scale.x, pose.scale.y))
            .with_translation(pose.translation),
    )
}
