// Velocity motion blur over the finished world, as a raw wgpu pass.
//
// Spliced into `mod_render::render` beside `WorldDrawn`: the hook runs
// after sky/terrain/entities/particles/weather/world-post and before
// the hand, HUD and screens, so menus can never bleed into the blur
// and the hand stays sharp by construction. The frame target is
// write-only for sampling, so the colour is copied into our own
// texture first, then the pass renders back into `color_view`.
//
// Reprojection convention (verified against the engine's own packs,
// `stages.rs` motion reconstruction): reversed-Z depth (1 = near,
// 0 = far/sky); NDC y is flipped against UV (`ndc.y = 1 - 2*uv.y`,
// `prev_uv.y = 0.5 - 0.5*ndc_prev.y`); and a point at camera-relative
// `p` now was at `p + cam_delta` relative to last frame's camera,
// where `cam_delta = curr_camera - prev_camera` (the pack input
// `camera_motion`, engine `gfx/native_post.rs`). Sky pixels (depth 0)
// reproject as a direction only: same far point, no translation, so
// the sky rotates smoothly instead of stretching.
//
// Units: `intensity` is a multiplier on the one-frame displacement
// (100% = 0.45, a deliberately mild base so full turns smear rather
// than swim); taps trail from the current frame (`t = 0`, double
// weight, sharpest) toward last frame's position of this pixel
// (`t = 1`). `max_blur` clamps the velocity length in UV units
// (4% = 0.04 of the frame). `min_speed` is a CPU deadzone in screen
// pixels per frame (skip below `min_speed * 0.5` px of probe
// displacement) so slow pans cost no GPU work at all — and depth
// retention is itself gated on motion (see `motionblur_state`):
// the needs hook only asks for depth while the pass's cooldown arm
// is live, and the first moving frame after idle wakes up unblurred.
//
// A mixin helper is exactly one function, so the shader, state types
// and builders nest inside it.
fn redline_motion_blur(world: &mut WorldDrawn<'_>) {
    const SHADER: &str = r#"
struct Params {
    curr_inv_vp: mat4x4<f32>,
    prev_vp: mat4x4<f32>,
    cam_delta: vec3<f32>,
    intensity: f32,
    max_blur_uv: f32,
    samples: u32,
    _pad0: u32,
    _pad1: u32,
    size: vec2<f32>,
    depth_size: vec2<f32>,
}

@group(0) @binding(0) var color_tex: texture_2d<f32>;
@group(0) @binding(1) var color_sampler: sampler;
@group(0) @binding(2) var depth_tex: texture_depth_2d;
@group(0) @binding(3) var<uniform> p: Params;

@vertex fn vertex(@builtin(vertex_index) vertex: u32) -> @builtin(position) vec4<f32> {
    let q = vec2(f32((vertex << 1u) & 2u), f32(vertex & 2u));
    return vec4(q * 2.0 - 1.0, 0.0, 1.0);
}

fn velocity(uv: vec2<f32>, texel: vec2<i32>) -> vec2<f32> {
    let d = textureLoad(depth_tex, texel, 0);
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    // Sky: a direction with no camera translation (see file header).
    let shift = select(p.cam_delta, vec3<f32>(0.0), d <= 1e-6);
    let clip = p.curr_inv_vp * vec4<f32>(ndc, d, 1.0);
    if (abs(clip.w) < 1e-6) {
        return vec2<f32>(0.0);
    }
    let point = clip.xyz / clip.w + shift;
    let prev_clip = p.prev_vp * vec4<f32>(point, 1.0);
    if (prev_clip.w <= 1e-5) {
        return vec2<f32>(0.0);
    }
    let prev_ndc = prev_clip.xy / prev_clip.w;
    let prev_uv = vec2<f32>(prev_ndc.x * 0.5 + 0.5, 0.5 - prev_ndc.y * 0.5);
    return prev_uv - uv;
}

@fragment fn fragment(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pos.xy / p.size;
    let texel = clamp(
        vec2<i32>(uv * p.depth_size),
        vec2<i32>(0),
        vec2<i32>(p.depth_size) - 1,
    );
    var vel = velocity(uv, texel) * p.intensity;
    let len = length(vel);
    if (len > p.max_blur_uv && len > 1e-8) {
        vel *= p.max_blur_uv / len;
    }
    // Sub-half-pixel smears are invisible: one tap, no loop.
    let vel_px = vel * p.size;
    if (dot(vel_px, vel_px) < 0.25 || p.samples <= 1u) {
        return textureSampleLevel(color_tex, color_sampler, uv, 0.0);
    }
    // Trailing taps: the current frame (head, double weight) back
    // toward where this pixel was last frame (`uv + vel` at t = 1),
    // so the present stays sharpest and motion smears behind it.
    // Interleaved gradient noise jitters one tap along the ray, per
    // pixel, so low tap counts smear instead of banding.
    let ign = fract(52.9829189 * fract(dot(pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    let n = f32(p.samples);
    var acc = textureSampleLevel(color_tex, color_sampler, uv, 0.0) * 2.0;
    let lo = 0.5 / p.size;
    let hi = 1.0 - lo;
    for (var i = 1u; i < p.samples; i++) {
        let t = clamp((f32(i) - 0.5 + ign) / (n - 1.0), 0.0, 1.0);
        let sample_uv = clamp(uv + vel * t, lo, hi);
        acc += textureSampleLevel(color_tex, color_sampler, sample_uv, 0.0);
    }
    return acc / (n + 1.0);
}
"#;

    const UNIFORM_SIZE: u64 = 176;
    const SAMPLE_COUNTS: [u32; 4] = [4, 8, 12, 16];
    const PROBES: [(f32, f32); 5] = [
        (-0.8, -0.8),
        (0.8, -0.8),
        (-0.8, 0.8),
        (0.8, 0.8),
        (0.0, 0.0),
    ];

    #[derive(Clone)]
    struct Prev {
        view_proj: Mat4,
        camera: DVec3,
        size: [u32; 2],
    }

    #[derive(Clone)]
    struct Gpu {
        format: wgpu::TextureFormat,
        pipeline: wgpu::RenderPipeline,
        layout: wgpu::BindGroupLayout,
        sampler: wgpu::Sampler,
        uniforms: wgpu::Buffer,
    }

    #[derive(Clone)]
    struct Copy {
        texture: wgpu::Texture,
        view: wgpu::TextureView,
        size: [u32; 2],
        format: wgpu::TextureFormat,
    }

    struct State {
        prev: Option<Prev>,
        gpu: Option<Gpu>,
        copy: Option<Copy>,
    }

    // Render thread only: no locks, no `STATE` borrow. The
    // world-drawn hook is the sole caller, on the drawing thread.
    thread_local! {
        static STATE: std::cell::RefCell<State> =
            std::cell::RefCell::new(State { prev: None, gpu: None, copy: None });
    }

    fn put_f32(bytes: &mut [u8], off: &mut usize, v: f32) {
        bytes[*off..*off + 4].copy_from_slice(&v.to_le_bytes());
        *off += 4;
    }

    fn put_u32(bytes: &mut [u8], off: &mut usize, v: u32) {
        bytes[*off..*off + 4].copy_from_slice(&v.to_le_bytes());
        *off += 4;
    }

    /// The farthest probe displacement, in screen pixels, of a
    /// mid-depth point under this frame's camera move. `f32::MAX`
    /// when a probe is behind the previous camera or degenerate,
    /// so the caller blurs rather than wrongly skipping.
    fn probe_px(prev_vp: Mat4, inv: Mat4, delta: [f32; 3], size: [u32; 2]) -> f32 {
        let mut worst = 0.0f32;
        for (x, y) in PROBES {
            let clip = inv * glam::Vec4::new(x, y, 0.5, 1.0);
            if clip.w.abs() < 1e-6 {
                return f32::MAX;
            }
            let point = glam::Vec3::new(
                clip.x / clip.w + delta[0],
                clip.y / clip.w + delta[1],
                clip.z / clip.w + delta[2],
            );
            let prev_clip = prev_vp * glam::Vec4::new(point.x, point.y, point.z, 1.0);
            if prev_clip.w <= 1e-5 {
                return f32::MAX;
            }
            let prev_uv = glam::Vec2::new(
                prev_clip.x / prev_clip.w * 0.5 + 0.5,
                0.5 - prev_clip.y / prev_clip.w * 0.5,
            );
            let curr_uv = glam::Vec2::new(x * 0.5 + 0.5, 0.5 - y * 0.5);
            let px = ((prev_uv - curr_uv) * glam::Vec2::new(size[0] as f32, size[1] as f32))
                .length();
            if !px.is_finite() {
                return f32::MAX;
            }
            worst = worst.max(px);
        }
        worst
    }

    fn build_gpu(device: &wgpu::Device, format: wgpu::TextureFormat) -> Gpu {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Redline motion blur"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(SHADER)),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Redline motion blur"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(UNIFORM_SIZE),
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Redline motion blur"),
                bind_group_layouts: &[Some(&layout)],
                ..Default::default()
            });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Redline motion blur"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Redline motion blur"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Redline motion blur"),
            size: UNIFORM_SIZE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Gpu {
            format,
            pipeline,
            layout,
            sampler,
            uniforms,
        }
    }

    let snap = mod_redline_next::motionblur_state::snapshot();
    let curr = Prev {
        view_proj: world.view_proj,
        camera: world.camera,
        size: world.size,
    };
    STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        // Clean skip, no history: disabled, menu-skipped, or no
        // pixels to blur (depth_size zero only if the frame has none).
        if !snap.enabled
            || (snap.no_gui && snap.gui_open)
            || world.size[0] == 0
            || world.size[1] == 0
            || world.depth_size[0] == 0
            || world.depth_size[1] == 0
        {
            st.prev = None;
            mod_redline_next::motionblur_state::reset_cooldown();
            return;
        }
        // First frame after toggle-on/resize/gap: remember, do not blur.
        let Some(prev) = st.prev.take() else {
            st.prev = Some(curr);
            return;
        };
        if prev.size != world.size {
            st.prev = Some(curr);
            mod_redline_next::motionblur_state::reset_cooldown();
            return;
        }
        // Teleport/respawn/dimension change: a >16-block jump in one
        // frame says nothing about this frame's motion.
        let delta_d = curr.camera - prev.camera;
        if delta_d.length_squared() > 256.0 {
            st.prev = Some(curr);
            mod_redline_next::motionblur_state::reset_cooldown();
            return;
        }
        let delta = delta_d.as_vec3();
        let inv = curr.view_proj.inverse();
        if !inv.to_cols_array().iter().all(|v| v.is_finite()) {
            st.prev = Some(curr);
            return;
        }
        // CPU probe first: displacement decides both the deadzone
        // and the depth-retention arm, before any depth is touched.
        // Under `min_speed * 0.5` px/frame the smear is invisible.
        let disp = probe_px(
            prev.view_proj,
            inv,
            [delta.x, delta.y, delta.z],
            world.size,
        );
        let moving = disp > 0.0 && disp >= f32::from(snap.min_speed) * 0.5;
        if !mod_redline_next::motionblur_state::depth_requested() {
            // Depth was discarded this frame (retention still armed
            // down from idle): never sample it. Arm retention so the
            // next frame's depth is kept, and wake up clean — one
            // unblurred frame on motion resume.
            if moving {
                mod_redline_next::motionblur_state::arm_cooldown(10);
            }
            st.prev = Some(curr);
            return;
        }
        if moving {
            mod_redline_next::motionblur_state::arm_cooldown(10);
        } else {
            // Still: spend one frame of retention and skip the GPU.
            mod_redline_next::motionblur_state::tick_cooldown();
            st.prev = Some(curr);
            return;
        }

        if st
            .gpu
            .as_ref()
            .is_none_or(|g| g.format != world.color_format)
        {
            st.gpu = Some(build_gpu(world.device, world.color_format));
        }
        if st
            .copy
            .as_ref()
            .is_none_or(|c| c.size != world.size || c.format != world.color_format)
        {
            let texture = world.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Redline motion blur copy"),
                size: wgpu::Extent3d {
                    width: world.size[0],
                    height: world.size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: world.color_format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                // wgpu 31 (12-20) only; the nov22 branch omits this.
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            st.copy = Some(Copy {
                texture,
                view,
                size: world.size,
                format: world.color_format,
            });
        }
        // Cheap Arc clones, so no state borrow is held across the pass.
        let gpu = st.gpu.clone().expect("gpu built above");
        let copy = st.copy.clone().expect("copy built above");

        // Uniforms, by hand (no bytemuck): two column-major matrices,
        // camera delta, knobs, sizes; offsets mirror the WGSL struct.
        let samples = SAMPLE_COUNTS[(snap.samples_idx as usize).min(3)];
        let mut bytes = [0u8; 176];
        let mut off = 0usize;
        for v in inv.to_cols_array() {
            put_f32(&mut bytes, &mut off, v);
        }
        for v in prev.view_proj.to_cols_array() {
            put_f32(&mut bytes, &mut off, v);
        }
        put_f32(&mut bytes, &mut off, delta.x);
        put_f32(&mut bytes, &mut off, delta.y);
        put_f32(&mut bytes, &mut off, delta.z);
        // 100% intensity = 0.45x the one-frame displacement (trailing
        // taps from the sharp current frame; see the file header).
        put_f32(&mut bytes, &mut off, f32::from(snap.intensity) * 0.0045);
        put_f32(&mut bytes, &mut off, f32::from(snap.max_blur) * 0.01);
        put_u32(&mut bytes, &mut off, samples);
        put_u32(&mut bytes, &mut off, 0);
        put_u32(&mut bytes, &mut off, 0);
        put_f32(&mut bytes, &mut off, world.size[0] as f32);
        put_f32(&mut bytes, &mut off, world.size[1] as f32);
        put_f32(&mut bytes, &mut off, world.depth_size[0] as f32);
        put_f32(&mut bytes, &mut off, world.depth_size[1] as f32);
        debug_assert_eq!(off, 176);
        world.queue.write_buffer(&gpu.uniforms, 0, &bytes);

        // The frame target is the draw target, not sampleable: copy
        // the finished world out, blur from the copy, write back.
        world.encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: world.color,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: &copy.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: world.size[0],
                height: world.size[1],
                depth_or_array_layers: 1,
            },
        );

        // The depth view is borrowed per frame, so the bind group is
        // made per pass (layout, pipeline and copy texture are cached).
        let bind_group = world
            .device
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Redline motion blur"),
                layout: &gpu.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&copy.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&gpu.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(world.depth),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &gpu.uniforms,
                            offset: 0,
                            size: wgpu::BufferSize::new(UNIFORM_SIZE),
                        }),
                    },
                ],
            });
        {
            let mut pass =
                world
                    .encoder
                    .begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Redline motion blur"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: world.color_view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                // Every pixel is overwritten below:
                                // Clear (the engine's own choice for
                                // fullscreen overwrites) beats Load,
                                // which would re-read the framebuffer.
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        ..Default::default()
                    });
            pass.set_pipeline(&gpu.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        st.prev = Some(curr);
    });
}
