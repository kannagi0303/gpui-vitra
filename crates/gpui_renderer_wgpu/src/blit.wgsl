@group(0) @binding(0) var source_image: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

@fragment
fn resolve(@builtin(position) position: vec4f) -> @location(0) vec4f {
    return textureLoad(source_image, vec2i(position.xy), 0);
}

@fragment
fn downsample(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let size = max(textureDimensions(source_image) / 2u, vec2u(1));
    return textureSampleLevel(source_image, source_sampler, position.xy / vec2f(size), 0.0);
}
