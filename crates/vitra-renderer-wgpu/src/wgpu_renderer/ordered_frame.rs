// Modified for gpui-vitra: preserve painter order around Glass and Aura passes.
use super::{FrameQueries, GlobalParams, WgpuRendererCore, instance_range};
use anyhow::{Context as _, Result};
use gpui::{DevicePixels, PaintedPath, PrimitiveBatch, Scene, Size, quad_depth, quad_depth_scale};

impl WgpuRendererCore {
    pub(super) fn record_frame(
        &mut self,
        scene: &Scene,
        frame_view: &wgpu::TextureView,
        size: Size<DevicePixels>,
        clear_color: wgpu::Color,
        mut queries: Option<&mut (dyn FrameQueries + 'static)>,
    ) -> Result<()> {
        let mut instance_offset = 0;
        let instance_bindings = self
            .write_instances(scene, &mut instance_offset)
            .with_context(|| {
                format!(
                    "scene too large: {} paths, {} shadows, {} quads, {} underlines, {} monochrome sprites, {} subpixel sprites, {} polychrome sprites",
                    scene.paths.len(),
                    scene.shadows.len(),
                    scene.quads.len(),
                    scene.underlines.len(),
                    scene.monochrome_sprites.len(),
                    scene.subpixel_sprites.len(),
                    scene.polychrome_sprites.len(),
                )
            })?;
        let plan = vitra_glass::GlassPlan::new(&scene.quads);
        let glass = !plan.surfaces.is_empty();
        let mut cursor = plan.ordered_effects(&scene.quads);
        let ordered = cursor.is_some();
        let depth_scale = quad_depth_scale(scene.quads.len());
        let globals = GlobalParams {
            viewport_size: [size.width.0 as f32, size.height.0 as f32],
            path_paint_base: instance_bindings.path_tiles.paint_base,
            path_curve_base: instance_bindings.path_tiles.curve_base,
            depth_scale,
            quad_count: scene.quads.len() as u32,
            premultiplied_alpha: self.resources().pipelines.premultiplied_alpha as u32,
            pad: ordered as u32,
        };
        self.resources().queue.write_buffer(
            &self.resources().globals_buffer,
            0,
            bytemuck::bytes_of(&globals),
        );
        self.prepare_texture_bind_groups(scene);
        self.ensure_depth_texture(size);
        let device = &self.resources.device;
        if ordered && self.effects.is_none() {
            self.effects = Some(parking_lot::Mutex::new(crate::effects::Effects::new(
                device,
                frame_view.texture().format(),
            )));
        }
        let mut effects = self.effects.as_ref().filter(|_| ordered).map(|e| e.lock());
        let output = frame_view;
        // Gallery transitions may capture the scene even in flat mode.
        let needs_scene = glass;
        #[cfg(feature = "gallery-effects")]
        let needs_scene = needs_scene || (ordered && scene.quads.iter().any(vitra_glass::aura::is_gallery));
        let intermediate = needs_scene.then(|| effects.as_mut().unwrap().scene(device, output));
        let frame_view = intermediate.as_ref().unwrap_or(output);
        let depth_view = &self
            .depth_texture
            .as_ref()
            .context("depth texture missing")?
            .view;
        // Quads are written first, so their instance indices are their
        // indices in `scene.quads` on both transports, which the quad depths
        // rely on.
        debug_assert_eq!(instance_bindings.quads.first_instance, 0);

        let mut encoder =
            self.resources()
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("main_encoder"),
                });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main_pass"),
                timestamp_writes: queries
                    .as_deref_mut()
                    .and_then(|queries| queries.timestamp_writes()),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: frame_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            if let Some(queries) = queries.as_deref_mut() {
                queries.pass_began(&mut pass);
            }
            pass.set_bind_group(0, &self.resources().globals_bind_group, &[]);

            if !ordered {
                self.draw_instances(
                    &instance_bindings.quads,
                    &self.resources().pipelines.opaque_quads,
                    instance_range(0..scene.quads.len()),
                    &mut pass,
                );
            }
            let viewport_width = size.width.0 as f32;
            let viewport_height = size.height.0 as f32;
            let mut quad_cursor: u32 = 0;
            let mut path_tile_cursor = 0;
            for batch in scene.batches() {
                // Quad shaders assign each quad its own depth.
                // In every other batch type, the depth is fixed to the position of the quad cursor.
                let (minimum_depth, maximum_depth) = if matches!(&batch, PrimitiveBatch::Quads(_)) {
                    (0.0, 1.0)
                } else {
                    let depth = quad_depth(quad_cursor, depth_scale);
                    (depth, depth)
                };
                pass.set_viewport(
                    0.0,
                    0.0,
                    viewport_width,
                    viewport_height,
                    minimum_depth,
                    maximum_depth,
                );

                match batch {
                    PrimitiveBatch::Quads(range) => {
                        quad_cursor += range.len() as u32;
                        let mut start = range.start;
                        if let (Some(fx), Some(cursor)) = (effects.as_mut(), cursor.as_mut()) {
                            for (index, q, surface) in cursor.in_batch(range.clone()) {
                                if start < index {
                                    self.draw_instances(
                                        &instance_bindings.quads,
                                        &self.resources().pipelines.quads,
                                        instance_range(start..index),
                                        &mut pass,
                                    );
                                }
                                start = index + 1;
                                if let Some(query) = queries.as_deref_mut() {
                                    query.pass_ending(&mut pass);
                                }
                                drop(pass);
                                fx.paint(device, &mut encoder, frame_view, q, surface);
                                // Ordered frames bypass opaque prepass. No depth writes
                                // survive a split, so transient depth may be cleared.
                                pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                                    label: Some("Vitra resume"),
                                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                        view: frame_view,
                                        resolve_target: None,
                                        depth_slice: None,
                                        ops: wgpu::Operations {
                                            load: wgpu::LoadOp::Load,
                                            store: wgpu::StoreOp::Store,
                                        },
                                    })],
                                    depth_stencil_attachment: Some(
                                        wgpu::RenderPassDepthStencilAttachment {
                                            view: depth_view,
                                            depth_ops: Some(wgpu::Operations {
                                                load: wgpu::LoadOp::Clear(0.),
                                                store: wgpu::StoreOp::Discard,
                                            }),
                                            stencil_ops: None,
                                        },
                                    ),
                                    timestamp_writes: queries
                                        .as_deref_mut()
                                        .and_then(|q| q.timestamp_writes()),
                                    ..Default::default()
                                });
                                if let Some(query) = queries.as_deref_mut() {
                                    query.pass_began(&mut pass);
                                }
                                pass.set_bind_group(0, &self.resources().globals_bind_group, &[]);
                            }
                        }
                        if start < range.end {
                            self.draw_instances(
                                &instance_bindings.quads,
                                &self.resources().pipelines.quads,
                                instance_range(start..range.end),
                                &mut pass,
                            );
                        }
                    }
                    PrimitiveBatch::Shadows(range) => self.draw_instances(
                        &instance_bindings.shadows,
                        &self.resources().pipelines.shadows,
                        instance_range(range),
                        &mut pass,
                    ),
                    PrimitiveBatch::Paths(range) => {
                        let tiles_start = path_tile_cursor;
                        path_tile_cursor += scene.paths[range]
                            .iter()
                            .map(PaintedPath::tile_count)
                            .sum::<usize>();
                        self.draw_instances(
                            &instance_bindings.path_tiles.tiles,
                            &self.resources().pipelines.path_tiles,
                            instance_range(tiles_start..path_tile_cursor),
                            &mut pass,
                        )
                    }
                    PrimitiveBatch::Underlines(range) => self.draw_instances(
                        &instance_bindings.underlines,
                        &self.resources().pipelines.underlines,
                        instance_range(range),
                        &mut pass,
                    ),
                    PrimitiveBatch::MonochromeSprites { texture_id, range } => {
                        self.draw_sprites(
                            &instance_bindings.monochrome_sprites,
                            texture_id,
                            &self.resources().pipelines.mono_sprites,
                            instance_range(range),
                            &mut pass,
                        )?;
                    }
                    PrimitiveBatch::SubpixelSprites { texture_id, range } => {
                        let resources = self.resources();
                        self.draw_sprites(
                            &instance_bindings.subpixel_sprites,
                            texture_id,
                            resources
                                .pipelines
                                .subpixel_sprites
                                .as_ref()
                                .unwrap_or(&resources.pipelines.mono_sprites),
                            instance_range(range),
                            &mut pass,
                        )?;
                    }
                    PrimitiveBatch::PolychromeSprites { texture_id, range } => {
                        self.draw_sprites(
                            &instance_bindings.polychrome_sprites,
                            texture_id,
                            &self.resources().pipelines.poly_sprites,
                            instance_range(range),
                            &mut pass,
                        )?;
                    }
                    // Surfaces are macOS-only for video playback and are not
                    // implemented by the WGPU renderer.
                    PrimitiveBatch::Surfaces(_surfaces) => {}
                    // Native views are only composited by the Metal renderer.
                    PrimitiveBatch::NativeViews(_) => {}
                }
            }
            if let Some(queries) = queries {
                queries.pass_ending(&mut pass);
            }
        }

        if needs_scene {
            effects
                .as_ref()
                .unwrap()
                .present(device, &mut encoder, frame_view, output);
        }
        self.resources()
            .queue
            .submit(std::iter::once(encoder.finish()));
        Ok(())
    }
}
