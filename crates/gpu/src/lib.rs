//! The graphics card backend. Three small passes: the world at game resolution, lamp light at
//! game resolution, then both enlarged onto the target with the interface drawn on top at
//! full density. Written to redo as little as possible: textures upload only what changed.
use art::{canvas::Img, draw::*};
use wgpu::util::DeviceExt;
use wgpu::*;

#[repr(C)]
#[derive(Copy, Clone)]
struct View {
    size: [f32; 2],
    scale: f32,
    lit: u32,
    ambient: [f32; 4],
    srgb: u32,
    steps: f32,
    pad: [u32; 2],
}

fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    // Quad, Light, View and u32 are repr(C) with no padding
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

struct Buf {
    b: Buffer,
    cap: u64,
}
impl Buf {
    fn new(d: &Device, cap: u64) -> Buf {
        Buf {
            b: d.create_buffer(&BufferDescriptor {
                label: None,
                size: cap,
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            cap,
        }
    }
    fn set(&mut self, d: &Device, q: &Queue, v: &[u8]) {
        if v.len() as u64 > self.cap {
            *self = Buf::new(d, (v.len() as u64).next_power_of_two())
        }
        if !v.is_empty() {
            q.write_buffer(&self.b, 0, v)
        }
    }
}

/// Offscreen surfaces at game resolution.
struct Stage {
    size: (u32, u32),
    world: TextureView,
    lamps: TextureView,
    bind: BindGroup,
}

/// The graphics card, with the three passes described in docs/ARCHITECTURE.md.
pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    pub info: AdapterInfo,
    format: TextureFormat,
    small: Buffer,
    large: Buffer,
    /// The interface, which has a size of its own.
    over: Buffer,
    atlas: Texture,
    ground: Texture,
    ground_id: Option<u64>,
    sheets: BindGroupLayout,
    picture: BindGroupLayout,
    binds: [BindGroup; 3],
    quads: RenderPipeline,
    lamps: RenderPipeline,
    enlarge: RenderPipeline,
    ui: RenderPipeline,
    stage: Option<Stage>,
    vq: Buf,
    vl: Buf,
}

pub fn instance() -> Instance {
    Instance::new(InstanceDescriptor::new_without_display_handle_from_env())
}

const SCREEN: TextureFormat = TextureFormat::Bgra8Unorm;

impl Gpu {
    /// Prefers the integrated, frugal adapter: this game would leave a big one idling.
    pub fn new(inst: &Instance, surface: Option<&Surface>, software: bool) -> Result<Gpu, String> {
        let ad = pollster::block_on(inst.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::LowPower,
            compatible_surface: surface,
            force_fallback_adapter: software,
        }))
        .map_err(|e| e.to_string())?;
        let format = match surface {
            // plain formats first: colours here are already the ones to show
            Some(s) => {
                let f = s.get_capabilities(&ad).formats;
                *f.iter()
                    .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
                    .or(f.iter().find(|f| f.is_srgb()))
                    .or(f.first())
                    .ok_or("this adapter can't draw to the window")?
            }
            None => SCREEN,
        };
        let limits = Limits::downlevel_defaults().using_resolution(ad.limits());
        let (device, queue) = pollster::block_on(ad.request_device(&DeviceDescriptor {
            label: Some("wickmere"),
            required_limits: limits,
            memory_hints: MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let sh = device.create_shader_module(ShaderModuleDescriptor {
            label: None,
            source: ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let tex = |i| BindGroupLayoutEntry {
            binding: i,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: false },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let uni = BindGroupLayoutEntry {
            binding: 0,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let sheets = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[uni, tex(1), tex(2)] });
        let picture = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[tex(0), tex(1)] });
        let flat = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&sheets)],
            immediate_size: 0,
        });
        let both = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&sheets), Some(&picture)],
            immediate_size: 0,
        });
        let qa = vertex_attr_array![0 => Sint16x4, 1 => Sint16x4, 2 => Uint32, 3 => Uint32];
        let la = vertex_attr_array![0 => Sint16x4, 1 => Uint32];
        let qb = [VertexBufferLayout {
            array_stride: std::mem::size_of::<Quad>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &qa,
        }];
        let lb = [VertexBufferLayout {
            array_stride: std::mem::size_of::<Light>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &la,
        }];
        let pipe = |l: &PipelineLayout, v: &str, f: &str, buffers: &[VertexBufferLayout], format, blend, topology| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(f),
                layout: Some(l),
                vertex: VertexState { module: &sh, entry_point: Some(v), compilation_options: Default::default(), buffers },
                primitive: PrimitiveState { topology, ..Default::default() },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &sh,
                    entry_point: Some(f),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState { format, blend, write_mask: ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let over = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let sum = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
        let strip = PrimitiveTopology::TriangleStrip;
        let quads = pipe(&flat, "quad", "paint", &qb, SCREEN, over, strip);
        let ui = pipe(&flat, "quad", "paint", &qb, format, over, strip);
        let lamps =
            pipe(&flat, "lamp", "shine", &lb, TextureFormat::Rgba16Float, Some(BlendState { color: sum, alpha: sum }), strip);
        let enlarge = pipe(&both, "whole", "enlarge", &[], format, None, PrimitiveTopology::TriangleList);
        let ub = || {
            device.create_buffer_init(&util::BufferInitDescriptor {
                label: None,
                contents: &[0; std::mem::size_of::<View>()],
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            })
        };
        let (small, large, over) = (ub(), ub(), ub());
        let atlas = sheet(&device, ATLAS as u32, ATLAS as u32);
        let ground = sheet(&device, 16, 16);
        let binds = [&small, &large, &over].map(|b| bind(&device, &sheets, b, &atlas, &ground));
        let (vq, vl) = (Buf::new(&device, 1 << 16), Buf::new(&device, 1 << 11));
        Ok(Gpu {
            info: ad.get_info(),
            device,
            queue,
            format,
            small,
            large,
            over,
            atlas,
            ground,
            ground_id: None,
            sheets,
            picture,
            binds,
            quads,
            lamps,
            enlarge,
            ui,
            stage: None,
            vq,
            vl,
        })
    }
    pub fn format(&self) -> TextureFormat {
        self.format
    }

    /// Settings for a window of this size.
    pub fn surface_config(&self, w: u32, h: u32) -> SurfaceConfiguration {
        let m = self.device.limits().max_texture_dimension_2d;
        SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: self.format,
            width: w.clamp(1, m),
            height: h.clamp(1, m),
            present_mode: PresentMode::Fifo,
            desired_maximum_frame_latency: 1,
            alpha_mode: CompositeAlphaMode::Auto,
            view_formats: vec![],
        }
    }

    /// Bring textures up to date. Takes the atlas's list of changed regions.
    pub fn upload(&mut self, atlas: &mut Atlas, ground: &Img, ground_id: u64) {
        let put = |q: &Queue, t: &Texture, im: &Img, r: Sp| {
            let from = r.y as usize * im.w as usize + r.x as usize;
            q.write_texture(
                TexelCopyTextureInfo {
                    texture: t,
                    mip_level: 0,
                    origin: Origin3d { x: r.x as u32, y: r.y as u32, z: 0 },
                    aspect: TextureAspect::All,
                },
                bytes(&im.px[from..]),
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(im.w as u32 * 4), rows_per_image: None },
                Extent3d { width: r.w as u32, height: r.h as u32, depth_or_array_layers: 1 },
            );
        };
        let d = std::mem::take(&mut atlas.dirty);
        if d.len() > 200 {
            put(
                &self.queue,
                &self.atlas,
                &atlas.img,
                Sp { x: 0, y: 0, w: ATLAS as i16, h: (atlas.used() * ATLAS as f32).ceil().min(ATLAS as f32) as i16 },
            )
        } else {
            for r in d {
                put(&self.queue, &self.atlas, &atlas.img, r)
            }
        }
        if self.ground_id != Some(ground_id) {
            self.ground_id = Some(ground_id);
            if (self.ground.width(), self.ground.height()) != (ground.w as u32, ground.h as u32) {
                self.ground = sheet(&self.device, ground.w as u32, ground.h as u32);
                self.binds = [&self.small, &self.large, &self.over]
                    .map(|b| bind(&self.device, &self.sheets, b, &self.atlas, &self.ground));
            }
            put(&self.queue, &self.ground, ground, Sp { x: 0, y: 0, w: ground.w as i16, h: ground.h as i16 });
        }
    }

    /// Draw a frame onto `to`, which is `w`x`h` screen pixels.
    pub fn draw(&mut self, f: &Frame, to: &TextureView, w: u32, h: u32) {
        let size = (f.w as u32, f.h as u32);
        if self.stage.as_ref().is_none_or(|s| s.size != size) {
            self.stage = Some(self.stage_of(size))
        }
        let rgb = |c: u32| [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0];
        let v = View {
            size: [size.0 as f32, size.1 as f32],
            scale: 1.0,
            lit: f.lit() as u32,
            ambient: rgb(f.ambient),
            srgb: 0,
            steps: LIGHT_STEPS,
            pad: [0; 2],
        };
        self.queue.write_buffer(&self.small, 0, bytes(&[v]));
        for (b, k) in [(&self.large, f.scale), (&self.over, f.ui_scale)] {
            let v = View { size: [w as f32, h as f32], scale: k.max(1) as f32, srgb: self.format.is_srgb() as u32, ..v };
            self.queue.write_buffer(b, 0, bytes(&[v]))
        }
        let mut all = Vec::with_capacity(f.world.len() + f.ui.len());
        all.extend_from_slice(&f.world);
        all.extend_from_slice(&f.ui);
        self.vq.set(&self.device, &self.queue, bytes(&all));
        self.vl.set(&self.device, &self.queue, bytes(&f.lights));
        let st = self.stage.as_ref().unwrap();
        let mut e = self.device.create_command_encoder(&Default::default());
        fn pass<'a>(e: &'a mut CommandEncoder, view: &TextureView, c: Color) -> RenderPass<'a> {
            e.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: LoadOp::Clear(c), store: StoreOp::Store },
                })],
                ..Default::default()
            })
        }
        {
            let mut p = pass(&mut e, &st.world, Color { r: 20.0 / 255.0, g: 15.0 / 255.0, b: 28.0 / 255.0, a: 1.0 });
            p.set_pipeline(&self.quads);
            p.set_bind_group(0, &self.binds[0], &[]);
            p.set_vertex_buffer(0, self.vq.b.slice(..));
            p.draw(0..4, 0..f.world.len() as u32);
        }
        if !f.lights.is_empty() {
            let mut p = pass(&mut e, &st.lamps, Color::TRANSPARENT);
            p.set_pipeline(&self.lamps);
            p.set_bind_group(0, &self.binds[0], &[]);
            p.set_vertex_buffer(0, self.vl.b.slice(..));
            p.draw(0..4, 0..f.lights.len() as u32);
            drop(p);
        } else if f.lit() {
            drop(pass(&mut e, &st.lamps, Color::TRANSPARENT))
        }
        {
            let mut p = pass(&mut e, to, Color::BLACK);
            p.set_pipeline(&self.enlarge);
            p.set_bind_group(0, &self.binds[1], &[]);
            p.set_bind_group(1, &st.bind, &[]);
            p.draw(0..3, 0..1);
            p.set_pipeline(&self.ui);
            p.set_bind_group(0, &self.binds[2], &[]);
            p.set_vertex_buffer(0, self.vq.b.slice(..));
            p.draw(0..4, f.world.len() as u32..all.len() as u32);
        }
        self.queue.submit([e.finish()]);
    }

    /// The textures that the world and the lamps are drawn on, before they are enlarged to fill the window.
    fn stage_of(&self, size: (u32, u32)) -> Stage {
        let t = |format| {
            self.device
                .create_texture(&TextureDescriptor {
                    label: None,
                    size: Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let (world, lamps) = (t(SCREEN), t(TextureFormat::Rgba16Float));
        let bind = self.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.picture,
            entries: &[
                BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&world) },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&lamps) },
            ],
        });
        Stage { size, world, lamps, bind }
    }

    /// Draw and read the result back: for tests and screenshots.
    pub fn picture(&mut self, f: &Frame, w: u32, h: u32) -> Img {
        let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let t = self.device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: self.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        self.draw(f, &t.create_view(&Default::default()), w, h);
        let row = (w * 4).next_multiple_of(256);
        let b = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            t.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &b,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            size,
        );
        self.queue.submit([e.finish()]);
        b.slice(..).map_async(MapMode::Read, |r| r.expect("readback"));
        self.device.poll(PollType::wait_indefinitely()).expect("device lost");
        let d = b.slice(..).get_mapped_range();
        let mut im = Img::new(w as i32, h as i32);
        for y in 0..h as usize {
            for x in 0..w as usize {
                let k = y * row as usize + x * 4;
                im.px[y * w as usize + x] = 0xff00_0000 | (d[k + 2] as u32) << 16 | (d[k + 1] as u32) << 8 | d[k] as u32
            }
        }
        im
    }
}
fn sheet(d: &Device, w: u32, h: u32) -> Texture {
    d.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Bgra8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    })
}
fn bind(d: &Device, l: &BindGroupLayout, u: &Buffer, a: &Texture, g: &Texture) -> BindGroup {
    let (a, g) = (a.create_view(&Default::default()), g.create_view(&Default::default()));
    d.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: l,
        entries: &[
            BindGroupEntry { binding: 0, resource: u.as_entire_binding() },
            BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&a) },
            BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&g) },
        ],
    })
}
