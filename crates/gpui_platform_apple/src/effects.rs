//! Vitra effects for GPUI's native Metal render pass.
use super::*;
use gpui::Quad;
use objc2_metal::{
    MTLBlitCommandEncoder, MTLOrigin, MTLSamplerDescriptor, MTLSamplerMinMagFilter,
    MTLSamplerMipFilter, MTLSamplerState, MTLScissorRect, MTLSize,
};
use vitra_glass::{Surface, aura};

type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
type Encoder = Retained<ProtocolObject<dyn MTLRenderCommandEncoder>>;
pub(super) struct Effects {
    glass: Retained<ProtocolObject<dyn MTLRenderPipelineState>>,
    aura: Retained<ProtocolObject<dyn MTLRenderPipelineState>>,
    sampler: Retained<ProtocolObject<dyn MTLSamplerState>>,
    overlay_depth: Retained<ProtocolObject<dyn MTLDepthStencilState>>,
    snapshots: [Option<Texture>; 4],
}

fn region(
    bounds: Bounds<ScaledPixels>,
    target: &ProtocolObject<dyn MTLTexture>,
) -> Option<MTLScissorRect> {
    let x = bounds.left().0.floor() as usize;
    let y = bounds.top().0.floor() as usize;
    let right = (bounds.right().0.ceil() as usize).min(target.width());
    let bottom = (bounds.bottom().0.ceil() as usize).min(target.height());
    (right > x && bottom > y).then(|| MTLScissorRect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}

fn rect(b: Bounds<ScaledPixels>) -> [f32; 4] {
    [b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0]
}

impl Effects {
    pub(super) fn new(
        device: &ProtocolObject<dyn MTLDevice>,
        library: &ProtocolObject<dyn MTLLibrary>,
    ) -> Result<Self> {
        let pipeline = |entry| {
            build_pipeline_state(
                device,
                library,
                entry,
                "fullscreen",
                entry,
                MTLPixelFormat::BGRA8Unorm,
                true,
            )
        };
        // Effect triangles sit at z=0. Metal requires a real state even
        // when painter order alone determines visibility.
        let depth = MTLDepthStencilDescriptor::new();
        depth.setDepthCompareFunction(MTLCompareFunction::Always);
        depth.setDepthWriteEnabled(false);
        let desc = MTLSamplerDescriptor::new();
        desc.setMinFilter(MTLSamplerMinMagFilter::Linear);
        desc.setMagFilter(MTLSamplerMinMagFilter::Linear);
        desc.setMipFilter(MTLSamplerMipFilter::Linear);
        Ok(Self {
            glass: pipeline("glass_fragment")?,
            aura: pipeline("aura_fragment")?,
            sampler: device
                .newSamplerStateWithDescriptor(&desc)
                .context("Vitra sampler")?,
            overlay_depth: device
                .newDepthStencilStateWithDescriptor(&depth)
                .context("Vitra overlay depth")?,
            snapshots: Default::default(),
        })
    }

    fn snapshot(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        command: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
        area: MTLScissorRect,
        s: &Surface,
    ) -> Result<Texture> {
        let index = match s.flags & 255 {
            5 => 1,
            6 => 2,
            9 => 3,
            _ => 0,
        };
        let slot = &mut self.snapshots[index];
        let blur = index != 0;
        let (w, h) = (area.width, area.height);
        let resize = slot.as_ref().is_none_or(|t| {
            if blur {
                t.width() != w || t.height() != h
            } else {
                t.width() < w || t.height() < h
            }
        });
        if resize {
            let (width, height) = match slot.as_ref() {
                Some(t) if !blur => (t.width().max(w), t.height().max(h)),
                _ => (w, h),
            };
            let desc = MTLTextureDescriptor::new();
            desc.setPixelFormat(target.pixelFormat());
            desc.setUsage(MTLTextureUsage::ShaderRead);
            desc.setStorageMode(MTLStorageMode::Private);
            // SAFETY: nonempty bounds are clamped to the source texture. Only
            // floating panes use a mip chain and their size matches the copy.
            unsafe {
                desc.setWidth(width);
                desc.setHeight(height);
                if blur {
                    desc.setMipmapLevelCount(1 + width.max(height).ilog2().min(5) as usize);
                }
            }
            *slot = Some(
                device
                    .newTextureWithDescriptor(&desc)
                    .context("Vitra scene texture")?,
            );
        }
        let tex = slot.as_ref().context("Vitra snapshot")?;
        if resize || !s.reuse_popup {
            let blit = command
                .blitCommandEncoder()
                .context("Vitra backdrop blit")?;
            // SAFETY: matching formats, checked source region and destination
            // capacity. No render encoder is active during the copy.
            unsafe {
                blit.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                  target,0,0,MTLOrigin{x:area.x,y:area.y,z:0},MTLSize{width:w,height:h,depth:1},
                  tex,0,0,MTLOrigin{x:0,y:0,z:0});
            }
            if tex.mipmapLevelCount() > 1 {
                blit.generateMipmapsForTexture(tex);
            }
            blit.endEncoding();
        }
        Ok(tex.clone())
    }
}

impl MetalRenderer {
    pub(super) fn draw_effect(
        &mut self,
        command: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
        depth: &ProtocolObject<dyn MTLTexture>,
        size: Size<DevicePixels>,
        scale: f32,
        encoder: &mut Encoder,
        q: &Quad,
        surface: Option<&Surface>,
    ) -> Result<()> {
        let visible = q.bounds.intersect(&q.content_mask.bounds);
        let Some(clip) = region(visible, target) else {
            return Ok(());
        };
        let fx = &mut self.effects;
        if let Some(s) = surface {
            let kind = s.flags & 255;
            let Some(area) = region(
                if matches!(kind, 5 | 6 | 9) {
                    q.bounds
                } else {
                    visible
                },
                target,
            ) else {
                return Ok(());
            };
            encoder.endEncoding();
            let snap = fx.snapshot(&self.device, command, target, area, s)?;
            *encoder = new_command_encoder_for_texture(command, target, depth, size, None)?;
            bind_globals(encoder, size, scale, true);
            let c = q.background.as_solid().context("glass quad color")?;
            let opacity = if kind == 6 && c.h != 0.296875 {
                (c.a * 255. / 178.).clamp(0., 1.)
            } else {
                q.border_color.a
            };
            let params = [
                rect(q.bounds),
                rect(q.content_mask.bounds),
                [target.width() as f32, target.height() as f32, c.s, c.l],
                [f32::from_bits(s.flags), s.radius, s.dpi, opacity],
            ];
            encoder.setRenderPipelineState(&fx.glass);
            // SAFETY: lens.wgsl uses a 64-byte Lens at buffer 3. Metal copies
            // these bytes immediately and retains the sampler and texture.
            unsafe {
                encoder.setFragmentBytes_length_atIndex(
                    ptr::NonNull::from(&params).cast(),
                    mem::size_of_val(&params),
                    3,
                );
                encoder.setFragmentTexture_atIndex(Some(&snap), 0);
                encoder.setFragmentSamplerState_atIndex(Some(&fx.sampler), 0);
            }
        } else {
            let Some(bytes) = aura::resolve(q) else {
                return Ok(());
            };
            encoder.setRenderPipelineState(&fx.aura);
            // SAFETY: the shared resolver returns the full 352-byte Aura block.
            unsafe {
                encoder.setFragmentBytes_length_atIndex(
                    ptr::NonNull::from(&bytes).cast(),
                    bytes.len(),
                    2,
                );
            }
        }
        encoder.setScissorRect(clip);
        encoder.setDepthStencilState(Some(&fx.overlay_depth));
        // SAFETY: fullscreen.wgsl derives a triangle entirely from vertex_id.
        unsafe {
            encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
        encoder.setDepthStencilState(Some(&self.depth_test_state));
        encoder.setScissorRect(MTLScissorRect {
            x: 0,
            y: 0,
            width: target.width(),
            height: target.height(),
        });
        Ok(())
    }
}
