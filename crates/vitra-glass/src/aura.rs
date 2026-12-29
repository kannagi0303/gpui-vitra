use gpui::{Bounds, Pixels, Quad, Window, fill, hsla};
use std::sync::{Arc, atomic::Ordering};
use std::{
    collections::BTreeMap,
    sync::{Mutex, atomic::AtomicU32},
};

const BRUSH: f32 = 0.296875;
const BORDER: f32 = 0.734375;
const AURA: f32 = 0.953125;
const ID_SCALE: f32 = 16777216.;
pub type Uniforms = [u8; 336];
static LAYERS: Mutex<BTreeMap<u32, Uniforms>> = Mutex::new(BTreeMap::new());

/// One persistent slot per window and layer. Never share a slot between
/// player and window draws, even if both use the same music snapshot.
#[derive(Clone)]
pub struct AuraLayer(Arc<Slot>);
struct Slot(u32);
impl Drop for Slot {
    fn drop(&mut self) {
        LAYERS.lock().unwrap().remove(&self.0);
    }
}

impl Default for AuraLayer {
    fn default() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let mut slots = LAYERS.lock().unwrap();
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed) & 0xffffff;
            if let std::collections::btree_map::Entry::Vacant(entry) = slots.entry(id) {
                entry.insert([0; 336]);
                return Self(Arc::new(Slot(id)));
            }
        }
    }
}

impl AuraLayer {
    pub fn paint(&self, bounds: Bounds<Pixels>, uniforms: Uniforms, window: &mut Window) {
        let (color, border) = self.packet(uniforms);
        let mut packet = fill(bounds, color);
        packet.border_color = border;
        window.paint_quad(packet);
    }

    pub fn packet(&self, uniforms: Uniforms) -> (gpui::Hsla, gpui::Hsla) {
        let id = self.0.0;
        LAYERS.lock().unwrap().insert(id, uniforms);
        // Fractional alpha keeps this draw out of the opaque prepass.
        (
            hsla(BRUSH, AURA, id as f32 / ID_SCALE, 0.5),
            hsla(BORDER, AURA, 0., 1.),
        )
    }
}

pub fn is_aura(quad: &Quad) -> bool {
    aura_color(quad).is_some()
}

fn aura_color(quad: &Quad) -> Option<gpui::Hsla> {
    if quad.border_color.h != BORDER || quad.border_color.s != AURA {
        return None;
    }
    quad.background
        .as_solid()
        .filter(|c| c.h == BRUSH && c.s == AURA)
}

/// Desktop compositor passes use the third float of the Aura uniform block.
pub struct GalleryPass {
    pub slot: usize,
    pub capture: bool,
}

impl GalleryPass {
    pub fn decode(bytes: &[u8; 352]) -> Option<Self> {
        Self::from_mode(&bytes[8..12])
    }

    fn from_mode(bytes: &[u8]) -> Option<Self> {
        let mode = -f32::from_le_bytes(bytes.try_into().unwrap());
        if !(101.0..=108.0).contains(&mode) {
            return None;
        }
        let pass = mode as u32 - 100;
        Some(Self {
            slot: match pass {
                4 | 6 => 1,
                5 | 7 => 2,
                _ => 0,
            },
            capture: matches!(pass, 2 | 4 | 5),
        })
    }
}

fn layer_id(color: &gpui::Hsla) -> u32 {
    (color.l * ID_SCALE).round() as u32
}

/// Inspect only the mode for WGPU target selection. Resolve the full packet at draw time.
pub fn is_gallery(quad: &Quad) -> bool {
    let Some(color) = aura_color(quad) else {
        return false;
    };
    let id = layer_id(&color);
    LAYERS
        .lock()
        .unwrap()
        .get(&id)
        .is_some_and(|bytes| GalleryPass::from_mode(&bytes[8..12]).is_some())
}

/// Resolve a live slot at the snapped device-pixel origin, preserving GPUI opacity.
pub fn resolve(quad: &Quad) -> Option<[u8; 352]> {
    let color = quad.background.as_solid()?;
    let id = layer_id(&color);
    let data = LAYERS.lock().unwrap().get(&id).copied()?;
    let mut bytes = [0u8; 352];
    bytes[..336].copy_from_slice(&data);
    let bounds = quad.bounds;
    // Match GPUI's snapped device-pixel bounds, including a clipped viewport.
    bytes[..4].copy_from_slice(&bounds.size.width.0.to_le_bytes());
    bytes[4..8].copy_from_slice(&bounds.size.height.0.to_le_bytes());
    bytes[336..340].copy_from_slice(&bounds.origin.x.0.to_le_bytes());
    bytes[340..344].copy_from_slice(&bounds.origin.y.0.to_le_bytes());
    bytes[344..348].copy_from_slice(&(color.a * 2.).to_le_bytes());
    Some(bytes)
}
// ABI of shaders/aura.wgsl: size, accent, environment, then two tracks of 9 vec4 each.
// The renderer appends one vec4 for origin and opacity after snapping the quad.
pub fn ambient_uniforms(t: f32, width: f32, height: f32, dark: bool) -> [u8; 336] {
    let mut groups = [[0.0_f32; 4]; 21];
    groups[0] = [width, height, 1., 0.];
    groups[1] = [0.16, 0.65, 1., 0.];
    groups[2] = [0., 1., f32::from(dark), 2.];
    let drift = (t * std::f32::consts::TAU / 83.).sin();
    groups[3] = [0.5 + 0.45 * drift, 0., 0., 0.5 + 0.12 * drift];
    groups[5] = [0., (0.58 + t / 180.).fract(), 0.7, 0.];
    groups[6..8].fill([0.45; 4]);
    for (i, pulse) in groups[8..12].iter_mut().enumerate() {
        let air = i >= 2;
        let direction = if i % 2 == 0 { 1. } else { -1. };
        *pulse = [
            (0.07 + i as f32 * 0.25 + direction * t / 150.).rem_euclid(1.),
            (i as f32 * 0.23 + t / if air { 14. } else { 21. }).fract(),
            0.65,
            f32::from(air),
        ];
    }
    groups.copy_within(3..12, 12);
    let mut bytes = [0; 336];
    for (dst, value) in bytes.chunks_exact_mut(4).zip(groups.into_iter().flatten()) {
        dst.copy_from_slice(&value.to_le_bytes());
    }
    bytes
}
