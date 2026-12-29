use crate::motion::{MotionTransform, progress};
pub const MS: u64 = 320;

#[derive(Clone, Copy)]
pub enum Gesture {
    Turn,
    Lift,
    Pulse,
    Switch,
}

impl Gesture {
    pub fn sample(self, elapsed: std::time::Duration, reduced: bool) -> MotionTransform {
        let t = progress(MS, elapsed, reduced);
        if t >= 1. {
            return MotionTransform::identity();
        }
        let phase = std::f32::consts::PI * t;
        let pulse = phase.sin().powi(2);
        let mut pose = MotionTransform::identity();
        match self {
            Self::Turn => pose.rotation_radians = 0.45 * pulse,
            Self::Lift => pose.translation.y = gpui::px(-2.2 * pulse),
            Self::Pulse => pose.scale.x += 0.15 * pulse,
            Self::Switch => {
                pose.scale.x -= 0.18 * pulse;
                pose.rotation_radians = -0.28 * pulse;
            }
        }
        pose.scale.y = pose.scale.x;
        pose
    }
}
