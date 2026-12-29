//! Optional instrumentation of logical positions. Never schedules a frame.
use super::*;
use gpui_vitra::motion::Position;
use std::collections::VecDeque;

type Sample = [Option<Position>; 14];

#[derive(Default)]
pub(super) struct Inspector {
    at: Option<Instant>,
    intervals: VecDeque<f32>,
    history: VecDeque<Sample>,
    jumps: usize,
    last: Option<usize>,
    slow: usize,
}
impl Inspector {
    pub fn frame(
        &mut self,
        icons: [Position; 7],
        windows: [Option<Position>; 7],
        held: Option<usize>,
        manual: bool,
    ) {
        let now = Instant::now();
        let dt = self
            .at
            .replace(now)
            .map_or(0., |prev| now.duration_since(prev).as_secs_f32() * 1000.);
        if manual || dt >= 250. {
            self.history.clear();
            self.intervals.clear();
            return;
        }
        if dt > 0. {
            if self.intervals.len() == 60 {
                self.intervals.pop_front();
            }
            self.intervals.push_back(dt);
            if dt > 33.34 {
                self.slow += 1;
            }
        }
        let sample: Sample = std::array::from_fn(|i| {
            if i < 7 {
                (Some(i) != held).then_some(icons[i])
            } else {
                windows[i - 7]
            }
        });
        // Flag isolated steps between two stationary pairs, not continuous movement.
        if self.history.len() == 3 {
            let dist = |(x, y): Position, (u, v): Position| (x - u).hypot(y - v);
            for (i, &p) in sample.iter().enumerate() {
                if let (Some(a), Some(b), Some(c), Some(d)) = (
                    self.history[0][i],
                    self.history[1][i],
                    self.history[2][i],
                    p,
                ) && dist(a, b) < 0.5
                    && dist(b, c) >= 3.
                    && dist(c, d) < 0.5
                {
                    self.jumps += 1;
                    self.last = Some(i);
                }
            }
            self.history.pop_front();
        }
        self.history.push_back(sample);
    }
    pub fn panel(&self, cx: &App) -> Div {
        let avg = self.intervals.iter().sum::<f32>() / self.intervals.len().max(1) as f32;
        let rate = if avg > 0. {
            format!("{:.0} Hz   {:.1} ms", 1000. / avg, avg)
        } else {
            "Idle".into()
        };
        let target = self.last.map_or(String::new(), |i| {
            format!(
                "{} · {}",
                if i < 7 { "Icon" } else { "Window" },
                NAMES[i % 7]
            )
        });
        panel(cx)
            .absolute()
            .right(px(12.))
            .top(px(68.))
            .rounded_lg()
            .p_3()
            .shadow_md()
            .flex()
            .flex_col()
            .gap_1()
            .text_xs()
            .child("Motion Inspector   ·   F8")
            .child(rate)
            .child(format!("Intervals >33 ms   {}", self.slow))
            .child(format!("Possible jumps   {}", self.jumps))
            .child(target)
    }
}
