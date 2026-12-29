use super::*;
use gpui_vitra::extensions::{
    icon::{Gesture, MS},
    popover,
    reorder::Reorder,
};
use gpui_vitra::motion::{MotionTransform, Position};

#[derive(Default)]
pub(super) struct Launcher {
    pub order: Reorder<7>,
    pub suppress_click: bool,
    pulses: [Option<Instant>; 7],
    toolbar: Option<(&'static str, Instant)>,
    popup: Option<(Position, Instant)>,
}
impl Launcher {
    pub fn pulse(&mut self, i: usize) {
        self.pulses[i] = Some(Instant::now());
    }
    pub fn toolbar_pulse(&mut self, id: &'static str) {
        self.toolbar = Some((id, Instant::now()));
    }
    pub fn popup(&mut self, position: Position) {
        self.popup = Some((position, Instant::now()));
    }
    pub fn toolbar_icon(&self, id: &str, svg: gpui::Svg, cx: &App) -> gpui::Svg {
        let Some((key, at)) = self.toolbar else {
            return svg;
        };
        if id != key {
            return svg;
        }
        let gesture = if id == "settings" {
            Gesture::Turn
        } else {
            Gesture::Switch
        };
        opening::transform_icon(svg, gesture.sample(at.elapsed(), cx.reduce_motion()))
    }
    pub fn pose(&self, i: usize, cx: &App) -> MotionTransform {
        let Some(at) = self.pulses[i] else {
            return MotionTransform::identity();
        };
        [
            Gesture::Lift,
            Gesture::Pulse,
            Gesture::Lift,
            Gesture::Turn,
            Gesture::Lift,
            Gesture::Turn,
            Gesture::Pulse,
        ][i]
            .sample(at.elapsed(), cx.reduce_motion())
    }
    pub fn moving(&self) -> bool {
        self.pulses
            .iter()
            .flatten()
            .chain(self.toolbar.iter().map(|(_, at)| at))
            .any(|at| at.elapsed() < Duration::from_millis(MS))
            || self
                .popup
                .is_some_and(|(_, at)| at.elapsed() < Duration::from_millis(popover::MS))
    }
    pub fn panel(&self, base: Div, width: f32, top: f32, right: f32, cx: &App) -> Div {
        let pose = self
            .popup
            .map_or_else(MotionTransform::identity, |(trigger, at)| {
                popover::enter(
                    trigger,
                    (width, top + 96.),
                    at.elapsed(),
                    cx.reduce_motion(),
                )
            });
        base.absolute()
            .top(px(top) + pose.translation.y)
            .right(px(right) - pose.translation.x)
            .opacity(pose.opacity)
    }
}

impl Desktop {
    pub(super) fn icon_positions(&self, cx: &App) -> [Position; 7] {
        std::array::from_fn(|i| {
            if let Some((id, p)) = self.launcher.order.dragging()
                && id == i
            {
                return p;
            }
            let (x, y, ..) = geometry::launcher(self.launcher.order.slot(i), self);
            self.motion.icon(i, x, y, cx)
        })
    }

    pub(super) fn move_icon(&mut self, p: Position, cx: &App) {
        let before = self.icon_positions(cx);
        let nearest = (0..NAMES.len())
            .min_by(|&a, &b| {
                let dist = |slot| {
                    let (x, y, _, width, height, _) = geometry::launcher(slot, self);
                    (p.0 - x - width * 0.5).hypot(p.1 - y - height * 0.5)
                };
                dist(a).total_cmp(&dist(b))
            })
            .unwrap();
        if self.launcher.order.update(p, nearest) {
            self.motion.resize(before);
        }
    }

    pub(super) fn drop_icon(&mut self, commit: bool, cx: &App) {
        if !self.launcher.order.pending() {
            return;
        }
        let before = self.icon_positions(cx);
        if self.launcher.order.finish(commit) {
            self.launcher.suppress_click = true;
            self.motion.resize(before);
        }
    }
}
