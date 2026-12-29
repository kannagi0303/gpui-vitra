//! Shared controls and effects for desktop and the WebGPU Gallery.
pub use gpui;
pub use gpui_base as base;
pub mod extensions;
pub mod motion;
// A downstream crate can alias Vitra as gpui for macros emitting ::gpui paths.
pub use gpui::*;
#[cfg(any(windows, target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
pub use gpui_component as component;
pub use vitra_glass::{Glass, aura::AuraLayer};

#[cfg(any(windows, target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
pub mod controls;
#[cfg(any(windows, target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
mod effects;
#[cfg(any(windows, target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
pub mod theme;
#[cfg(any(windows, target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
pub use effects::{AuraLight, glass};

pub mod prelude {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    pub use crate::Vitra;
    pub use crate::{AuraLayer, Glass};
    #[cfg(any(windows, target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
    pub use crate::{
        AuraLight,
        controls::{Checkbox, Toggle},
        glass,
        theme::{Palette, SurfaceStyle, VitraTheme},
    };
    pub use gpui::{
        self, App, AppContext, Context, IntoElement, Render, Window, div, prelude::*, px, rgb, rgba,
    };
    #[cfg(any(windows, target_os = "linux", target_os = "macos", target_arch = "wasm32"))]
    pub use gpui_component::{
        Root,
        button::{Button, ButtonVariants},
    };
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub struct Vitra;

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
impl Vitra {
    /// Use the Vitra platform for window creation, with the standard component assets.
    pub fn run(start: impl FnOnce(&mut gpui::App) + 'static) -> Result<(), String> {
        #[cfg(windows)]
        let platform =
            gpui_platform_windows::WindowsPlatform::new(false).map_err(|err| err.to_string())?;
        #[cfg(windows)]
        let platform = std::rc::Rc::new(platform);
        #[cfg(target_os = "linux")]
        let platform = gpui_platform_linux::current_platform(false);
        #[cfg(target_os = "macos")]
        let platform = std::rc::Rc::new(gpui_platform_macos::MacPlatform::new(false));
        gpui::Application::with_platform(platform)
            .with_assets(gpui_kit_assets::AllAssets)
            .run(move |cx| {
                gpui_component::init(cx);
                theme::VitraTheme::default().apply(cx);
                start(cx);
            });
        Ok(())
    }
}
