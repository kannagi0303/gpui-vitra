//! Shared rules for splitting GPUI quad batches at glass and light effects.
use crate::{GlassPlan, Surface, aura};
use gpui::Quad;
use std::{iter::Peekable, ops::Range, slice};

impl GlassPlan {
    /// D3D11 can pre-draw opaque quads up to the first effect, never beyond it.
    pub fn opaque_prefix(&self, quads: &[Quad]) -> usize {
        quads[..self.first]
            .iter()
            .position(aura::is_aura)
            .unwrap_or(self.first)
    }

    /// WGPU and Metal skip the entire opaque prepass on ordered frames.
    pub fn ordered_effects<'a>(&'a self, quads: &'a [Quad]) -> Option<EffectCursor<'a>> {
        if self.surfaces.is_empty() && !quads.iter().any(aura::is_aura) {
            return None;
        }
        Some(EffectCursor {
            quads,
            surfaces: self.surfaces.iter().peekable(),
        })
    }
}

/// One cursor per scene. Pass the quad ranges in GPUI batch order.
pub struct EffectCursor<'a> {
    quads: &'a [Quad],
    surfaces: Peekable<slice::Iter<'a, Surface>>,
}

impl<'a> EffectCursor<'a> {
    /// A glass effect carries its surface. An Aura packet uses the quad alone.
    pub fn in_batch(
        &mut self,
        range: Range<usize>,
    ) -> impl Iterator<Item = (usize, &'a Quad, Option<&'a Surface>)> + '_ {
        range.filter_map(|index| {
            let surface = self.surfaces.next_if(|s| s.index == index);
            let quad = &self.quads[index];
            (surface.is_some() || aura::is_aura(quad)).then_some((index, quad, surface))
        })
    }
}
