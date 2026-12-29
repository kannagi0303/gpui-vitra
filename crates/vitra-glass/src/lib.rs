//! GPUI glass paint packets and ordered scene planning shared by Vitra renderers.
pub mod aura;
mod order;
pub use order::EffectCursor;
use gpui::{Bounds, Pixels, Quad, Window, fill, hsla};

#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Glass {
    Card = 1,
    Control,
    Inset,
    Play,
    Player,
    Popup,
    Panel,
    Primary,
    Title,
    Field,
    CardFrost,
}

const BRUSH: f32 = 0.296875;
const BORDER: f32 = 0.734375;
const LIGHT_BORDER: f32 = 0.75;
const LIGHT_FLAG: u32 = 1 << 24;
impl Glass {
    pub fn light_popover_color() -> gpui::Hsla {
        hsla(0.59375, 0.234375, 0.953125, 178. / 255.)
    }

    pub fn popover_color() -> gpui::Hsla {
        hsla(0.59375, 0.234375, 0.08984375, 178. / 255.)
    }

    pub fn paint(self, bounds: Bounds<Pixels>, radius: f32, window: &mut Window) {
        self.paint_themed(bounds, radius, window, false);
    }

    pub fn paint_themed(
        self,
        bounds: Bounds<Pixels>,
        radius: f32,
        window: &mut Window,
        light: bool,
    ) {
        // A borderless rectangular PaintQuad stays a single ordered command.
        // Rounded GPUI fills are otherwise split into strips before batching.
        let pos = window.mouse_position() - bounds.origin;
        let coord = |v: Pixels, extent: Pixels| {
            ((f32::from(v) + 32.) / (f32::from(extent) + 64.)).clamp(0., 1.)
        };
        let (color, border) = self.packet(
            [
                coord(pos.x, bounds.size.width),
                coord(pos.y, bounds.size.height),
            ],
            window.scale_factor(),
            radius,
            light,
        );
        let mut packet = fill(bounds, color);
        packet.border_color = border;
        window.paint_quad(packet);
    }
    pub fn packet(
        self,
        mouse: [f32; 2],
        dpi: f32,
        radius: f32,
        light: bool,
    ) -> (gpui::Hsla, gpui::Hsla) {
        (
            hsla(BRUSH, mouse[0], mouse[1], dpi / 16.),
            hsla(
                if light { LIGHT_BORDER } else { BORDER },
                self as u8 as f32 / 16.,
                radius / 256.,
                1.,
            ),
        )
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Content,
    Controls,
    Player,
    Popup,
}

/// A glass draw in scene order. Flags follow shaders/glass.wgsl:
/// material, left reflection, right reflection, then theme in successive bytes.
pub struct Surface {
    pub index: usize,
    layer: Layer,
    pub flags: u32,
    pub radius: f32,
    pub dpi: f32,
    pub reuse_popup: bool,
}

/// Separate snapshots keep nested popup and title draws from overwriting the player.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Backdrop {
    Scratch = 0,
    Player,
    Popup,
    Title,
}

impl Surface {
    pub fn backdrop(&self) -> Backdrop {
        match self.flags as u8 {
            k if k == Glass::Player as u8 => Backdrop::Player,
            k if k == Glass::Popup as u8 => Backdrop::Popup,
            k if k == Glass::Title as u8 => Backdrop::Title,
            _ => Backdrop::Scratch,
        }
    }

    /// Native GPUI popovers carry opacity in the fill. Vitra packets use the border.
    pub fn opacity(&self, fill: gpui::Hsla, border_alpha: f32) -> f32 {
        if self.backdrop() == Backdrop::Popup && fill.h != BRUSH {
            (fill.a * 255. / 178.).clamp(0., 1.)
        } else {
            border_alpha
        }
    }
}

pub struct GlassPlan {
    pub first: usize,
    pub surfaces: Vec<Surface>,
}

impl GlassPlan {
    pub fn new(quads: &[Quad]) -> Self {
        let mut surfaces = Vec::new();
        let mut controls = Vec::new();
        let mut dpi = 1.;
        let mut popup = None;
        let popover = Glass::popover_color();
        let day = Glass::light_popover_color();
        for (index, q) in quads.iter().enumerate() {
            let Some(color) = q.background.as_solid() else {
                continue;
            };
            let (kind, radius, layer) = if (q.border_color.h == BORDER
                || q.border_color.h == LIGHT_BORDER)
                && color.h == BRUSH
                && ((1.0..=11.0).contains(&(q.border_color.s * 16.)) || (12.0..13.0).contains(&(q.border_color.s * 16.)))
            {
                dpi = (color.a * 16. / q.border_color.a.max(0.00001)).clamp(0.25, 16.);
                // Slot 12 encodes zoom, bend, blur and bezel in a 20-bit fraction.
                // Preserve the existing player snapshot path on every backend.
                let slot = q.border_color.s * 16.;
                let custom = slot >= 12.;
                let kind = if custom { 5 } else { slot.round() as u32 };
                let layer = match kind {
                    1 | 7 | 9 => Layer::Content,
                    5 => Layer::Player,
                    6 => Layer::Popup,
                    _ => Layer::Controls,
                };
                if kind == Glass::Control as u32 || kind == Glass::Primary as u32 {
                    controls.push(index);
                }
                let flags = if q.border_color.h == LIGHT_BORDER {
                    LIGHT_FLAG
                } else {
                    0
                };
                let params = if custom {
                    let bits = ((slot - 12.) * 1_048_576.).round() as u32;
                    (1 << 25) | ((bits & 65535) << 8) | ((bits >> 16) << 26)
                } else { 0 };
                (kind | flags | params, q.border_color.l * 256., layer)
            } else if color.h == popover.h
                && color.s == popover.s
                && (color.l == popover.l || color.l == day.l)
            {
                let flags = if color.l == day.l { LIGHT_FLAG } else { 0 };
                // GPUI clears the radius on the rectangular interior. The
                // masked edge strips retain the radius used by its shadow ring.
                (
                    Glass::Popup as u32 | flags,
                    q.corner_radii.top_left.0 / dpi,
                    Layer::Popup,
                )
            } else {
                continue;
            };
            let reuse_popup = layer == Layer::Popup && popup == Some(q.bounds);
            if layer == Layer::Popup {
                popup = Some(q.bounds);
            }
            surfaces.push(Surface {
                index,
                layer,
                reuse_popup,
                flags: kind,
                radius,
                dpi,
            });
        }
        // GPUI can submit the interior before the rounded strips. Resolve the
        // radius once per popup snapshot, without scanning frames with no menus.
        if popup.is_some() {
            for group in surfaces.chunk_by_mut(|a, b| a.layer == Layer::Popup && b.reuse_popup) {
                if group.len() < 2 {
                    continue;
                }
                if let Some(radius) = group.iter().map(|s| s.radius).find(|r| *r != 0.0) {
                    for surface in group {
                        surface.radius = radius;
                    }
                }
            }
        }
        // Evaluate both directions from the same layout, never a recursive
        // framebuffer read. One byte of reflected light per horizontal edge.
        for surface in &mut surfaces {
            if surface.layer != Layer::Controls {
                continue;
            }
            let kind = surface.flags & 255;
            if kind != Glass::Control as u32 && kind != Glass::Primary as u32 {
                continue;
            }
            let rect = quads[surface.index].bounds;
            let mut left = 0u32;
            let mut right = 0u32;
            for &other in &controls {
                let peer = quads[other].bounds;
                if peer.top() >= rect.bottom() || peer.bottom() <= rect.top() {
                    continue;
                }
                let strength = |gap: f32| {
                    ((1. - gap / (24. * surface.dpi)).clamp(0., 1.).powi(2) * 255.) as u32
                };
                if peer.right() <= rect.left() {
                    left = left.max(strength(rect.left().0 - peer.right().0));
                }
                if peer.left() >= rect.right() {
                    right = right.max(strength(peer.left().0 - rect.right().0));
                }
            }
            surface.flags |= (left << 8) | (right << 16);
        }
        Self {
            first: surfaces.first().map_or(quads.len(), |s| s.index),
            surfaces,
        }
    }
}
