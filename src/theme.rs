//! Surface policy for Vitra controls. GPUI Component owns colors, light/dark
//! mode, typography, focus rings and motion.
pub mod metrics;
use gpui::{App, Global, Pixels, px};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceStyle {
    Flat,
    #[default]
    Glass,
}

/// Glass selection controls use logical pixels for the switch and inherit
/// the Component checkbox's rem-based sizing. Flat uses native components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectionStyle {
    pub track_width: Pixels,
    pub track_height: Pixels,
    pub thumb_inset: Pixels,
    pub checkbox_max_radius: Pixels,
    pub checked_opacity: f32,
    pub thumb_opacity: f32,
}

impl Default for SelectionStyle {
    fn default() -> Self {
        Self {
            track_width: px(36.),
            track_height: px(20.),
            thumb_inset: px(2.),
            checkbox_max_radius: px(4.),
            checked_opacity: 0.84,
            thumb_opacity: 0.78,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VitraTheme {
    pub surface: SurfaceStyle,
    pub selection: SelectionStyle,
}

impl Global for VitraTheme {}

impl VitraTheme {
    /// Read the current application theme, including changes made after startup.
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    pub fn apply(self, cx: &mut App) {
        if cx.try_global::<Self>() != Some(&self) {
            cx.set_global(self);
            cx.refresh_windows();
        }
    }

    pub fn glass_enabled(self) -> bool {
        self.surface == SurfaceStyle::Glass
    }
}
