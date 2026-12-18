struct Lens {
    rect: vec4f,
    clip: vec4f,
    viewport_mouse: vec4f,
    flags: u32,
    radius: f32,
    dpi: f32,
    opacity: f32,
}
@group(0) @binding(0) var scene_image: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(0) @binding(3) var<uniform> lens: Lens;

@fragment
fn glass_fragment(@builtin(position) position: vec4f) -> @location(0) vec4f {
    return vitra_glass(scene_image, scene_sampler, position.xy,
        lens.rect.xy, lens.rect.zw, lens.clip.xy, lens.clip.zw,
        lens.viewport_mouse.xy, lens.flags, lens.radius, lens.dpi,
        lens.viewport_mouse.zw, lens.opacity);
}
