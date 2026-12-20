//! The per-region timing in Vitra-motion.html's reveal(). All geometry is in
//! logical pixels. Slow motion scales one clock, including the Aurora gradient.
use super::{Instant, Params, palette, spec};
use std::{cell::Cell, f64::consts::TAU, rc::Rc};

const FULL: usize = 0;
const CASCADE: usize = 2;
const RIPPLE: usize = 3;

#[cfg(target_arch = "wasm32")]
fn random_unit() -> f64 {
    js_sys::Math::random()
}

#[cfg(not(target_arch = "wasm32"))]
fn random_unit() -> f64 {
    use std::{collections::hash_map::RandomState, hash::BuildHasher};
    let bits = RandomState::new().hash_one(()) >> 11;
    bits as f64 / (1_u64 << 53) as f64
}

fn noise(i: f64) -> f64 {
    let n = (i * 73.135).sin() * 42581.;
    n - n.floor()
}

#[derive(Clone)]
pub(super) struct Reveal {
    start: Instant,
    frame_ms: Option<f64>,
    end_ms: Rc<Cell<f64>>,
    fx: usize,
    play: usize,
    speed: f64,
    vary: f64,
    seed: f64,
    drift: f64,
    reverse: bool,
    origin: [f64; 2],
    diagonal: f64,
    duration: f64,
    spread: f64,
}

impl Reveal {
    pub(super) fn new(
        fx: usize,
        play: usize,
        organic: bool,
        slow: bool,
        reverse: bool,
        origin: [f32; 2],
        viewport: [f32; 2],
        layer_count: usize,
    ) -> Self {
        let seed = if organic {
            random_unit() * spec::SEED_RANGE
        } else {
            0.
        };
        let drift = (seed * 2.31).sin();
        let scale = if play == FULL { 1. } else { spec::REGION_SCALE };
        let duration = f64::from(spec::DURATIONS[fx]) * scale * (1. + 0.09 * drift);
        let spread = match play {
            CASCADE => layer_count.saturating_sub(1) as f64 * spec::CASCADE_MS,
            RIPPLE => spec::RIPPLE_MS,
            _ => 0.,
        };
        let [width, height] = viewport.map(f64::from);
        Self {
            start: Instant::now(),
            frame_ms: None,
            end_ms: Rc::new(Cell::new(0.)),
            fx,
            play,
            speed: if slow { 4. } else { 1. },
            vary: f64::from(organic),
            seed,
            drift,
            reverse: organic && reverse,
            origin: origin.map(f64::from),
            diagonal: width.hypot(height).max(1.),
            duration,
            spread,
        }
    }

    fn elapsed(&self) -> f64 {
        self.frame_ms
            .unwrap_or_else(|| self.start.elapsed().as_secs_f64() * 1000. / self.speed)
    }

    // All paint callbacks in a frame use the same timestamp, even when a window
    // takes longer to draw. Only the completion time is shared across frames.
    pub(super) fn frame(&self) -> Self {
        Self {
            frame_ms: Some(self.elapsed()),
            ..self.clone()
        }
    }

    pub(super) fn running(&self) -> bool {
        let end = self.end_ms.get();
        // Before the first layout there are no measured region distances yet.
        self.elapsed()
            < if end == 0. {
                self.spread + self.duration * 1.09
            } else {
                end
            }
    }

    pub(super) fn params(&self, i: usize, bounds: [f32; 4]) -> Option<Params> {
        let [x, y, w, h] = bounds.map(f64::from);
        let [ox, oy] = self.origin;
        let delay = match self.play {
            CASCADE => i as f64 * spec::CASCADE_MS,
            RIPPLE if i > 0 => {
                self.spread * (x + w * 0.5 - ox).hypot(y + h * 0.5 - oy) / self.diagonal
            }
            _ => 0.,
        };
        let delay = if self.spread > 0. && self.vary != 0. {
            let f = delay / self.spread;
            self.spread * (f + spec::DELAY_VARIATION * self.drift * (f * TAU).sin())
        } else {
            delay
        };
        let i = i as f64;
        let duration = self.duration * (1. + self.vary * 0.09 * (self.seed + i).cos());
        self.end_ms.set(self.end_ms.get().max(delay + duration));
        let elapsed = self.elapsed();
        let t = ((elapsed - delay) / duration).max(0.);
        if t >= 1. {
            return None;
        }

        let initial = self.seed + self.vary * 1.6 * noise(self.seed + i * 3.);
        let energy = self.vary * (0.75 + 0.5 * noise(self.seed + i));
        let eased = t + spec::EASE_VARIATION * energy * initial.sin() * (TAU * t).sin();
        let progress = eased * eased * (3. - 2. * eased);
        let phase = initial + t * (5. + 1.3 * energy * initial.cos());
        let mut a = palette();
        a[1] = [self.fx as f32, t as f32, phase as f32, energy as f32];
        a[2] = [
            progress as f32,
            // Reduce in f64 before the GPU applies its per-vertex noise offset.
            (self.seed * 73.135).rem_euclid(TAU) as f32,
            self.drift as f32,
            f32::from(self.reverse),
        ];
        if self.fx == 8 {
            return Some(a);
        }
        let shift = spec::CENTER_VARIATION * self.vary;
        let [cx, cy] = if self.play == FULL {
            [ox - x, oy - y]
        } else {
            [
                w * (0.5 + shift * initial.cos()),
                h * (0.5 + shift * initial.sin()),
            ]
        };
        a[3] = [
            cx as f32,
            cy as f32,
            (self.vary * elapsed * spec::SPECTRUM_SPEED) as f32,
            spec::SPECTRUM_HEIGHT as f32,
        ];

        // RGB lanes carry the five Aurora stops. The spare lanes describe the
        // two SVG strokes, with the group's fade applied after compositing.
        let aurora = self.fx == 7;
        let size = 1_f64.min(h / 150.).min(w / 200.);
        let glow = f64::from(spec::GLOW_WIDTHS[self.fx]) * size;
        let (glow_alpha, line_alpha) = if self.vary != 0. {
            (
                0.34 + 0.16 * (phase * 1.7).sin(),
                0.84 + 0.16 * (phase * 1.4).cos(),
            )
        } else {
            (spec::GLOW_OPACITY, 1.)
        };
        a[4][3] = if aurora {
            0.
        } else {
            spec::TINTS[self.fx] as f32
        };
        a[5][3] = glow.max(3.) as f32;
        a[6][3] = if aurora {
            spec::AURORA_LINE
        } else {
            spec::FRONT_LINE
        } as f32;
        a[7][3] = glow_alpha as f32;
        a[8][3] = (line_alpha * if aurora { 1. } else { spec::LINE_ALPHA }) as f32;
        Some(a)
    }
}
