//! Tile rendering: debug-colored quads through a wgpu pipeline.

// World and screen coordinates are f32 by design; tile indices are bounded.
#![allow(clippy::cast_precision_loss)]

use std::mem::size_of;
use std::sync::Arc;

use terraria_core::{LiquidKind, Tile};
use terraria_world::world::World;
use winit::window::Window;

use crate::camera::{Camera, TILE_SIZE};

/// One colored vertex in world-pixel coordinates.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// World position in pixels.
    pub position: [f32; 2],
    /// RGBA color.
    pub color: [f32; 4],
}

impl Vertex {
    const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4];

    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &Self::ATTRIBUTES,
    };
}

/// Maximum vertices kept in the dynamic buffer.
const MAX_VERTICES: usize = 1_200_000;

/// Builds the visible tile quads.
#[must_use]
pub fn build_tile_vertices(world: &World, camera: &Camera) -> Vec<Vertex> {
    let range = camera.visible_tiles(world.width(), world.height());
    let mut vertices = Vec::with_capacity(range.len().saturating_mul(6));
    for y in range.min_y..range.max_y {
        for x in range.min_x..range.max_x {
            let Some(tile) = world.tile(x, y) else {
                continue;
            };
            let Some(color) = tile_color(tile) else {
                continue;
            };
            push_quad(&mut vertices, x, y, color);
        }
    }
    vertices
}

fn push_quad(out: &mut Vec<Vertex>, x: usize, y: usize, color: [f32; 4]) {
    let x0 = x as f32 * TILE_SIZE;
    let y0 = y as f32 * TILE_SIZE;
    let x1 = x0 + TILE_SIZE;
    let y1 = y0 + TILE_SIZE;
    let vertex = |position| Vertex { position, color };
    let top_left = vertex([x0, y0]);
    let top_right = vertex([x1, y0]);
    let bottom_left = vertex([x0, y1]);
    let bottom_right = vertex([x1, y1]);
    out.extend_from_slice(&[
        top_left,
        bottom_left,
        top_right,
        top_right,
        bottom_left,
        bottom_right,
    ]);
}

/// Debug color for a tile, or `None` for empty air.
#[must_use]
pub fn tile_color(tile: &Tile) -> Option<[f32; 4]> {
    if tile.liquid > 0 {
        let liquid = match tile.liquid_kind {
            LiquidKind::Water => [0.1, 0.3, 0.9, 1.0],
            LiquidKind::Lava => [0.95, 0.3, 0.05, 1.0],
            LiquidKind::Honey => [0.9, 0.7, 0.1, 1.0],
            LiquidKind::Shimmer => [0.8, 0.3, 0.9, 1.0],
            LiquidKind::None => [0.2, 0.2, 0.2, 1.0],
        };
        if tile.block == 0 {
            return Some(liquid);
        }
        let base = block_color(tile.block);
        return Some(mix(base, liquid, 0.35));
    }
    if tile.block != 0 {
        return Some(block_color(tile.block));
    }
    if tile.wall != 0 {
        let [r, g, b, _] = block_color(tile.wall.wrapping_add(4096));
        return Some([r * 0.35, g * 0.35, b * 0.35, 1.0]);
    }
    None
}

fn mix(a: [f32; 4], b: [f32; 4], amount: f32) -> [f32; 4] {
    [
        a[0] * (1.0 - amount) + b[0] * amount,
        a[1] * (1.0 - amount) + b[1] * amount,
        a[2] * (1.0 - amount) + b[2] * amount,
        1.0,
    ]
}

fn block_color(id: u16) -> [f32; 4] {
    let hue = (f32::from(id) * 0.618_033_95) % 1.0;
    let [r, g, b] = hsv_to_rgb(hue, 0.55, 0.85);
    [r, g, b, 1.0]
}

// Standard HSV conversion; the short names are the conventional notation.
#[allow(clippy::many_single_char_names)]
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i as i32 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniform {
    offset: [f32; 2],
    scale: [f32; 2],
}

/// Everything that can go wrong while creating or using the renderer.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    /// The window surface could not be created.
    #[error(transparent)]
    Surface(#[from] wgpu::CreateSurfaceError),
    /// No adapter matched the surface.
    #[error(transparent)]
    Adapter(#[from] wgpu::RequestAdapterError),
    /// The logical device could not be created.
    #[error(transparent)]
    Device(#[from] wgpu::RequestDeviceError),
    /// The surface has no default configuration.
    #[error("the graphics adapter cannot present to this window")]
    UnsupportedSurface,
    /// The surface could not provide a frame.
    #[error("surface acquisition failed: {0}")]
    SurfaceAcquisition(String),
}

/// wgpu state for one window.
pub struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    vertex_buffer: wgpu::Buffer,
}

impl Renderer {
    /// Creates a renderer for `window`.
    // One cohesive chain of GPU descriptors; splitting it would hide the
    // ordering dependencies between pipeline, layout and bind group.
    #[allow(clippy::too_many_lines)]
    pub fn new(window: Arc<Window>) -> Result<Self, RenderError> {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window)?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("terraria-rs device"),
                ..Default::default()
            }))?;
        let config = surface
            .get_default_config(&adapter, width, height)
            .ok_or(RenderError::UnsupportedSurface)?;
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("tile shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera uniform"),
            size: size_of::<CameraUniform>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let camera_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("camera layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera bind group"),
            layout: &camera_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("tile pipeline layout"),
            bind_group_layouts: &[Some(&camera_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("tile pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(Vertex::LAYOUT)],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tile vertices"),
            size: (MAX_VERTICES * size_of::<Vertex>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Ok(Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            camera_buffer,
            camera_bind_group,
            vertex_buffer,
        })
    }

    /// Reconfigures the surface after a resize.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    /// Draws one frame.
    pub fn render(&mut self, world: &World, camera: &Camera) -> Result<(), RenderError> {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(frame)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                    other => {
                        return Err(RenderError::SurfaceAcquisition(format!("{other:?}")));
                    }
                }
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(RenderError::SurfaceAcquisition("validation".to_owned()));
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let vertices = build_tile_vertices(world, camera);
        let count = vertices.len().min(MAX_VERTICES);
        if count > 0 {
            self.queue.write_buffer(
                &self.vertex_buffer,
                0,
                bytemuck::cast_slice(&vertices[..count]),
            );
        }
        let world_view = camera.world_view();
        let uniform = CameraUniform {
            offset: [world_view.x, world_view.y],
            scale: [2.0 / world_view.width, -2.0 / world_view.height],
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("tile encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("tile pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.03,
                            g: 0.05,
                            b: 0.1,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.draw(0..count as u32, 0..1);
        }
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: u16) -> Tile {
        Tile {
            block: id,
            ..Tile::default()
        }
    }

    #[test]
    fn air_has_no_color() {
        assert!(tile_color(&Tile::default()).is_none());
    }

    #[test]
    fn the_same_block_always_has_the_same_color() {
        assert_eq!(tile_color(&block(7)), tile_color(&block(7)));
    }

    #[test]
    fn a_visible_tile_becomes_one_quad() {
        let mut world = World::new(1, 1).unwrap();
        world.set_tile(0, 0, block(1));
        let camera = Camera::new(64, 64);
        let vertices = build_tile_vertices(&world, &camera);
        assert_eq!(vertices.len(), 6);
        let xs: Vec<f32> = vertices.iter().map(|vertex| vertex.position[0]).collect();
        assert_eq!(xs.iter().fold(f32::MAX, |a, b| a.min(*b)), 0.0);
        assert_eq!(xs.iter().fold(f32::MIN, |a, b| a.max(*b)), TILE_SIZE);
    }

    #[test]
    fn empty_air_is_not_emitted() {
        let world = World::new(2, 2).unwrap();
        let camera = Camera::new(64, 64);
        assert_eq!(build_tile_vertices(&world, &camera), Vec::<Vertex>::new());
    }
}
