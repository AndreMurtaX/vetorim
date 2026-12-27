//! Native offscreen stage. Rows are returned in top-down BGRA order.
use bytemuck::{Pod, Zeroable};
use vetorim_core::{HEIGHT, WIDTH};
use vetorim_vector::{Figure, GeometryCache};
use wgpu::{util::DeviceExt, *};

const FORMAT: TextureFormat = TextureFormat::Bgra8Unorm;
const SIZE: Extent3d = Extent3d {
    width: WIDTH as u32,
    height: HEIGHT as u32,
    depth_or_array_layers: 1,
};
const ROW: u32 = SIZE.width * 4;
const PITCH: u32 = ROW.div_ceil(COPY_BYTES_PER_ROW_ALIGNMENT) * COPY_BYTES_PER_ROW_ALIGNMENT;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    pos: [f32; 2],
    color: [u8; 4],
}

struct StageImage {
    background: u32,
    figures: Vec<Figure>,
    pixels: Vec<u8>,
}
pub struct Offscreen {
    geometry: GeometryCache,
    last: Option<StageImage>,
    #[cfg(test)]
    draws: usize,
    pub adapter: AdapterInfo,
    device: Device,
    queue: Queue,
    pipeline: RenderPipeline,
    image: Texture,
    readback: Buffer,
}

impl Offscreen {
    pub fn new() -> Result<Self, String> {
        #[cfg(target_os = "macos")]
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::METAL,
            ..Default::default()
        });
        #[cfg(not(target_os = "macos"))]
        let instance = Instance::default();
        let adapter =
            pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default()))
                .map_err(|e| e.to_string())?;
        #[cfg(target_os = "macos")]
        if adapter.get_info().backend != Backend::Metal {
            return Err("Expected a Metal adapter on macOS".into());
        }
        let (device, queue) =
            pollster::block_on(adapter.request_device(&DeviceDescriptor::default()))
                .map_err(|e| e.to_string())?;
        let shader = device.create_shader_module(include_wgsl!("stage.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Vetorim stage"),
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attr_array![0=>Float32x2,1=>Unorm8x4],
                }],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: FORMAT,
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let image = device.create_texture(&TextureDescriptor {
            label: Some("Vetorim stage"),
            size: SIZE,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let readback = device.create_buffer(&BufferDescriptor {
            label: Some("Stage pixels"),
            size: u64::from(PITCH * SIZE.height),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Ok(Self {
            geometry: GeometryCache::default(),
            last: None,
            #[cfg(test)]
            draws: 0,
            adapter: adapter.get_info(),
            device,
            queue,
            pipeline,
            image,
            readback,
        })
    }

    /// Never cache editor overlays. They are composed after the stage transfer.
    pub(super) fn stage(&mut self, background: u32, figures: &[Figure]) -> Result<&[u8], String> {
        if !self.last.as_ref().is_some_and(|previous| {
            previous.background == background && previous.figures == figures
        }) {
            let pixels = self.draw(background, figures)?;
            self.last = Some(StageImage {
                background,
                figures: figures.to_vec(),
                pixels,
            });
        }
        Ok(&self.last.as_ref().unwrap().pixels)
    }

    pub fn draw(&mut self, background: u32, figures: &[Figure]) -> Result<Vec<u8>, String> {
        let mesh = self.geometry.assemble(figures)?;
        #[cfg(test)]
        {
            self.draws += 1;
        }
        let vertices: Vec<_> = mesh
            .vertices
            .iter()
            .map(|&([x, y], rgb)| {
                let [a, r, g, b] = rgb.to_be_bytes();
                Vertex {
                    pos: [2. * x / WIDTH as f32 - 1., 1. - 2. * y / HEIGHT as f32],
                    color: [r, g, b, a],
                }
            })
            .collect();
        let view = self.image.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let [_, r, g, b] = background.to_be_bytes();
        let clear = Color {
            r: r as f64 / 255.,
            g: g as f64 / 255.,
            b: b as f64 / 255.,
            a: 1.,
        };
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Vetorim stage"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: Operations {
                        load: LoadOp::Clear(clear),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if !mesh.indices.is_empty() {
                let vb = self.device.create_buffer_init(&util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::cast_slice(&vertices),
                    usage: BufferUsages::VERTEX,
                });
                let ib = self.device.create_buffer_init(&util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::cast_slice(&mesh.indices),
                    usage: BufferUsages::INDEX,
                });
                pass.set_pipeline(&self.pipeline);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_index_buffer(ib.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);
            }
        }
        encoder.copy_texture_to_buffer(
            self.image.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(PITCH),
                    rows_per_image: None,
                },
            },
            SIZE,
        );
        let submission = self.queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        self.readback.slice(..).map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let wait = std::time::Duration::from_secs(5);
        if let Err(e) = self.device.poll(PollType::Wait {
            submission_index: Some(submission),
            timeout: Some(wait),
        }) {
            self.readback.unmap();
            return Err(format!("Stage readback failed: {e:?}"));
        }
        rx.try_recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let mut pixels = Vec::with_capacity((ROW * SIZE.height) as usize);
        {
            let bytes = self.readback.slice(..).get_mapped_range();
            for row in bytes.as_chunks::<{ PITCH as usize }>().0 {
                pixels.extend_from_slice(&row[..ROW as usize]);
            }
        }
        self.readback.unmap();
        Ok(pixels)
    }
}

#[test]
#[ignore = "requires a graphics adapter, run explicitly"]
fn stage_pixels() {
    use vetorim_core::{Point, Shape};
    let mut renderer = Offscreen::new().unwrap();
    println!(
        "Adapter: {} {:?} {:?}",
        renderer.adapter.name, renderer.adapter.device_type, renderer.adapter.backend
    );
    let shape = |shape, x, y, rgb| Figure {
        gradient: None,
        transform: None,
        alpha: 255,
        shape,
        pos: Point { x, y },
        size: Point { x: 100, y: 100 },
        rgb,
    };
    let pixels = renderer
        .draw(
            0x123456,
            &[
                shape(Shape::Rect, -10, 0, 0xff0000),
                shape(Shape::Ellipse, 20, 20, 0x00ff00),
                shape(Shape::Triangle, 100, 20, 0x0000ff),
            ],
        )
        .unwrap();
    assert_eq!(pixels.len(), (ROW * SIZE.height) as usize);
    let pixel = |x: usize, y: usize| {
        let i = y * ROW as usize + 4 * x;
        &pixels[i..i + 4]
    };
    assert_eq!(pixel(0, 0), [0, 0, 255, 255]);
    assert_eq!(pixel(20, 20), [0, 0, 255, 255]);
    assert_eq!(pixel(70, 70), [0, 255, 0, 255]);
    assert_eq!(pixel(150, 80), [255, 0, 0, 255]);
    assert_eq!(pixel(199, 20), [86, 52, 18, 255]);
    assert_eq!(pixel(899, 539), [86, 52, 18, 255]);
    let mut overlay = shape(Shape::Rect, 0, 0, 0xff0000);
    overlay.alpha = 128;
    let under = shape(Shape::Rect, 0, 0, 0x0000ff);
    assert_eq!(
        &renderer
            .stage(0, &[under.clone(), overlay.clone()])
            .unwrap()[..4],
        &[127, 0, 128, 255]
    );
    overlay.alpha = 0;
    assert_eq!(
        &renderer
            .stage(0, &[under.clone(), overlay.clone()])
            .unwrap()[..4],
        &[255, 0, 0, 255]
    );
    let mut turn = shape(Shape::Rect, 160, 20, 0x00ff00);
    turn.transform = vetorim_core::Affine::local(turn.pos, 90., 0.5, 1.);
    let pixels = renderer.draw(0, &[turn]).unwrap();
    let sample = |x: usize, y: usize| &pixels[(y * ROW as usize + x * 4)..][..4];
    assert_eq!(sample(65, 25), [0, 255, 0, 255]);
    assert_eq!(sample(65, 75), [0, 0, 0, 255]);
    assert_eq!(sample(165, 25), [0, 0, 0, 255]);
    let blank = renderer.draw(0x102030, &[]).unwrap();
    assert!(
        blank
            .as_chunks::<4>()
            .0
            .iter()
            .all(|c| *c == [48, 32, 16, 255])
    );
}

#[test]
#[ignore = "requires a graphics adapter"]
fn cached_stage() {
    use vetorim_core::{Point, Shape};
    let mut gpu = Offscreen::new().unwrap();
    let mut figures = vec![
        Figure {
            gradient: None,
            transform: None,
            alpha: 255,
            shape: Shape::Rect,
            pos: Point { x: 0, y: 0 },
            size: Point { x: 40, y: 40 },
            rgb: 0xff0000,
        };
        2
    ];
    figures[1].rgb = 0x00ff00;
    for _ in 0..20 {
        assert_eq!(&gpu.stage(0, &figures).unwrap()[..4], &[0, 255, 0, 255]);
    }
    assert_eq!(gpu.draws, 1);
    figures.swap(0, 1);
    assert_eq!(&gpu.stage(0, &figures).unwrap()[..4], &[0, 0, 255, 255]);
    figures[1].pos.x = 10;
    assert_eq!(&gpu.stage(0, &figures).unwrap()[..4], &[0, 255, 0, 255]);
    figures[0].rgb = 0x0000ff;
    assert_eq!(&gpu.stage(0, &figures).unwrap()[..4], &[255, 0, 0, 255]);
    figures[0].size.x = 0;
    assert!(gpu.stage(0, &figures).is_err());
    assert_eq!(&gpu.stage(0, &figures[1..]).unwrap()[..4], &[0, 0, 0, 255]);
    assert_eq!(
        &gpu.stage(0x112233, &figures[1..]).unwrap()[..4],
        &[51, 34, 17, 255]
    );
    assert_eq!(gpu.draws, 6);
}
