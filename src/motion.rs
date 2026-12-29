//! Gallery and extensions share GPUI Kit's timing, easing and paint transforms.
pub use crate::base::motion::{Easing, MotionTransform, Timing};
#[cfg(feature = "reorder")]
pub(crate) use crate::base::animation::cubic_bezier;
#[cfg(feature = "popover-motion")]
pub(crate) use crate::base::animation::ease_out_cubic;
pub type Position = (f32, f32);

pub fn progress(ms: u64, elapsed: std::time::Duration, reduced: bool) -> f32 {
    if reduced {
        return 1.;
    }
    Timing::new(std::time::Duration::from_millis(ms))
        .sample(elapsed)
        .directed_progress
}
