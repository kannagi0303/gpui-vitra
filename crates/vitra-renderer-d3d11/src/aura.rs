//! D3D11 Aura submission. Packet storage and uniforms live in vitra-glass.
use super::*;
pub use vitra_glass::aura::AuraLayer;
pub(super) struct Pipeline {
    fragment: ID3D11PixelShader,
    #[cfg(feature = "gallery-effects")]
    gallery: ID3D11PixelShader,
    #[cfg(feature = "gallery-effects")]
    history:[Option<(ID3D11Texture2D,ID3D11ShaderResourceView,u32,u32)>;3],
    blend: ID3D11BlendState,
    uniforms: Option<ID3D11Buffer>,
}

impl Pipeline {
    pub(super) fn new(device: &ID3D11Device) -> Result<Self> {
        Ok(Self {
            fragment: create_fragment_shader(
                device,
                include_bytes!(concat!(env!("OUT_DIR"), "/aura.cso")),
            )?,
            #[cfg(feature = "gallery-effects")]
            gallery:create_fragment_shader(device,include_bytes!(concat!(env!("OUT_DIR"), "/gallery.cso")))?,
            #[cfg(feature = "gallery-effects")]
            history:Default::default(),
            blend: create_color_blend_state(device, D3D11_BLEND_ONE)?,
            uniforms: create_constant_buffer::<[u8; 352]>(device)?,
        })
    }
}

impl D3D11Renderer {
    pub(super) fn draw_with_aura(&mut self, quads: &[Quad], range: Range<usize>) -> Result<()> {
        let mut cursor = range.start;
        for index in range.clone() {
            let quad = &quads[index];
            if !vitra_glass::aura::is_aura(quad) {
                continue;
            }
            self.draw_quads(cursor, index - cursor)?;
            cursor = index + 1;
            if let Some(bytes) = vitra_glass::aura::resolve(quad) {
                self.draw_aura(index as u32, bytes)?;
            }
        }
        self.draw_quads(cursor, range.end - cursor)
    }

    fn draw_aura(&mut self, index: u32, bytes: [u8; 352]) -> Result<()> {
        let ctx = &self
            .devices
            .as_ref()
            .context("devices missing")?
            .device_context;
        let pipeline = &mut self.pipelines.aura;
        #[cfg(feature = "gallery-effects")]
        let pass = vitra_glass::aura::GalleryPass::decode(&bytes);
        #[cfg(feature = "gallery-effects")]
        let gallery = pass.is_some();
        #[cfg(feature = "gallery-effects")]
        let slot = pass.as_ref().map_or(0, |p| p.slot);
        // Snapshots are private to the desktop compositor, never shared with a glass pane.
        #[cfg(feature = "gallery-effects")]
        if pass.is_some_and(|p| p.capture) {
            let device=&self.devices.as_ref().context("devices missing")?.device;
            let target=self.resources.as_ref().and_then(|r|r.render_target.as_ref()).context("target missing")?;
            // SAFETY: same device and matching resource descriptors. All views
            // are unbound after the previous composite and before copying.
            unsafe{
                let mut desc=D3D11_TEXTURE2D_DESC::default();
                target.GetDesc(&mut desc);
                if pipeline.history[slot].as_ref().is_none_or(|s| (s.2,s.3)!=(desc.Width,desc.Height)){
                    desc.BindFlags=D3D11_BIND_SHADER_RESOURCE.0 as u32;
                    desc.MiscFlags=0;
                    let mut tex=None;
                    device.CreateTexture2D(&desc,None,Some(&mut tex))?;
                    let tex=tex.context("desktop snapshot")?;
                    let mut view=None;
                    device.CreateShaderResourceView(&tex,None,Some(&mut view))?;
                    pipeline.history[slot]=Some((tex,view.context("desktop view")?,desc.Width,desc.Height));
                }
                ctx.CopyResource(&pipeline.history[slot].as_ref().unwrap().0,target);
            }
            return Ok(())
        }
        let base = &self.pipelines.quad_pipeline;
        base.ensure_range(index, 1)?;
        update_batch_start(
            ctx,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("missing batch buffer")?,
            index,
        )?;
        update_buffer(
            ctx,
            pipeline
                .uniforms
                .as_ref()
                .context("missing Aura uniforms")?,
            &bytes,
        )?;
        #[cfg(feature = "gallery-effects")]
        let fragment = if gallery { &pipeline.gallery } else { &pipeline.fragment };
        #[cfg(not(feature = "gallery-effects"))]
        let fragment = &pipeline.fragment;
        set_pipeline_state(
            ctx,
            slice::from_ref(&base.instances.view),
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &base.vertex,
            fragment,
            &pipeline.blend,
            &base.depth_stencil_state,
        );
        // SAFETY: same validated instance range, quad vertex and depth state as
        // draw_quads. b2 is private to Aura and released after this draw.
        unsafe {
            ctx.PSSetConstantBuffers(2, Some(slice::from_ref(&pipeline.uniforms)));
            #[cfg(feature = "gallery-effects")]
            if gallery{
                let view=pipeline.history[slot].as_ref().map(|s|s.1.clone());
                ctx.PSSetShaderResources(0,Some(&[view]));
                ctx.PSSetSamplers(1,Some(&[self.globals.sampler.clone()]));
            }
            ctx.DrawInstanced(4, 1, 0, 0);
            #[cfg(feature = "gallery-effects")]
            if gallery{ctx.PSSetShaderResources(0,Some(&[None]));ctx.PSSetSamplers(1,Some(&[None]));}
            ctx.PSSetConstantBuffers(2, Some(&[None]));
        }
        Ok(())
    }
}
