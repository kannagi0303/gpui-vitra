//! D3D11 snapshot allocation and ordered glass submission.
use super::*;
use vitra_glass::{Backdrop, GlassPlan, Surface};
use windows::Win32::Graphics::Direct3D11::*;

impl From<u32> for BatchParams {
    fn from(start_index: u32) -> Self {
        Self {
            start_index,
            ..Default::default()
        }
    }
}

pub(super) struct Frame {
    pub(super) plan: GlassPlan,
    target_desc: std::cell::OnceCell<D3D11_TEXTURE2D_DESC>,
}

impl Frame {
    pub(super) fn new(quads: &[Quad]) -> Self {
        Self {
            plan: GlassPlan::new(quads),
            target_desc: Default::default(),
        }
    }
}

#[derive(Default)]
pub(super) struct Textures {
    scratch: Option<Snapshot>,
    player: Option<Snapshot>,
    title: Option<Snapshot>,
    popup: Option<Snapshot>,
}
struct Snapshot {
    texture: ID3D11Texture2D,
    srv: Option<ID3D11ShaderResourceView>,
    width: u32,
    height: u32,
}

impl D3D11Renderer {
    pub(super) fn draw_with_glass(
        &mut self,
        quads: &[Quad],
        range: std::ops::Range<usize>,
        frame: &Frame,
    ) -> Result<()> {
        let mut first = range.start;
        let start = frame
            .plan
            .surfaces
            .partition_point(|s| s.index < range.start);
        for surface in &frame.plan.surfaces[start..] {
            let index = surface.index;
            if index >= range.end {
                break;
            }
            self.draw_with_aura(quads, first..index)?;
            first = index + 1;
            // Sample at the surface's own draw position. For the player this
            // includes the queue below it, before its local Aura and controls.
            self.draw_glass(&quads[index], surface, frame)?;
        }
        self.draw_with_aura(quads, first..range.end)
    }

    fn draw_glass(&mut self, q: &Quad, surface: &Surface, frame: &Frame) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let ctx = &devices.device_context;
        let res = self.resources.as_mut().context("resources missing")?;
        let target = res.render_target.as_ref().context("target missing")?;
        let backdrop = surface.backdrop();
        let blur = backdrop != Backdrop::Scratch;
        let slot = match backdrop {
            Backdrop::Player => &mut res.glass.player,
            Backdrop::Popup => &mut res.glass.popup,
            Backdrop::Title => &mut res.glass.title,
            Backdrop::Scratch => &mut res.glass.scratch,
        };
        // SAFETY: all resources are owned by this renderer and immediate
        // context. Source box is clipped to the swap chain and destination
        // is at least that large. The SRV is unbound by draw_range_with_texture.
        let mut desc = *frame.target_desc.get_or_init(|| {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            unsafe { target.GetDesc(&mut desc) };
            desc
        });
        let clip = if blur {
            q.bounds
        } else {
            q.bounds.intersect(&q.content_mask.bounds)
        };
        let region = D3D11_BOX {
            left: clip.left().0.floor().max(0.) as u32,
            top: clip.top().0.floor().max(0.) as u32,
            right: (clip.right().0.ceil() as u32).min(desc.Width),
            bottom: (clip.bottom().0.ceil() as u32).min(desc.Height),
            front: 0,
            back: 1,
        };
        if region.right <= region.left || region.bottom <= region.top {
            return Ok(());
        }
        let width = region.right - region.left;
        let height = region.bottom - region.top;
        if slot.as_ref().is_none_or(|s| {
            if blur {
                (s.width, s.height) != (width, height)
            } else {
                s.width < width || s.height < height
            }
        }) {
            desc.Width = if blur {
                width
            } else {
                width.max(slot.as_ref().map_or(0, |s| s.width))
            };
            desc.Height = if blur {
                height
            } else {
                height.max(slot.as_ref().map_or(0, |s| s.height))
            };
            // glass_fragment samples LOD 0..5. Avoid generating smaller levels.
            desc.MipLevels = if blur {
                1 + width.max(height).ilog2().min(5)
            } else {
                1
            };
            desc.BindFlags = (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32;
            desc.MiscFlags = if blur {
                D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32
            } else {
                0
            };
            let mut output = None;
            let mut srv = None;
            unsafe {
                devices
                    .device
                    .CreateTexture2D(&desc, None, Some(&mut output))?;
            }
            let texture = output.context("glass texture missing")?;
            unsafe {
                devices
                    .device
                    .CreateShaderResourceView(&texture, None, Some(&mut srv))?;
            }
            *slot = Some(Snapshot {
                texture,
                srv,
                width: desc.Width,
                height: desc.Height,
            });
        }
        let snap = slot.as_ref().context("glass texture missing")?;
        if !surface.reuse_popup {
            unsafe {
                ctx.CopySubresourceRegion(&snap.texture, 0, 0, 0, 0, target, 0, Some(&region));
                if blur {
                    ctx.GenerateMips(snap.srv.as_ref().context("glass SRV missing")?)
                }
            }
        }
        self.pipelines.quad_pipeline.draw_range_with_texture(
            ctx,
            slice::from_ref(&snap.srv),
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params missing")?,
            slice::from_ref(&self.globals.sampler),
            BatchParams {
                start_index: surface.index as u32,
                _padding: [
                    surface.flags,
                    surface.radius.to_bits(),
                    surface.dpi.to_bits(),
                ],
            },
            1,
        )
    }
}
