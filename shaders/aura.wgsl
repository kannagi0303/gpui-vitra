// D3D11 b2, 22 aligned vec4 slots. Positions use top-left device pixels.
struct Aura {
    size_radius: vec4f,
    accent: vec4f,
    environment: vec4f,
    primary_a: vec4f,
    primary_b: vec4f,
    primary_c: vec4f,
    primary_spectrum_low: vec4f,
    primary_spectrum_high: vec4f,
    primary_pulse_1: vec4f,
    primary_pulse_2: vec4f,
    primary_pulse_3: vec4f,
    primary_pulse_4: vec4f,
    secondary_a: vec4f,
    secondary_b: vec4f,
    secondary_c: vec4f,
    secondary_spectrum_low: vec4f,
    secondary_spectrum_high: vec4f,
    secondary_pulse_1: vec4f,
    secondary_pulse_2: vec4f,
    secondary_pulse_3: vec4f,
    secondary_pulse_4: vec4f,
    surface: vec4f,
}
@group(0) @binding(2) var<uniform> aura: Aura;

fn square(x: f32) -> f32 { return x * x; }

const PI = 3.14159265358979323846;
const TAU = 6.28318530717958647692;

fn rounded_rect_sdf(coord: vec2f, half_size: vec2f, radius: f32) -> f32 {
    let inner = half_size - vec2f(radius);
    let q = abs(coord) - inner;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

fn hsv_to_rgb(hsv: vec3f) -> vec3f {
    let p = abs(fract(hsv.xxx + vec3f(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0);
    return hsv.z * mix(vec3f(1.0), saturate(p - 1.0), hsv.y);
}

fn boundary_wavefront(
    pulse: vec4f,
    coord: vec2f,
    half_size: vec2f,
    x_bias: f32
) -> vec2f {
    let strength = clamp(pulse.z, 0.0, 1.0);
    if (strength <= 0.001) {
        return vec2f(0.0);
    }

    let age = clamp(pulse.y, 0.0, 1.0);
    let air = clamp(pulse.w, 0.0, 1.0);
    let source_angle = TAU * pulse.x;
    let source_axis = vec2f(cos(source_angle), sin(source_angle));
    let source_extent = max(half_size - vec2f(4.0), vec2f(1.0));
    let source_scale = min(
        source_extent.x / max(abs(source_axis.x), 0.001),
        source_extent.y / max(abs(source_axis.y), 0.001)
    );
    var source = source_axis * source_scale;
    let slow_lateral_drift = sin(source_angle * 1.73) * 0.035;
    source.x = clamp(
        source.x + half_size.x * (x_bias + slow_lateral_drift),
        -source_extent.x,
        source_extent.x
    );
    let tangent = vec2f(-source_axis.y, source_axis.x);
    let inward = -source_axis;
    let delta = coord - source;
    let along_distance = abs(dot(delta, tangent));
    let inward_distance = max(dot(delta, inward), 0.0);
    let radius = mix(5.0, mix(94.0, 56.0, air), age);
    let width = mix(13.5, 6.5, air) * (0.82 + strength * 0.28);
    let distortion =
        1.0
        + sin(
            along_distance * 0.041 + source_angle * 1.7 + age * TAU
        ) * 0.10
        + sin(
            inward_distance * 0.057 - source_angle + age * TAU * 0.61
        ) * 0.045;
    let inward_scale = mix(0.72, 1.12, air);
    let metric = sqrt(
        square(along_distance * distortion)
        + square(inward_distance * inward_scale)
    );
    // A persistent lobe cycles only while its visibility is zero at the wrap.
    // Its identity, position and energy continue from the previous frame.
    let cycle_envelope = pow(max(0.0, sin(PI * age)), mix(1.15, 1.55, air));
    let crest = exp(-square((metric - radius) / width))
        * strength * cycle_envelope;
    let wake =
        (1.0 - smoothstep(radius - width * 1.7, radius + width * 0.30, metric))
        * exp(-inward_distance / mix(35.0, 19.0, air))
        * strength
        * cycle_envelope;
    return vec2f(wake, crest);
}

fn track_wave_field(
    pulse_1: vec4f,
    pulse_2: vec4f,
    pulse_3: vec4f,
    pulse_4: vec4f,
    coord: vec2f,
    half_size: vec2f
) -> vec2f {
    let field =
        boundary_wavefront(pulse_1, coord, half_size, -0.18)
        + boundary_wavefront(pulse_2, coord, half_size, 0.14)
        + boundary_wavefront(pulse_3, coord, half_size, -0.08)
        + boundary_wavefront(pulse_4, coord, half_size, 0.22);
    return clamp(field, vec2f(0.0), vec2f(1.35));
}

fn ambient_fluid_field(
    a: vec4f,
    b: vec4f,
    c: vec4f,
    low: vec4f,
    high: vec4f,
    normalized_point: vec2f,
    direction: f32
) -> f32 {
    let energy = clamp(a.w, 0.0, 1.0);
    let momentum = clamp(b.x, -1.0, 1.0);
    let low_current = clamp((low.x + low.y) * 0.5, 0.0, 1.0);
    let air_current = clamp((high.z + high.w) * 0.5, 0.0, 1.0);
    let phase = TAU * (a.x + c.y * 0.09);
    let center_1 = vec2f(
        -0.72 * direction + sin(phase) * 0.08,
        -0.58 + cos(phase * 0.73) * 0.10
    );
    let center_2 = vec2f(
        0.64 * direction + cos(phase * 0.61) * 0.11,
        0.64 + sin(phase * 0.87) * 0.08
    );
    let delta_1 = (normalized_point - center_1) / vec2f(0.78, 0.56);
    let delta_2 = (normalized_point - center_2) / vec2f(0.66, 0.62);
    let blob_1 = exp(-dot(delta_1, delta_1) * 1.65);
    let blob_2 = exp(-dot(delta_2, delta_2) * 1.85);
    let fold = 0.5 + 0.5 * sin(TAU * (
        normalized_point.x * 0.34
        - normalized_point.y * 0.27
        + direction * sin(phase) * 0.07
        + momentum * 0.04
    ));
    return clamp(
        (blob_1 + blob_2) * (0.055 + energy * 0.095)
        + blob_1 * low_current * 0.075
        + blob_2 * air_current * 0.060
        + fold * clamp(b.z, 0.0, 1.0) * 0.035,
        0.0,
        0.30
    );
}

fn analytic_track_color(a: vec4f, b: vec4f, c: vec4f, u: f32, dark_mode: f32) -> vec3f {
    let idle_window = aura.environment.w > 1.5;
    let hue = fract(
        c.y
        + u * (select(0.34, 0.92, idle_window))
        + sin(TAU * (2.0 * u + a.x)) * (0.030 + b.z * 0.025)
        + b.x * 0.015
    );
    let saturation = clamp(
        mix(0.88, 0.76, dark_mode) + c.z * 0.16 + c.x * 0.05,
        mix(0.88, 0.76, dark_mode),
        0.98
    );
    // Light mode gains definition from chroma, not from muddy low luminance.
    let value = mix(0.92, 1.0, dark_mode);
    let harmonic = hsv_to_rgb(vec3f(hue, saturation, value));
    return select(mix(aura.accent.xyz, harmonic, 0.74 + c.z * 0.18), harmonic, idle_window);
}

@fragment
fn aura_fragment(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let uv = (position.xy - aura.surface.xy) / aura.size_radius.xy;
    let v_uv = vec2f(uv.x, 1.0 - uv.y);
    let size = max(aura.size_radius.xy, vec2f(1.0));
    let half_size = size * 0.5;
    let radius = clamp(aura.size_radius.z, 1.0, min(half_size.x, half_size.y));
    let coord = (v_uv - 0.5) * size;
    let signed_distance = rounded_rect_sdf(coord, half_size, radius);
    let inside = 1.0 - smoothstep(-0.35, 0.85, signed_distance);
    if (inside <= 0.001) {
        return vec4f(0.0);
    }

    let edge_distance = max(-signed_distance, 0.0);
    let normalized_point = coord / max(half_size, vec2f(1.0));
    // Color drifts continuously across the material. It must not reuse a
    // nearest-edge perimeter coordinate because that coordinate has diagonal
    // medial-axis seams when extended through the panel interior.
    let color_coordinate = fract(
        0.50 + normalized_point.x * 0.18 + normalized_point.y * 0.13
    );
    let mix_progress = clamp(aura.environment.x, 0.0, 1.0);
    let window_ambient = clamp(aura.environment.w, 0.0, 1.0);
    let idle_window = aura.environment.w > 1.5;
    let dark_mode = clamp(aura.environment.z, 0.0, 1.0);
    let weight_a = cos(mix_progress * PI * 0.5);
    let weight_b = sin(mix_progress * PI * 0.5);
    let wave_a = track_wave_field(
        aura.primary_pulse_1,
        aura.primary_pulse_2,
        aura.primary_pulse_3,
        aura.primary_pulse_4,
        coord,
        half_size
    );
    let wave_b = track_wave_field(
        aura.secondary_pulse_1,
        aura.secondary_pulse_2,
        aura.secondary_pulse_3,
        aura.secondary_pulse_4,
        coord,
        half_size
    );
    let wave_amplitude_a = weight_a * wave_a;
    let wave_amplitude_b = weight_b * wave_b;
    let wave_wake = sqrt(
        wave_amplitude_a.x * wave_amplitude_a.x
        + wave_amplitude_b.x * wave_amplitude_b.x
    );
    let wave_crest = sqrt(
        wave_amplitude_a.y * wave_amplitude_a.y
        + wave_amplitude_b.y * wave_amplitude_b.y
    );
    let ambient_a = ambient_fluid_field(
        aura.primary_a,
        aura.primary_b,
        aura.primary_c,
        aura.primary_spectrum_low,
        aura.primary_spectrum_high,
        normalized_point,
        1.0
    );
    let ambient_b = ambient_fluid_field(
        aura.secondary_a,
        aura.secondary_b,
        aura.secondary_c,
        aura.secondary_spectrum_low,
        aura.secondary_spectrum_high,
        normalized_point,
        -1.0
    );
    let ambient_field = sqrt(
        square(weight_a * ambient_a) + square(weight_b * ambient_b)
    );
    let color_a = analytic_track_color(
        aura.primary_a, aura.primary_b, aura.primary_c, color_coordinate, aura.environment.z
    );
    let color_b = analytic_track_color(
        aura.secondary_a, aura.secondary_b, aura.secondary_c, color_coordinate, aura.environment.z
    );
    let color_weight_a = weight_a * (0.12 + ambient_a + wave_a.x + wave_a.y);
    let color_weight_b = weight_b * (0.12 + ambient_b + wave_b.x + wave_b.y);
    let color = (
        color_a * color_weight_a + color_b * color_weight_b
    ) / max(color_weight_a + color_weight_b, 0.001);

    let top_light = clamp(0.5 - normalized_point.y * 0.32, 0.0, 1.0);
    let neutral_outer_cut = exp(-square((edge_distance - 0.60) / 0.50));
    let neutral_inner_cut = exp(-square((edge_distance - 1.85) / 0.78));
    let neutral_alpha = inside * (
        neutral_outer_cut * 0.040
        + neutral_inner_cut * (0.052 + top_light * 0.042)
    ) * mix(1.0, 0.08, window_ambient);

    // The neutral frame owns the first pixels. Beyond that moat, wave age and
    // anisotropic distance decide the shape; there is no fixed rectangular
    // inner cutoff.
    let material_gate = smoothstep(1.65, 3.05, edge_distance);
    let motion_presence = mix(0.66, 1.0, aura.environment.y);
    let fluid_alpha = inside * material_gate * motion_presence * (
        ambient_field * 0.72 + wave_wake * 0.34
    ) * mix(1.48, 1.0, dark_mode) * mix(1.0, select(0.34, 0.90, idle_window), window_ambient);
    let crest_alpha = inside * material_gate * motion_presence * wave_crest * 0.46
        * mix(0.76, 1.0, dark_mode)
        * mix(1.0, select(0.20, 0.60, idle_window), window_ambient);

    let alpha = clamp(
        neutral_alpha + fluid_alpha + crest_alpha,
        0.0,
        0.86
    );
    let neutral_color = vec3f(mix(0.52, 0.76, top_light));
    let crest_color = mix(color, vec3f(1.0), mix(0.12, 0.34, dark_mode));
    let premultiplied = (
        neutral_color * neutral_alpha
        + color * fluid_alpha
        + crest_color * crest_alpha
    );

    return vec4f(premultiplied, alpha) * aura.surface.z;
}
