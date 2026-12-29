//! A second pane must refract the first pane's contents but leave its own foreground sharp.
use super::{H, Renderer, W, quad};
use gpui::{DevicePixels, PlatformHeadlessRenderer, Scene, hsla, size};
use vitra_glass::Glass;

pub(super) fn render(
    renderer: &mut Renderer,
    pointer: [f32; 2],
    with_lens: bool,
) -> image::RgbaImage {
    let mut scene = Scene::default();
    for i in 0..32 {
        let color = hsla(i as f32 / 32., 0.65, 0.24, 1.);
        scene.insert_primitive(quad(i as f32 * 20., 0., 20., H as f32, color, color));
    }

    let (fill, border) = Glass::Player.packet([0.5, 0.5], 1., 24., false);
    scene.insert_primitive(quad(72., 40., 352., 208., fill, border));
    let green = hsla(1. / 3., 1., 0.5, 1.);
    scene.insert_primitive(quad(300., 154., 16., 72., green, green));

    if with_lens {
        // Same wire format as Gallery's optics::pane. Use 1.30x zoom, full bend,
        // no frost, a 16 px bezel and neutral saturation. Isolate the pointer glint.
        let (fill, mut border) = Glass::Player.packet(pointer, 1., 32., false);
        let params = 10u32 | (31 << 5) | (2 << 16);
        border.s = (12. + params as f32 / 1_048_576.) / 16.;
        border.l = (32. + 50. / 65_536.) / 256.;
        scene.insert_primitive(quad(220., 96., 320., 192., fill, border));
    }

    // At 1.30x the green marker moves from x=308 to x=286 around center x=380.
    // This later red marker must stay in its original position in both images.
    scene.insert_primitive(quad(392., 180., 32., 24., gpui::red(), gpui::red()));
    scene.finish();
    renderer
        .render_scene_to_image(&scene, size(DevicePixels(W as i32), DevicePixels(H as i32)))
        .expect("render overlapping glass panes")
}

/// The Gallery can capture the current scene even with all glass turned off.
/// Capture red, draw blue, then restore the left half from the Gallery history.
#[cfg(not(target_os = "macos"))]
pub(super) fn snapshot(renderer: &mut Renderer) -> image::RgbaImage {
    let mut scene = Scene::default();
    let capture = vitra_glass::aura::AuraLayer::default();
    let restore = vitra_glass::aura::AuraLayer::default();
    let pass = |slot: &vitra_glass::aura::AuraLayer, mode: f32, width: f32| {
        let mut data = [0; 336];
        data[8..12].copy_from_slice(&(-100.0 - mode).to_le_bytes());
        data[12..16].copy_from_slice(&1f32.to_le_bytes());
        let (fill, border) = slot.packet(data);
        quad(0., 0., width, H as f32, fill, border)
    };
    let blue = hsla(2. / 3., 1., 0.5, 1.);
    scene.insert_primitive(quad(0., 0., W as f32, H as f32, gpui::red(), gpui::red()));
    scene.insert_primitive(pass(&capture, 4., W as f32));
    scene.insert_primitive(quad(0., 0., W as f32, H as f32, blue, blue));
    scene.insert_primitive(pass(&restore, 6., W as f32 / 2.));
    scene.finish();
    renderer
        .render_scene_to_image(&scene, size(DevicePixels(W as i32), DevicePixels(H as i32)))
        .expect("capture and restore a flat scene")
}
