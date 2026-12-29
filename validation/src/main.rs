//! Render deterministic scenes through GPUI's native batch loop without a window.
mod frames;
mod overlap;
use frames::Frames;
use gpui::{
    BorderStyle, Bounds, ContentMask, DevicePixels, Hsla, PlatformHeadlessRenderer, Quad, Scene,
    hsla, point, size,
};
#[cfg(target_os = "macos")]
use gpui_platform_apple::metal_renderer::MetalHeadlessRenderer as Renderer;
#[cfg(not(target_os = "macos"))]
use gpui_renderer_wgpu::WgpuHeadlessRenderer as Renderer;
use image::RgbaImage;
use vitra_glass::{
    Glass,
    aura::{AuraLayer, ambient_uniforms},
};
const W: u32 = 640;
const H: u32 = 360;

fn quad(x: f32, y: f32, w: f32, h: f32, fill: Hsla, border: Hsla) -> Quad {
    let bounds = Bounds {
        origin: point(x.into(), y.into()),
        size: size(w.into(), h.into()),
    };
    Quad {
        order: 0,
        border_style: BorderStyle::Solid,
        bounds,
        content_mask: ContentMask { bounds },
        background: fill.into(),
        border_color: border,
        corner_radii: Default::default(),
        border_widths: Default::default(),
    }
}

fn render(
    renderer: &mut Renderer,
    name: &str,
    light: bool,
    glass: bool,
    time: Option<f32>,
) -> RgbaImage {
    let mut scene = Scene::default();
    for i in 0..32 {
        let color = hsla(i as f32 / 32., 0.65, if light { 0.72 } else { 0.24 }, 1.);
        scene.insert_primitive(quad(i as f32 * 20., 0., 20., H as f32, color, color));
    }
    let aura = AuraLayer::default();
    if let Some(t) = time {
        let (c, b) = aura.packet(ambient_uniforms(t, W as f32, H as f32, !light));
        scene.insert_primitive(quad(0., 0., W as f32, H as f32, c, b));
    }
    if glass {
        for (i, material) in [
            Glass::Player,
            Glass::Field,
            Glass::Control,
            Glass::Primary,
            Glass::Popup,
            Glass::Title,
        ]
        .into_iter()
        .enumerate()
        {
            let (c, b) = material.packet([0.5, 0.5], 1., 16., light);
            let mut q = quad(
                24. + (i % 2) as f32 * 304.,
                20. + (i / 2) as f32 * 112.,
                288.,
                96.,
                c,
                b,
            );
            if i == 1 {
                q.content_mask.bounds.size.width = 240_f32.into();
            }
            scene.insert_primitive(q);
        }
    }
    // Foreground must remain untouched by earlier glass.
    scene.insert_primitive(quad(80., 48., 140., 32., gpui::red(), gpui::red()));
    scene.finish();
    let image = renderer
        .render_scene_to_image(&scene, size(DevicePixels(W as i32), DevicePixels(H as i32)))
        .unwrap();
    let [r, g, b, a] = image.get_pixel(100, 64).0;
    assert!(
        r > 250 && g < 5 && b < 5 && a == 255,
        "foreground order: {name}, RGBA={r},{g},{b},{a}"
    );
    image
}

fn changed(a: &RgbaImage, b: &RgbaImage) -> usize {
    a.pixels()
        .zip(b.pixels())
        .filter(|(x, y)| x.0.iter().zip(y.0).any(|(l, r)| l.abs_diff(r) > 2))
        .count()
}
fn main() {
    let mut frames = Frames::from_args();
    let mut renderer = Renderer::new().unwrap();
    let base = render(&mut renderer, "base", false, false, None);
    let glass = render(&mut renderer, "glass", false, true, None);
    let aura = render(&mut renderer, "aura", false, false, Some(0.));
    let later = render(&mut renderer, "aura-later", false, false, Some(17.25));
    let both = render(&mut renderer, "combined", false, true, Some(0.));
    let light = render(&mut renderer, "light", true, true, Some(0.));
    let reset = render(&mut renderer, "reset", false, false, None);
    let near = [0.5, 0.125];
    let under = overlap::render(&mut renderer, near, false);
    let lens = overlap::render(&mut renderer, near, true);
    let far = overlap::render(&mut renderer, [0., 1.], true);
    for (name, image) in [
        ("base", &base),
        ("glass", &glass),
        ("aura", &aura),
        ("aura-later", &later),
        ("combined", &both),
        ("light", &light),
        ("reset", &reset),
        ("underlay", &under),
        ("lens-near", &lens),
        ("lens-far", &far),
    ] {
        frames.check(name, image);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let restored = overlap::snapshot(&mut renderer);
        frames.check("flat-snapshot", &restored);
        assert_eq!(
            restored.get_pixel(100, 100).0,
            [255, 0, 0, 255],
            "snapshot restore"
        );
        assert_eq!(
            restored.get_pixel(500, 100).0,
            [0, 0, 255, 255],
            "snapshot clip"
        );
    }
    for (name, a, b) in [
        ("glass", &base, &glass),
        ("aura", &base, &aura),
        ("motion", &aura, &later),
        ("overlay", &aura, &both),
        ("underlay", &glass, &both),
    ] {
        let count = changed(a, b);
        println!("{name}: {count} changed pixels");
        assert!(count > 1000, "missing {name}");
    }
    for (x, y) in [(4, 4), (590, 60), (318, 186)] {
        assert_eq!(base.get_pixel(x, y), glass.get_pixel(x, y), "clip {x},{y}");
    }
    assert!(base == reset, "stale effect");
    assert_eq!(
        lens.get_pixel(221, 97),
        under.get_pixel(221, 97),
        "rounded corner"
    );
    assert_eq!(lens.get_pixel(393, 195).0, [255, 0, 0, 255], "foreground");
    assert!(
        lens.get_pixel(222, 192)[1] > 180 && under.get_pixel(222, 192)[1] < 150,
        "rim: {:?}, under: {:?}, near: {:?}, far: {:?}",
        lens.get_pixel(222, 192),
        under.get_pixel(222, 192),
        lens.get_pixel(380, 96),
        far.get_pixel(380, 96)
    );
    for (x, a, b) in [(286, &lens, &under), (308, &under, &lens)] {
        assert!(
            a.get_pixel(x, 192)[1] > 230 && b.get_pixel(x, 192)[1] < 200,
            "lens displacement at {x}: {:?} vs {:?}",
            a.get_pixel(x, 192),
            b.get_pixel(x, 192)
        );
    }
    assert!(
        (0..3).any(|c| lens.get_pixel(380, 96)[c].saturating_sub(far.get_pixel(380, 96)[c]) > 8),
        "missing pointer highlight: {:?} vs {:?}",
        lens.get_pixel(380, 96),
        far.get_pixel(380, 96)
    );
    frames.finish();
}
