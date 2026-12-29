// Modified for gpui-vitra: integrate ordered WGPU Glass and Aura draws.
mod effects;
#[path = "../../../upstream/gpui_renderer_wgpu/src/cosmic_text_system.rs"]
mod cosmic_text_system;
#[path = "../../../upstream/gpui_renderer_wgpu/src/wgpu_atlas.rs"]
mod wgpu_atlas;
#[path = "../../../upstream/gpui_renderer_wgpu/src/wgpu_context.rs"]
mod wgpu_context;
mod wgpu_renderer;

pub use cosmic_text_system::*;
pub use wgpu;
pub use wgpu_atlas::*;
pub use wgpu_context::*;
#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
pub use wgpu_renderer::WgpuHeadlessRenderer;
pub use wgpu_renderer::{GpuContext, WgpuRenderer, WgpuSurfaceConfig};
