use crate::motion::{MotionTransform, Position, progress};
pub const MS: u64 = 150;

/// For custom panels only. Kit popovers already animate themselves.
pub fn enter(
    trigger: Position,
    center: Position,
    elapsed: std::time::Duration,
    reduced: bool,
) -> MotionTransform {
    let t = crate::motion::ease_out_cubic(progress(MS, elapsed, reduced));
    let delta = |a: f32, b: f32| gpui::px(((a - b) * 0.12).clamp(-16., 16.) * (1. - t));
    MotionTransform {
        translation: gpui::point(delta(trigger.0, center.0), delta(trigger.1, center.1)),
        opacity: t,
        ..MotionTransform::identity()
    }
}
