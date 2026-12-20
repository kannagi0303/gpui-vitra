use super::*;
use std::cell::{Cell, RefCell};
#[path = "reveal.rs"]
mod reveal;
use reveal::Reveal;
#[path = "compositor.rs"]
mod compositor;
use compositor::Compositor;
type Params = [[f32; 4]; 21];
pub(super) fn blank() -> Params {
    [[0.; 4]; 21]
}
fn palette() -> Params {
    let mut a = blank();
    for (v, c) in a[4..9].iter_mut().zip(spec::COLORS) {
        *v = [
            (c >> 16) as f32 / 255.,
            ((c >> 8) & 255) as f32 / 255.,
            (c & 255) as f32 / 255.,
            0.,
        ];
    }
    a
}
pub(super) fn bezier(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    let (mut lo, mut hi) = (0., 1.);
    let curve = |t: f32, p: f32, q: f32| 3. * (1. - t) * t * ((1. - t) * p + t * q) + t * t * t;
    for _ in 0..16 {
        let t = (lo + hi) * 0.5;
        if curve(t, a, c) < x { lo = t } else { hi = t }
    }
    curve(lo, b, d)
}
pub struct Lamp {
    pub knobs: [f32; 8],
    pub enabled: bool,
    pos: [f32; 2],
    alpha: f32,
    last: Instant,
}
impl Default for Lamp {
    fn default() -> Self {
        Self {
            knobs: [110., 100., 50., 0., 0., 255., 255., 255.],
            enabled: true,
            pos: [0.; 2],
            alpha: 0.,
            last: Instant::now(),
        }
    }
}
impl Lamp {
    pub fn tick(&mut self, w: &Window) -> bool {
        let dt = (self.last.elapsed().as_secs_f32() * 1000.).clamp(1., 48.);
        self.last = Instant::now();
        let p = w.mouse_position();
        let mix = |t: f32| if t <= 0. { 1. } else { 1. - (-dt / t).exp() };
        let mut active = false;
        for (v, to) in self.pos.iter_mut().zip([f32::from(p.x), f32::from(p.y)]) {
            *v += (to - *v) * mix(self.knobs[3]);
            active |= (to - *v).abs() > 0.1
        }
        let target = f32::from(self.enabled && w.is_window_hovered());
        self.alpha += (target - self.alpha) * mix(self.knobs[4] / 3.);
        active || (target - self.alpha).abs() > 0.002
    }
}
// The art and halo share a pausable timeline. Opacity fades in wall time
// even while the underlying artwork is paused.
struct AuraClock {
    elapsed: Duration,
    last: Instant,
    playing: bool,
    target: f32,
    from: f32,
    fade: Instant,
}
impl Default for AuraClock {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            elapsed: Duration::ZERO,
            last: now,
            playing: true,
            target: 1.,
            from: 1.,
            fade: now,
        }
    }
}
impl AuraClock {
    fn sample(&self, now: Instant) -> f32 {
        let t = now.duration_since(self.fade).as_secs_f32() / 0.32;
        if t >= 1. || self.from == self.target {
            return self.target;
        }
        self.from + (self.target - self.from) * bezier(t, 0.25, 0.1, 0.25, 1.)
    }
    fn update(&mut self, enabled: bool, reduce: bool) -> bool {
        let now = Instant::now();
        if self.playing {
            self.elapsed += now.duration_since(self.last)
        }
        self.last = now;
        self.playing = enabled && !reduce;
        let target = f32::from(enabled);
        if target != self.target {
            self.from = self.sample(now);
            self.fade = now;
            self.target = target;
        }
        if reduce {
            self.from = target;
        }
        self.playing || self.sample(now) != target
    }
}

pub struct Motion {
    pub open: usize,
    pub fx: usize,
    pub play: usize,
    pub organic: bool,
    pub slow: bool,
    pub lamp: Lamp,
    aura: AuraClock,
    compositor: Compositor,
    reveal: Option<Reveal>,
    slots: RefCell<Vec<AuraLayer>>,
    next: Cell<usize>,
    reflow: Option<(Instant, [(f32, f32); 7])>,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            open: 0,
            fx: 0,
            play: 2,
            organic: true,
            slow: false,
            lamp: Default::default(),
            aura: Default::default(),
            compositor: Default::default(),
            reveal: None,
            slots: Default::default(),
            next: Default::default(),
            reflow: None,
        }
    }
}
impl Motion {
    pub fn start(&mut self, what: usize, reverse: bool, size: (f32, f32)) {
        let origin = self.compositor.origins.get()[what];
        self.reveal = Some(Reveal::new(
            self.fx,
            self.play,
            self.organic,
            self.slow,
            reverse,
            origin,
            [size.0, size.1],
            self.compositor.regions.borrow().len() + 1,
        ));
    }
    pub fn cancel(&mut self) {
        self.reveal = None;
    }
    pub fn resize(&mut self, prev: [(f32, f32); 7]) {
        self.reflow = Some((Instant::now(), prev))
    }
    pub fn icon(&self, i: usize, x: f32, y: f32, cx: &App) -> (f32, f32) {
        if let Some((time, from)) = &self.reflow {
            if !cx.reduce_motion() {
                let t = 1.
                    - bezier(
                        (time.elapsed().as_secs_f32() * 4.).min(1.),
                        0.25,
                        0.1,
                        0.25,
                        1.,
                    );
                return (x + (from[i].0 - x) * t, y + (from[i].1 - y) * t);
            }
        }
        (x, y)
    }

    pub fn begin(&mut self, w: &Window, aura: bool, reduce: bool, capture: bool) -> bool {
        self.next.set(0);
        // Measure the outgoing layout only once. Closing a window while the
        // reveal runs must not change the timing or index of later regions.
        self.compositor.collecting = capture.then_some(self.play);
        if capture {
            self.compositor.regions.borrow_mut().clear();
        }
        if reduce || self.reveal.as_ref().is_some_and(|fx| !fx.running()) {
            self.cancel();
        }
        if reduce
            || self
                .reflow
                .as_ref()
                .is_some_and(|(t, _)| t.elapsed().as_secs_f32() >= 0.25)
        {
            self.reflow = None;
        }
        let light = self.lamp.tick(w);
        let moving = self.aura.update(aura, reduce);
        moving || (!reduce && (light || self.reveal.is_some() || self.reflow.is_some()))
    }
    pub(super) fn pass(&self, mode: i32, mut a: Params) -> gpui::AnyElement {
        let n = self.next.get();
        self.next.set(n + 1);
        let mut slots = self.slots.borrow_mut();
        if slots.len() <= n {
            slots.push(Default::default())
        }
        let slot = slots[n].clone();
        gpui::canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                if mode == 8 {
                    a[1][0] -= f32::from(b.origin.x);
                    a[1][1] -= f32::from(b.origin.y);
                    let [px, py, _, alpha] = a[1];
                    let r = 32.;
                    if alpha < 0.0001
                        || px < -r
                        || py < -r
                        || px > f32::from(b.size.width) + r
                        || py > f32::from(b.size.height) + r
                    {
                        return;
                    }
                }
                compositor::paint(&slot, mode, a, b, w)
            },
        )
        .absolute()
        .inset_0()
        .into_any_element()
    }
    pub fn capture(&self, n: i32) -> gpui::AnyElement {
        self.pass(n, blank())
    }
    pub fn rim(&self, r: f32, strength: f32, cx: &App) -> gpui::AnyElement {
        if !VitraTheme::current(cx).glass_enabled() {
            return gpui::Empty.into_any_element();
        }
        self.optical_rim(r, strength, cx)
    }
    pub fn optical_rim(&self, r: f32, strength: f32, cx: &App) -> gpui::AnyElement {
        self.rim_pass(r, strength, false, cx)
    }
    pub fn title_rim(&self, radius: f32, cx: &App) -> gpui::AnyElement {
        if !VitraTheme::current(cx).glass_enabled() {
            return gpui::Empty.into_any_element();
        }
        self.rim_pass(radius, -1., true, cx)
    }
    fn rim_pass(&self, r: f32, strength: f32, top_only: bool, cx: &App) -> gpui::AnyElement {
        let l = &self.lamp;
        let k = l.knobs;
        let mut a = blank();
        let peak = if strength < 0. {
            0.08
        } else if cx.theme().is_dark() {
            60. * strength / 255.
        } else {
            0.6
        };
        a[1] = [l.pos[0], l.pos[1], k[0], k[1] * 0.01 * l.alpha * peak];
        a[2] = [k[5] / 255., k[6] / 255., k[7] / 255., r];
        a[3] = [k[2] / 50., f32::from(top_only), 0., strength];
        self.pass(8, a)
    }
    pub fn wallpaper(&self, dark: bool) -> gpui::AnyElement {
        let t = (self.aura.elapsed.as_secs_f64() % 48.) as f32;
        let opacity = self.aura.sample(self.aura.last);
        let ease = |x: f32| bezier(1. - (x % 2. - 1.).abs(), 0.42, 0., 0.58, 1.);
        let mut a = palette();
        a[1] = [f32::from(!dark), ease(t / 6.), opacity, 0.];
        for (i, h) in spec::BAR_HEIGHTS.into_iter().enumerate() {
            a[2 + i / 4][i % 4] = h as f32;
            a[4 + i][3] = -32. * ease((t + i as f32 * 1.5) / 8.)
        }
        self.pass(1, a)
    }
}
pub fn icon(name: &str, size: f32, color: gpui::Hsla) -> impl IntoElement + use<> {
    gpui::svg()
        .data(spec::icon(name))
        .text_color(color)
        .size(px(size))
}
