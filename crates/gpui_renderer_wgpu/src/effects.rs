//! Ordered Vitra effects. Only frames with glass need a sampleable scene target.
use gpui::Quad;
use vitra_glass::{Surface, aura};
use wgpu::{util::DeviceExt, *};

pub struct Effects {
    glass: RenderPipeline,
    aura: RenderPipeline,
    gallery: RenderPipeline,
    history:[Option<Texture>;3],
    mip: RenderPipeline,
    resolve: RenderPipeline,
    sampler: Sampler,
    scene: Option<TextureView>,
    snapshots: [Option<Texture>; 4],
}

fn pipeline(
    device: &Device,
    format: TextureFormat,
    code: &str,
    entry: &str,
    blend: Option<BlendState>,
) -> RenderPipeline {
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: Some(entry),
        source: ShaderSource::Wgsl(
            format!(
                "{}\n{}",
                include_str!("../../../shaders/fullscreen.wgsl"),
                code
            )
            .into(),
        ),
    });
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(entry),
        layout: None,
        vertex: VertexState {
            module: &module,
            entry_point: Some("fullscreen"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(FragmentState {
            module: &module,
            entry_point: Some(entry),
            targets: &[Some(ColorTargetState {
                format,
                blend,
                write_mask: ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn texture(
    device: &Device,
    format: TextureFormat,
    width: u32,
    height: u32,
    mips: u32,
    usage: TextureUsages,
) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some("Vitra backdrop"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: usage | TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn draw(
    device: &Device,
    encoder: &mut CommandEncoder,
    target: &TextureView,
    pipeline: &RenderPipeline,
    bindings: &[BindGroupEntry],
    clip: Option<[u32; 4]>,
) {
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: Some("Vitra"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: bindings,
    });
    let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
        label: Some("Vitra"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: target,
            resolve_target: None,
            depth_slice: None,
            ops: Operations {
                load: if clip.is_some() {
                    LoadOp::Load
                } else {
                    LoadOp::Clear(Color::TRANSPARENT)
                },
                store: StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    if let Some([x, y, w, h]) = clip {
        pass.set_scissor_rect(x, y, w, h);
    }
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[]);
    pass.draw(0..3, 0..1);
}

fn uniform(device: &Device, contents: &[u8]) -> Buffer {
    device.create_buffer_init(&util::BufferInitDescriptor {
        label: Some("Vitra parameters"),
        contents,
        usage: BufferUsages::UNIFORM,
    })
}

fn rect(bounds: gpui::Bounds<gpui::ScaledPixels>) -> [f32; 4] {
    [
        bounds.origin.x.0,
        bounds.origin.y.0,
        bounds.size.width.0,
        bounds.size.height.0,
    ]
}

fn region(b: gpui::Bounds<gpui::ScaledPixels>, target: &Texture) -> Option<[u32; 4]> {
    let x = b.left().0.floor() as u32;
    let y = b.top().0.floor() as u32;
    let right = (b.right().0.ceil() as u32).min(target.width());
    let bottom = (b.bottom().0.ceil() as u32).min(target.height());
    (right > x && bottom > y).then(|| [x, y, right - x, bottom - y])
}

impl Effects {
    pub fn new(device: &Device, format: TextureFormat) -> Self {
        let glass = concat!(
            include_str!("../../../shaders/glass.wgsl"),
            "\n",
            include_str!("../../../shaders/lens.wgsl")
        );
        let blit = include_str!("blit.wgsl");
        Self {
            glass: pipeline(
                device,
                format,
                glass,
                "glass_fragment",
                Some(BlendState::ALPHA_BLENDING),
            ),
            aura: pipeline(
                device,
                format,
                include_str!("../../../shaders/aura.wgsl"),
                "aura_fragment",
                Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ),
            gallery:pipeline(device,format,include_str!("../../../shaders/gallery.wgsl"),"gallery_fragment",Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING)),
            history:Default::default(),
            mip: pipeline(device, format, blit, "downsample", None),
            resolve: pipeline(device, format, blit, "resolve", None),
            sampler: device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: MipmapFilterMode::Linear,
                ..Default::default()
            }),
            scene: None,
            snapshots: Default::default(),
        }
    }
    pub fn scene(&mut self, device: &Device, target: &TextureView) -> TextureView {
        let t = target.texture();
        if self
            .scene
            .as_ref()
            .is_none_or(|v| v.texture().size() != t.size())
        {
            self.scene = Some(
                texture(
                    device,
                    t.format(),
                    t.width(),
                    t.height(),
                    1,
                    TextureUsages::COPY_SRC,
                )
                .create_view(&Default::default()),
            );
        }
        self.scene.as_ref().unwrap().clone()
    }
    pub fn present(
        &self,
        device: &Device,
        encoder: &mut CommandEncoder,
        scene: &TextureView,
        target: &TextureView,
    ) {
        draw(
            device,
            encoder,
            target,
            &self.resolve,
            &[BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(scene),
            }],
            None,
        );
    }
    pub fn paint(
        &mut self,
        device: &Device,
        encoder: &mut CommandEncoder,
        target: &TextureView,
        q: &Quad,
        surface: Option<&Surface>,
    ) {
        let t = target.texture();
        let visible = q.bounds.intersect(&q.content_mask.bounds);
        let Some(clip) = region(visible, t) else {
            return;
        };
        let Some(s) = surface else {
            if let Some(bytes) = aura::resolve(q) {
                let mode=-f32::from_le_bytes(bytes[8..12].try_into().unwrap());
                if (101.0..=108.).contains(&mode){
                    let pass=mode as u32-100;
                    let slot=match pass{4|6=>1,5|7=>2,_=>0};
                    let capture=matches!(pass,2|4|5);
                    let history=&mut self.history[slot];
                    if history.is_none() || (capture && history.as_ref().unwrap().size()!=t.size()){
                        let (w,h)=if capture{(t.width(),t.height())}else{(1,1)};
                        *history=Some(texture(device,t.format(),w,h,1,TextureUsages::COPY_DST));
                    }
                    let snap=history.as_ref().unwrap();
                    if capture{
                        encoder.copy_texture_to_texture(t.as_image_copy(),snap.as_image_copy(),t.size());
                        return
                    }
                    let buf=uniform(device,&bytes);
                    draw(device,encoder,target,&self.gallery,&[
                        BindGroupEntry{binding:0,resource:BindingResource::TextureView(&snap.create_view(&Default::default()))},
                        BindGroupEntry{binding:1,resource:BindingResource::Sampler(&self.sampler)},
                        BindGroupEntry{binding:2,resource:buf.as_entire_binding()}],Some(clip));
                    return
                }
                let buf = uniform(device, &bytes);
                draw(
                    device,
                    encoder,
                    target,
                    &self.aura,
                    &[BindGroupEntry {
                        binding: 2,
                        resource: buf.as_entire_binding(),
                    }],
                    Some(clip),
                );
            }
            return;
        };
        let kind = s.flags & 255;
        let slot = match kind {
            5 => 1,
            6 => 2,
            9 => 3,
            _ => 0,
        };
        let blur = slot != 0;
        let Some([x, y, w, h]) = region(if blur { q.bounds } else { visible }, t) else {
            return;
        };
        let levels = if blur { 1 + w.max(h).ilog2().min(5) } else { 1 };
        let cached = &mut self.snapshots[slot];
        let resize = cached.as_ref().is_none_or(|old| {
            if blur {
                old.width() != w || old.height() != h
            } else {
                old.width() < w || old.height() < h
            }
        });
        if resize {
            let (width, height) = match cached.as_ref() {
                Some(old) if !blur => (old.width().max(w), old.height().max(h)),
                _ => (w, h),
            };
            *cached = Some(texture(
                device,
                t.format(),
                width,
                height,
                levels,
                TextureUsages::COPY_DST,
            ));
        }
        let snap = cached.as_ref().unwrap();
        if resize || !s.reuse_popup {
            encoder.copy_texture_to_texture(
                TexelCopyTextureInfo {
                    origin: Origin3d { x, y, z: 0 },
                    ..t.as_image_copy()
                },
                snap.as_image_copy(),
                Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
            let view = |level| {
                snap.create_view(&TextureViewDescriptor {
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            };
            for level in 1..levels {
                draw(
                    device,
                    encoder,
                    &view(level),
                    &self.mip,
                    &[
                        BindGroupEntry {
                            binding: 0,
                            resource: BindingResource::TextureView(&view(level - 1)),
                        },
                        BindGroupEntry {
                            binding: 1,
                            resource: BindingResource::Sampler(&self.sampler),
                        },
                    ],
                    None,
                );
            }
        }
        let c = q.background.as_solid().unwrap();
        let opacity = if kind == 6 && c.h != 0.296875 {
            (c.a * 255. / 178.).clamp(0., 1.)
        } else {
            q.border_color.a
        };
        let params = [
            rect(q.bounds),
            rect(q.content_mask.bounds),
            [t.width() as f32, t.height() as f32, c.s, c.l],
            [f32::from_bits(s.flags), s.radius, s.dpi, opacity],
        ];
        let buf = uniform(device, bytemuck::bytes_of(&params));
        draw(
            device,
            encoder,
            target,
            &self.glass,
            &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&snap.create_view(&Default::default())),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&self.sampler),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: buf.as_entire_binding(),
                },
            ],
            Some(clip),
        );
    }
}
