//! Vitra surface policy and GPUI Component palette.
pub mod metrics;
mod palette;
use gpui::{App, Global, Pixels, px};
use gpui_component::{Theme, ThemeMode};
pub use palette::Palette;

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
        if cx
            .try_global::<Self>()
            .is_none_or(|old| old.surface != self.surface)
        {
            self.apply_with(Theme::global(cx).mode, Palette::current(cx), cx);
        } else if Self::current(cx) != self {
            cx.set_global(self);
            cx.refresh_windows();
        }
    }

    /// Install the mode, material and palette together on startup or preference changes.
    pub fn apply_with(self, mode: ThemeMode, palette: Palette, cx: &mut App) {
        // Reload even for same-mode switches so Flat recovers the registered
        // component colors for properties that only Glass overrides.
        Theme::change(mode, None, cx);
        cx.set_global(self);
        cx.set_global(palette);
        Theme::update(cx, |theme| palette.configure(theme, self.glass_enabled()));
    }

    pub fn glass_enabled(self) -> bool {
        self.surface == SurfaceStyle::Glass
    }
}
