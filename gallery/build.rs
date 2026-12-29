// Both Cargo manifests consume the reference assets. No JS executes at build or run time.
use std::{env, fmt::Write, fs, path::PathBuf};

fn between<'a>(s: &'a str, left: &str, right: &str) -> &'a str {
    s.split_once(left)
        .unwrap_or_else(|| panic!("missing prototype marker: {left}"))
        .1
        .split_once(right)
        .unwrap_or_else(|| panic!("missing prototype delimiter: {right}"))
        .0
}
fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = if manifest.ends_with("web") || manifest.ends_with("native") {
        manifest.parent().unwrap()
    } else {
        &manifest
    };
    let reference = root.join("../prototypes");
    let read = |name: &str| {
        let path = reference.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        fs::read_to_string(path).unwrap().replace('\r', "")
    };
    let html = read("Vitra-motion.html");
    let locale = read("Vitra-locales.js");
    let mut out = String::new();
    let json = format!("{{{}}}", between(&locale, "const messages = {", "\n }"));
    let strings: std::collections::BTreeMap<String, [String; 3]> =
        serde_json::from_str(&json).unwrap();
    out.push_str("pub fn translated(s:&str,i:usize)->Option<&'static str>{let text=match s{\n");
    for (name, text) in strings {
        writeln!(out, "{name:?}=>{text:?},").unwrap();
    }
    out.push_str("_=>return None};Some(text[i])}\n");
    let colors = between(&html, "const colors=[", "]")
        .replace("'#", "0x")
        .replace('\'', "");
    writeln!(out, "pub const COLORS:[u32;5]=[{colors}];").unwrap();
    for (name, marker, count) in [
        ("DURATIONS", "const duration=[", 9),
        ("OPEN_MS", "const duration=(out?225:[", 2),
        ("BAR_HEIGHTS", "const x=40+i*148,h=[", 5),
        ("MARK", "height:'+[", 5),
    ] {
        let values = between(&html, marker, "]");
        writeln!(out, "pub const {name}:[u16;{count}]=[{values}];").unwrap();
    }
    reveal_spec(
        &mut out,
        between(&html, "function reveal(", "function syncSurface("),
    );
    // Parse only the two literal Web Animations keyframe lists. Array lengths
    // also check the expected number of effects and keyframes at build time.
    let lists = between(&html, "const frames=[", "][k]");
    out.push_str("pub const OPEN_KEYS:[[[f32;6];4];2]=[");
    for line in lists.lines().map(str::trim).filter(|s| s.starts_with('[')) {
        out.push('[');
        for (index, frame) in line.split('{').skip(1).enumerate() {
            let read = |prefix: &str, stop: &str, fallback: f32| {
                if frame.contains(prefix) {
                    between(frame, prefix, stop)
                        .parse::<f32>()
                        .expect("numeric opening key")
                } else {
                    fallback
                }
            };
            let t = read("offset:", ",", if index == 0 { 0. } else { 1. });
            let travel = read("travel(", ",", 0.);
            let (sx, sy) = if frame.contains("scale(") {
                let mut args = between(frame, "scale(", ")")
                    .split(',')
                    .map(|v| v.parse::<f32>().unwrap());
                let x = args.next().unwrap();
                (x, args.next().unwrap_or(x))
            } else {
                assert!(frame.contains("'none'"));
                (1., 1.)
            };
            let key = [
                t,
                travel,
                sx,
                sy,
                read("rotateY(", "deg", 0.),
                read("rotateZ(", "deg", 0.),
            ];
            writeln!(out, "{key:?},").unwrap();
        }
        out.push_str("],");
    }
    out.push_str("];\n");
    let easing = between(&html, "easing:out?'ease-in':'cubic-bezier(", ")")
        .split(',')
        .map(|n| n.parse::<f32>().unwrap())
        .collect::<Vec<_>>();
    writeln!(out, "pub const OPEN_EASING:[f32;4]={easing:?};").unwrap();
    let paths = between(&html, "const paths={", "}");
    out.push_str("pub fn icon(name:&str)->&'static [u8]{match name{\n");
    for pair in paths.split("',") {
        let (name, path) = pair.split_once(":'").unwrap();
        let body = format!("<path d='{}'/>", path.trim_end_matches('\''));
        svg(&mut out, name, &body);
    }
    for (name, sound) in [
        ("speaker", "M15 9a4.5 4.5 0 0 1 0 6M18 6a9 9 0 0 1 0 12"),
        ("muted", "M15 9l6 6m0-6-6 6"),
    ] {
        let body = format!("<path d='M3 9h3l5-4v14l-5-4H3Z{sound}'/>");
        svg(&mut out, name, &body);
    }
    svg(
        &mut out,
        "settings",
        between(
            &html,
            "aria-controls=\"materialsPanel\"><svg viewBox=\"0 0 24 24\">",
            "</svg>",
        ),
    );

    out.push_str("_=>unreachable!()}}\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("vitra.rs"),
        out,
    )
    .unwrap();
}

// Shared by the native and WebGPU reveal clocks. Keep the literal values from the
// reference in one place. A changed expression must be reconciled at build time.
fn reveal_spec(out: &mut String, reveal: &str) {
    let tints = between(reveal, "const tint=[", ",'url(#spectrum)'")
        .replace("'#", "0x")
        .replace('\'', "");
    let widths = between(reveal, "'stroke-width':Math.max(3,[", "][kind]");
    writeln!(out, "pub const TINTS:[u32;7]=[{tints}];").unwrap();
    writeln!(out, "pub const GLOW_WIDTHS:[u16;8]=[{widths}];").unwrap();
    let line_alpha = u8::from_str_radix(between(reveal, "tint:'#ffffff", "'"), 16).unwrap();
    writeln!(out, "pub const LINE_ALPHA:f64={line_alpha}./255.;").unwrap();
    for (name, start, stop) in [
        ("SEED_RANGE", "const seed=Math.random()*", "*vary"),
        ("REGION_SCALE", "[kind]*(full?1:", ")"),
        ("CASCADE_MS", "(regions.length-1)*", ":"),
        ("RIPPLE_MS", "playback==='Ripple'?", ":"),
        ("DELAY_VARIATION", "b.delay=spread*(f+", "*drift"),
        ("CENTER_VARIATION", "b.centerX=full?ox:w*(.5+", "*vary"),
        ("EASE_VARIATION", "const eased=t+", "*b.energy"),
        ("SPECTRUM_HEIGHT", "y1:0,y2:", ",spreadMethod"),
        ("SPECTRUM_SPEED", "elapsed/s*", "+')'"),
        ("GLOW_OPACITY", "[kind]*size),opacity:", "}"),
        ("AURORA_LINE", "'stroke-width':kind===7?", ":"),
        ("FRONT_LINE", "'stroke-width':kind===7?3:", "}"),
    ] {
        let value = between(reveal, start, stop)
            .parse::<f64>()
            .unwrap_or_else(|_| panic!("expected numeric reveal parameter: {name}"));
        writeln!(out, "pub const {name}:f64={value:?};").unwrap();
    }
}

fn svg(out: &mut String, name: &str, body: &str) {
    let data = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' width='24' height='24' fill='none' stroke='white' stroke-width='1.7' stroke-linecap='round' stroke-linejoin='round'>{body}</svg>"
    );
    writeln!(out, "{name:?}=>b{data:?},").unwrap();
}
