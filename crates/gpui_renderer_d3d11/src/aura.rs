//! D3D11 Aura submission. Packet storage and uniforms live in vitra-glass.
use super::*;
pub use vitra_glass::aura::AuraLayer;
pub(super) struct Pipeline {
    fragment: ID3D11PixelShader,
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

    fn draw_aura(&self, index: u32, bytes: [u8; 352]) -> Result<()> {
        let ctx = &self
            .devices
            .as_ref()
            .context("devices missing")?
            .device_context;
        let pipeline = &self.pipelines.aura;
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
        set_pipeline_state(
            ctx,
            slice::from_ref(&base.instances.view),
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &base.vertex,
            &pipeline.fragment,
            &pipeline.blend,
            &base.depth_stencil_state,
        );
        // SAFETY: same validated instance range, quad vertex and depth state as
        // draw_quads. b2 is private to Aura and released after this draw.
        unsafe {
            ctx.PSSetConstantBuffers(2, Some(slice::from_ref(&pipeline.uniforms)));
            ctx.DrawInstanced(4, 1, 0, 0);
            ctx.PSSetConstantBuffers(2, Some(&[None]));
        }
        Ok(())
    }
}
