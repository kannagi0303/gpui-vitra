//! Composable horizontal slider. The caller owns the value, events and overlays.
use super::progress;
use gpui::{Entity, Pixels, Rgba, prelude::*};
use gpui_base::slider::{Slider, SliderIndicator, SliderState, SliderThumb, SliderTrack};

/// Keep the full parent area interactive even when the painted rail is thin.
pub fn horizontal(state: &Entity<SliderState>, track: impl IntoElement) -> Slider {
    Slider::new(state).size_full().child(
        SliderTrack::new(state)
            .size_full()
            .flex()
            .items_center()
            .child(track),
    )
}

/// Add range decorations and the thumb as children in paint order.
pub fn rail(
    state: &Entity<SliderState>,
    height: Pixels,
    glass: bool,
    flat_color: Rgba,
) -> SliderIndicator {
    SliderIndicator::new(state)
        .relative()
        .flex()
        .items_center()
        .w_full()
        .h(height)
        .rounded_full()
        .bg(progress::rail(glass, flat_color))
}

pub fn thumb(state: &Entity<SliderState>, glass: bool, color: Rgba) -> SliderThumb {
    SliderThumb::new(state)
        .start(false)
        .flex_none()
        .rounded_full()
        .bg(progress::segment(glass, color))
}
