// Shared lens calculation. Input geometry is in physical pixels, optical
// distances in logical pixels. The host supplies a clipped scene snapshot.
fn glass_height(t: f32) -> f32 {
    let x = 1.0 - t;
    return sqrt(sqrt(saturate(1.0 - x * x * x * x)));
}

fn glass_ring(t: f32, bezel: f32, limit: f32, thin: bool) -> vec2f {
    let thickness = bezel * select(1.95, 0.92, thin);
    let h = glass_height(t);
    let slope = (glass_height(min(t + 0.001, 1.0)) - h) * 1000.0 * thickness / bezel;
    let sin_t = slope * inverseSqrt(1.0 + slope * slope) / select(1.62, 1.5, thin);
    let bend = h * thickness * (slope - sin_t * inverseSqrt(1.0 - sin_t * sin_t));
    let x = 1.0 - t;
    let transmission = floor(255.0 - select(48.0, 30.0, thin) * x * x * x) / 255.0;
    return vec2f(limit * tanh(min(bend / limit, 8.0)), transmission);
}

fn ring_segment(t: f32, thin: bool) -> vec2f {
    if t < 0.05 { return vec2f(0, 0.05); }
    if thin {
        if t < 0.18 { return vec2f(0.05, 0.18); }
        if t < 0.40 { return vec2f(0.18, 0.40); }
        if t < 0.65 { return vec2f(0.40, 0.65); }
        return vec2f(0.65, 1);
    }
    if t < 0.15 { return vec2f(0.05, 0.15); }
    if t < 0.25 { return vec2f(0.15, 0.25); }
    if t < 0.36 { return vec2f(0.25, 0.36); }
    if t < 0.48 { return vec2f(0.36, 0.48); }
    if t < 0.66 { return vec2f(0.48, 0.66); }
    if t < 0.84 { return vec2f(0.66, 0.84); }
    return vec2f(0.84, 1);
}

fn glass_optics(t: f32, bezel: f32, limit: f32, thin: bool) -> vec2f {
    let ends = ring_segment(t, thin);
    return mix(glass_ring(ends.x, bezel, limit, thin), glass_ring(ends.y, bezel, limit, thin),
        saturate((t - ends.x) / (ends.y - ends.x)));
}

// Symmetric 7-tap weights sum to 32 along each axis.
fn frost_weight(offset: i32) -> f32 {
    switch abs(offset) {
        case 0: { return 10.0; }
        case 1: { return 7.0; }
        case 2: { return 3.0; }
        default: { return 1.0; }
    }
}

// A callable shader library. Each backend owns the quad and resource bindings.
// flags: material (low byte), left/right reflection bytes, light theme bit 24.
fn vitra_glass(
    image: texture_2d<f32>, linear_sampler: sampler, pos: vec2f,
    base: vec2f, size: vec2f, clip: vec2f, clipSize: vec2f, viewport: vec2f,
    flags: u32, corner: f32, dpi: f32, mouse: vec2f, opacity: f32,
) -> vec4f {
    let kind = flags & 255u;
    let day = (flags & (1u << 24u)) != 0u;
    // Custom desktop panes share the player snapshot and its mip chain.
    let custom = kind == 5u && (flags & (1u << 25u)) != 0u;
    let zoom = 1.0 + f32((flags >> 8u) & 31u) * 0.03;
    let bend = f32((flags >> 13u) & 31u) / 31.0;
    let frostPx = f32((flags >> 18u) & 63u);
    let extent = size / dpi;
    let span = min(extent.x, extent.y);
    let radius = min(select(corner, floor(corner), custom), span * 0.5);
    let p = (pos - base) / dpi - extent * 0.5;
    let v = abs(p) - extent * 0.5 + radius;
    let outside = max(v, vec2f(0.0));
    let depth = radius - length(outside) - min(0.0, max(v.x, v.y));
    let coverage = saturate(depth * dpi + 0.5);
    let field = kind == 10u || kind == 11u;
    let inset = kind == 3u;
    let thin = kind == 1u || inset || kind == 6u || kind == 7u || kind == 9u || field;
    let floating = kind == 5u || kind == 6u || kind == 9u;
    // Material sets the lens width. Only opposing edges limit its reach.
    var bezel: f32 = min(select(8.0, 5.0, thin), span * 0.5);
    if (custom) { bezel = min(span * 0.5, 2.0 + f32((flags >> 26u) & 15u) * 7.0); }
    if (kind == 6u) { bezel = min(2.0, bezel); }
    let crystal = day && (kind == 2u || kind == 4u || kind == 8u);
    if (crystal) { bezel = min(4.0, bezel); }
    // The clear center already contains the correct scene.
    if (coverage == 0 || (!floating && !field && !inset && depth >= bezel)) {
        discard;
    }
    // Past the corner arc the nearest straight edge supplies the normal.
    let edgeNormal = select(vec2f(0, sign(p.y)), vec2f(sign(p.x), 0), v.x > v.y);
    var normal: vec2f = select(edgeNormal, sign(p) * outside / max(length(outside), 0.0001), any(v > vec2f(0.0)));
    var ray: vec2f = vec2f(0, 1);
    if (kind == 9u) {
        // Flat pane with rolled horizontal edges, including the flush lower lip.
        let edge = extent.y * 0.5 - abs(p.y);
        normal = vec2f(0, sign(p.y));
        if (edge < 5.0) { ray = glass_optics(saturate(edge / 5.0), 5.0, 4.0, true); }
    } else if (depth < bezel) {
        let limit = select(select(span * 0.60, 4.0, thin || crystal), 1.5, kind == 6u);
        ray = glass_optics(depth / bezel, bezel, limit, thin);
    }
    let origin = max(vec2f(0.0), floor(select(max(base, clip), base, floating)));
    let end = min(viewport, ceil(select(min(base + size, clip + clipSize), base + size, floating)));
    let texSize = vec2f(textureDimensions(image, 0));
    var samplePos = pos - normal * ray.x * dpi;
    if (custom) {
        samplePos = base + size * 0.5 + (p / zoom - normal * ray.x * bend * 1.6) * dpi;
    }
    let uv = clamp(samplePos - origin, vec2f(0.5), max(vec2f(0.5), end - origin - 0.5)) / texSize;
    var lod: f32 = select(0.0, clamp(round(log2(10.0 * dpi)), 3.0, 5.0), floating);
    if (kind == 5u) {
        // Preserve the refracted outline of the scrolling rows while softening
        // their lettering under the player's sharp foreground.
        let frost = mix(1.5, 4.0, smoothstep(0.0, bezel, depth));
        lod = clamp(log2(frost * dpi), 0.0, 5.0);
    }
    if (custom) { lod = clamp(log2(max(1.0, frostPx * dpi)), 0.0, 5.0); }
    var glint: f32 = 0.0;
    if ((inset || field || kind == 9u) && depth < 1.6) {
        let cursorPos = mouse * (extent + 64.0) - 32.0;
        if (all(cursorPos > vec2f(-32.0)) && all(cursorPos < extent + 32.0)) {
            glint = 1.0 - smoothstep(0.0, 96.0, length(pos / dpi - base / dpi - cursorPos));
        }
    }
    if (inset) {
        // Fixed recessed tray. Sample only its backdrop, before any items.
        let hi = max(vec2f(0.5), end - origin - 0.5) / texSize;
        var haze: vec3f = textureSampleLevel(image, linear_sampler, uv, 0.0).rgb * 4.0;
        for (var i = 0; i < 4; i++) {
            let delta = vec2f(select(-1.0, 1.0, (i&1) != 0), select(-1.0, 1.0, (i&2) != 0));
            let tap = clamp(uv + delta * 2.0 * dpi / texSize, 0.5 / texSize, hi);
            haze += textureSampleLevel(image, linear_sampler, tap, 0.0).rgb;
        }
        let lip = 1.0 - smoothstep(0.0, 1.6, depth);
        let shadow = saturate(-normal.y) * (1.0 - smoothstep(0.0, bezel, depth));
        var tray: vec3f = haze * 0.125 * ray.y * (0.84 - 0.38 * shadow);
        tray += lip * (0.045 + 0.035 * abs(normal.x) + 0.095 * saturate(normal.y) + 0.08 * glint);
        if (day) { tray = mix(haze * 0.125 * ray.y, vec3f(0.86), 0.38) - 0.12 * shadow - lip * (0.13 - 0.08 * glint); }
        return vec4f(tray, coverage * opacity);
    }
    if (field) {
        // Match GPUI border_1 snapping (half toward zero).
        let stroke = max(1.0, ceil(dpi - 0.5));
        if (depth * dpi < stroke) {
            let facing = dot(normal, vec2f(-0.56, -0.83));
            let scene = textureSampleLevel(image, linear_sampler, uv, 0.0).rgb;
            let glintStrength = select(0.08, 0.16, kind == 11u);
            let shine = 0.19 + 0.048 * facing + glintStrength * glint;
            if (day && kind == 10u) {
                // Recessed lip: the upper wall is shaded, the lower one catches light.
                let lip = mix(scene, vec3f(0.34, 0.42, 0.52), 0.28 + 0.12 * facing);
                return vec4f(lip + glintStrength * glint, coverage * opacity);
            }
            if (day) { return vec4f(scene * ray.y * (0.74 + 0.05 * facing + glintStrength * glint), coverage * opacity); }
            return vec4f(mix(scene * ray.y, vec3f(1.0), shine), coverage * opacity);
        }
        // Gaussian approximation over the pre-text snapshot. Each axis uses
        // a 9 logical pixel radius at every DPI.
        let hi = max(vec2f(0.5), end - origin - 0.5) / texSize;
        var frost: vec3f = vec3f(0.0);
        for (var y = -3; y <= 3; y++) {
            let wy = frost_weight(y);
            for (var x = -3; x <= 3; x++) {
                let wx = frost_weight(x);
                let tap = uv + vec2f(f32(x), f32(y)) * 3.0 * dpi / texSize;
                frost += wx * wy * textureSampleLevel(image, linear_sampler, clamp(tap, 0.5 / texSize, hi), 0.0).rgb;
            }
        }
        // Dev's neutral background and field measured 27 and 18 in UNORM8.
        // Preserve the gap in shadows and the transmission ratio on bright waves.
        frost /= 1024.0;
        if (day && kind == 10u) {
            var ice: vec3f = mix(frost, vec3f(0.975, 0.988, 1.0), 0.64);
            let inner = max(depth - stroke / dpi, 0.0);
            let shadeTop = 1.0 - smoothstep(0.0, 3.5, inner);
            let bounce = 1.0 - smoothstep(0.0, 1.8, inner);
            ice -= vec3f(0.065, 0.055, 0.042) * saturate(-normal.y) * shadeTop;
            ice = mix(ice, vec3f(1.0), saturate(normal.y) * bounce * 0.92);
            return vec4f(ice, coverage * opacity);
        }
        var shade: vec3f = min(max(frost - 9.0 / 255.0, vec3f(0.0)), frost * (18.0 / 27.0));
        if (day) { shade = mix(frost, vec3f(1.0), 0.62); }
        return vec4f(shade * ray.y, coverage * opacity);
    }
    let backdrop = textureSampleLevel(image, linear_sampler, uv, lod);
    var color: vec3f = backdrop.rgb * ray.y;
    if (custom) {
        let cursorPos = mouse * (extent + 64.0) - 32.0;
        let light = 1.0 - smoothstep(0.0, 95.0, length(cursorPos - p - extent * 0.5));
        let edge = 1.0 - smoothstep(0.0, 1.7, depth);
        let optics = u32(round(fract(corner) * 65536.0));
        let angle = f32((optics >> 7u) & 31u) * 0.19634954;
        let strength = f32((optics >> 12u) & 15u) / 10.0;
        let shine = 0.09 + strength * 0.4 * saturate(dot(normal, vec2f(cos(angle),sin(angle)))) + 0.20 * light;
        let gray = dot(backdrop.rgb, vec3f(0.2126,0.7152,0.0722));
        let sat = f32(optics & 127u) * 0.02;
        let tinted = mix(vec3f(gray), backdrop.rgb, sat);
        return vec4f(mix(tinted, vec3f(1.0), edge * shine), coverage * opacity);
    }
    if (kind == 9u) {
        let top = pos.y / dpi - base.y / dpi;
        let bottom = extent.y - top;
        let sheen = 1.0 - smoothstep(0.0, extent.y * 0.65, top);
        let upperLip = saturate(1.3 - top);
        let lowerLip = 1.0 - smoothstep(0.0, 1.5, bottom);
        let tint = 0.44 + 0.06 * sheen;
        color = mix(color, vec3f(3.0 / 255.0), tint);
        color += 0.022 * sheen + 0.12 * lowerLip + 0.06 * upperLip;
        if (day) { color = mix(backdrop.rgb * ray.y, vec3f(1.0), tint) + 0.025 * sheen - 0.10 * lowerLip + 0.06 * upperLip; }
        color += 0.08 * glint * max(upperLip, lowerLip);
        return vec4f(color, coverage * opacity);
    }
    if (kind == 5u) {
        // Keep the wallpaper transmission and roll off bright covers and text.
        let peak = max(color.r, max(color.g, color.b));
        let transmission = 0.82 / (1.0 + 1.65 * max(peak - 0.11, 0.0));
        color = select(mix(vec3f(12, 12, 12) / 255.0, color, transmission), mix(color, vec3f(1.0), 0.64), day);
    }
    // Component already draws the popup outline. Leave only a directional
    // reflection on its inner edge instead of stacking a second button rim.
    if (kind == 6u) {
        let neutral = select(21.0 / 255.0, 0.98, day);
        color = mix(color, vec3f(neutral), 178.0 / 255.0);
        let edge = saturate(1.25 - depth * dpi);
        let facing = dot(normal, vec2f(-0.56, -0.83));
        color = mix(color, vec3f(1.0), edge * saturate(facing) * (select(0.10, 0.34, day)));
        if (day) { color *= 1.0 - 0.06 * edge * saturate(-facing); }
        return vec4f(color, coverage * opacity);
    }
    let strength = select(1.0, 1.14, kind == 1u);
    let d = max(0.0, depth) / strength;
    var intensity = 0.22 * saturate((3.0 - d) / 1.3);
    if d < 0.8 {
        intensity = mix(0.2, 1.0, d / 0.8);
    } else if d < 1.7 {
        intensity = mix(1.0, 0.22, (d - 0.8) / 0.9);
    }
    let lightDir = dot(normal, vec2f(-0.56, -0.83));
    let light = pow(abs(lightDir), 5.0) * (select(65.0, 105.0, lightDir > 0));
    let cursor = mouse * (extent + 64.0) - 32.0;
    let rimPoint = p + extent * 0.5 + normal * depth;
    var proximity: f32 = 0;
    if (all(cursor > vec2f(-32.0)) && all(cursor < extent + 32.0)) {
        proximity = saturate(1.0 - length(cursor - rimPoint) / 110.0) * 60.0;
    }
    let reflected = f32((flags >> select(16u, 8u, normal.x < 0)) & 255u) / 255.0;
    if (day) {
        // Reduce uniform lens darkening. Keep the contact shade inside the rim.
        if (crystal) { color = mix(backdrop.rgb, color, 0.20); }
        let lit = saturate(lightDir);
        let lower = saturate(-lightDir);
        let contact = lower * (1.0 - smoothstep(0.0, 2.5, d));
        let cool = vec3f(0.27, 0.36, 0.48);
        color = mix(color, cool, 0.13 * contact + intensity * (0.07 + 0.17 * lower));
        let gleam = 0.68 * lit + 0.14 * reflected * abs(normal.x) + proximity / 100.0;
        color = mix(color, vec3f(1.0), saturate(intensity * gleam));
    } else {
        color = mix(color, vec3f(0.84, 0.84, 0.84), reflected * abs(normal.x) * intensity * 0.12);
        color = mix(color, vec3f(1.0), intensity * (light + proximity + 9.0) * strength / 255.0);
    }
    return vec4f(color, coverage * opacity);
}
