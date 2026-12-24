//! Textured tile rendering through a wgpu pipeline.
//!
//! Each visible block or wall id resolves to one XNB texture. Vertices are
//! grouped by texture so a frame is a small number of draw calls, one per
//! visible sprite sheet. Missing textures fall back to a white 1×1 texture
//! tinted by a deterministic debug color.

// World and screen coordinates are f32 by design; tile indices are bounded.
#![allow(clippy::cast_precision_loss)]

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::mem::size_of;
use std::path::Path;
use std::sync::Arc;

use terraria_assets::{Asset, AssetCache};
use terraria_core::{LiquidKind, Rect, Tile};
use terraria_world::lighting::Lighting;
use terraria_world::world::World;
use winit::window::Window;

use crate::camera::{Camera, TILE_SIZE};

/// Sampled content size of one sprite frame.
const FRAME: f32 = 16.0;
/// Distance between frame origins: 16 px content plus 2 px padding.
const SHEET_CELL: f32 = 18.0;
/// Maximum vertices kept in the dynamic buffer (about 64 MiB).
const MAX_VERTICES: usize = 2_000_000;

/// One textured vertex in world-pixel coordinates.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// World position in pixels.
    pub position: [f32; 2],
    /// Normalized texture coordinate.
    pub uv: [f32; 2],
    /// RGBA tint multiplied with the sampled texel.
    pub color: [f32; 4],
}

impl Vertex {
    const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];

    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &Self::ATTRIBUTES,
    };
}

/// A flat-colored rectangle drawn over the world (player, NPCs, projectiles).
#[derive(Debug, Clone, Copy)]
pub struct Overlay {
    /// Rectangle in world pixels.
    pub bounds: Rect,
    /// RGBA tint.
    pub color: [f32; 4],
}

/// Texture sheet of an entity sprite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SpriteKey {
    /// Terraria NPC texture id (`Images/NPC_<id>.xnb`).
    Npc(u16),
    /// Player part texture stem, such as `Player_Body_0`.
    PlayerPart(&'static str),
    /// Terraria item texture id (`Images/Item_<id>.xnb`).
    Item(u16),
    /// Terraria projectile texture id (`Images/Projectile_<id>.xnb`).
    Projectile(u16),
    /// Any other texture stem under `Images/`.
    Misc(&'static str),
}

impl SpriteKey {
    fn path(self) -> String {
        match self {
            Self::Npc(id) => format!("Images/NPC_{id}.xnb"),
            Self::PlayerPart(stem) | Self::Misc(stem) => format!("Images/{stem}.xnb"),
            Self::Item(id) => format!("Images/Item_{id}.xnb"),
            Self::Projectile(id) => format!("Images/Projectile_{id}.xnb"),
        }
    }
}

/// A textured entity sprite drawn over the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntitySprite {
    /// Texture sheet this sprite samples.
    pub texture: SpriteKey,
    /// Destination rectangle in world pixels.
    pub bounds: Rect,
    /// Source frame inside the texture sheet, in texture pixels; `None`
    /// draws the whole texture.
    pub source: Option<Rect>,
    /// Mirror horizontally when the entity faces left.
    pub flip_x: bool,
    /// RGBA tint (lighting and damage flashes).
    pub tint: [f32; 4],
    /// Draw the texture at its natural pixel size, centered in `bounds`.
    pub natural_size: bool,
    /// Clockwise rotation in radians around `pivot`.
    pub rotation: f32,
    /// Rotation center in world pixels.
    pub pivot: (f32, f32),
}

/// An item texture drawn in screen space.
#[derive(Debug, Clone, Copy)]
pub struct ItemIcon {
    /// Terraria item texture id (`Images/Item_<id>.xnb`).
    pub texture_id: u16,
    /// Destination rectangle in screen pixels.
    pub bounds: Rect,
}

/// A string drawn in screen space.
#[derive(Debug, Clone)]
pub struct TextOverlay {
    /// Text to draw.
    pub text: String,
    /// Left edge in screen pixels.
    pub x: f32,
    /// Top edge in screen pixels.
    pub y: f32,
    /// Uniform scale.
    pub scale: f32,
    /// RGBA tint.
    pub color: [f32; 4],
}

/// One glyph in the font atlas.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Glyph {
    source_x: f32,
    source_y: f32,
    width: f32,
    height: f32,
    offset_x: f32,
    offset_y: f32,
    advance: f32,
}

/// First font page plus the ASCII glyph metrics.
struct FontAtlas {
    entry: TextureEntry,
    glyphs: HashMap<char, Glyph>,
    default_character: char,
    line_spacing: f32,
}

/// A laid-out glyph quad.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TextQuad {
    glyph: Glyph,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

/// Texture selected for a tile layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum TextureKey {
    Wall(u16),
    Block(u16),
    TreeTop(u8),
    TreeBranch(u8),
    Background(u16),
    Cloud(u16),
    Liquid,
}

impl TextureKey {
    fn path(self) -> String {
        match self {
            Self::Wall(id) => format!("Images/Wall_{id}.xnb"),
            Self::Block(id) => format!("Images/Tiles_{id}.xnb"),
            Self::TreeTop(style) => format!("Images/Tree_Tops_{style}.xnb"),
            Self::TreeBranch(style) => format!("Images/Tree_Branches_{style}.xnb"),
            Self::Background(id) => format!("Images/Background_{id}.xnb"),
            Self::Cloud(id) => format!("Images/Cloud_{id}.xnb"),
            Self::Liquid => String::new(),
        }
    }

    fn tint(self) -> [f32; 4] {
        match self {
            Self::Wall(_) => [0.55, 0.55, 0.55, 1.0],
            Self::Block(_)
            | Self::TreeTop(_)
            | Self::TreeBranch(_)
            | Self::Background(_)
            | Self::Cloud(_) => [1.0, 1.0, 1.0, 1.0],
            Self::Liquid => [0.1, 0.3, 0.9, 0.55],
        }
    }

    fn debug_tint(self) -> [f32; 4] {
        match self {
            Self::Wall(id) => {
                let [r, g, b, _] = block_color(id.wrapping_add(4096));
                [r * 0.35, g * 0.35, b * 0.35, 1.0]
            }
            Self::Block(id) => block_color(id),
            Self::TreeTop(_) | Self::TreeBranch(_) => [0.2, 0.8, 0.2, 1.0],
            Self::Background(_) => [0.4, 0.5, 0.9, 1.0],
            Self::Cloud(_) => [0.9, 0.9, 0.9, 1.0],
            Self::Liquid => [0.1, 0.3, 0.9, 0.55],
        }
    }
}

/// Size and tint used to build a textured quad.
#[derive(Debug, Clone, Copy)]
struct TextureInfo {
    width: u32,
    height: u32,
    tint: [f32; 4],
}

/// A GPU texture and the bind group that samples it.
#[derive(Debug)]
struct TextureEntry {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    width: u32,
    height: u32,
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
    /// A frame produced more geometry than the vertex buffer can hold.
    #[error("frame needs {0} vertices, above the buffer limit")]
    TooManyVertices(usize),
    /// The HUD font could not be loaded.
    #[error("font error: {0}")]
    Font(String),
    /// GPU readback failed.
    #[error("readback failed: {0}")]
    Readback(String),
    /// The screenshot could not be written.
    #[error("screenshot save failed: {0}")]
    Save(String),
    /// The surface format cannot be converted to RGBA8.
    #[error("unsupported surface format {0:?}")]
    UnsupportedFormat(wgpu::TextureFormat),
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
    ui_camera_buffer: wgpu::Buffer,
    ui_camera_bind_group: wgpu::BindGroup,
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    fallback: TextureEntry,
    font: FontAtlas,
    textures: HashMap<TextureKey, TextureEntry>,
    missing: HashSet<TextureKey>,
    item_textures: HashMap<u16, TextureEntry>,
    missing_item_textures: HashSet<u16>,
    sprite_textures: HashMap<SpriteKey, TextureEntry>,
    missing_sprite_textures: HashSet<SpriteKey>,
    assets: AssetCache,
    vertex_buffer: wgpu::Buffer,
    last_draw_calls: usize,
    sky_color: [f32; 3],
    sky_gradient: ([f32; 4], [f32; 4]),
    background_tint: [f32; 3],
    star_alpha: f32,
    cloud_tint: [f32; 4],
    rain: f32,
    rain_time: f32,
    wind: f32,
    tree_styles: TreeStyles,
}

impl Renderer {
    /// Creates a renderer for `window`, loading textures from `assets`.
    // One cohesive chain of GPU descriptors; splitting it would hide the
    // ordering dependencies between pipeline, layouts and bind groups.
    #[allow(clippy::too_many_lines)]
    pub fn new(window: Arc<Window>, mut assets: AssetCache) -> Result<Self, RenderError> {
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
        let ui_camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui camera uniform"),
            size: size_of::<CameraUniform>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ui_camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui camera bind group"),
            layout: &camera_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ui_camera_buffer.as_entire_binding(),
            }],
        });
        queue.write_buffer(
            &ui_camera_buffer,
            0,
            bytemuck::bytes_of(&CameraUniform {
                // UI coordinates start at the top-left corner.
                offset: [width as f32 / 2.0, height as f32 / 2.0],
                scale: [2.0 / width as f32, -2.0 / height as f32],
            }),
        );
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("tile sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("tile pipeline layout"),
            bind_group_layouts: &[Some(&camera_layout), Some(&texture_layout)],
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

        let fallback = Self::create_texture_entry(
            &device,
            &queue,
            &texture_layout,
            &sampler,
            &[255, 255, 255, 255],
            1,
            1,
        );
        let font = load_font(&mut assets, &device, &queue, &texture_layout, &sampler)?;
        Ok(Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            camera_buffer,
            camera_bind_group,
            ui_camera_buffer,
            ui_camera_bind_group,
            texture_layout,
            sampler,
            fallback,
            font,
            textures: HashMap::new(),
            missing: HashSet::new(),
            item_textures: HashMap::new(),
            missing_item_textures: HashSet::new(),
            sprite_textures: HashMap::new(),
            missing_sprite_textures: HashSet::new(),
            assets,
            vertex_buffer,
            last_draw_calls: 0,
            sky_color: [0.03, 0.05, 0.1],
            sky_gradient: ([0.02, 0.03, 0.08, 1.0], [0.03, 0.05, 0.1, 1.0]),
            background_tint: [1.0; 3],
            star_alpha: 0.0,
            cloud_tint: [1.0; 4],
            rain: 0.0,
            rain_time: 0.0,
            wind: 0.0,
            tree_styles: TreeStyles::default(),
        })
    }

    /// Number of cached sprite textures and textures that could not be loaded.
    #[must_use]
    pub fn texture_stats(&self) -> (usize, usize) {
        (self.textures.len(), self.missing.len())
    }

    /// Number of cached item icons and icons that could not be loaded.
    #[must_use]
    pub fn item_texture_stats(&self) -> (usize, usize) {
        (self.item_textures.len(), self.missing_item_textures.len())
    }

    /// Draw calls issued by the last frame.
    #[must_use]
    pub fn last_draw_calls(&self) -> usize {
        self.last_draw_calls
    }

    /// Sets the background color drawn behind the world.
    pub fn set_sky_color(&mut self, color: [f32; 3]) {
        self.sky_color = color;
    }

    /// Sets the saved tree-top styles used to pick canopy sheets.
    pub fn set_tree_styles(&mut self, styles: TreeStyles) {
        self.tree_styles = styles;
    }

    /// Sets the opacity of the star field.
    pub fn set_star_alpha(&mut self, alpha: f32) {
        self.star_alpha = alpha;
    }

    /// Sets the tint multiplied into the cloud sprites.
    pub fn set_cloud_tint(&mut self, tint: [f32; 4]) {
        self.cloud_tint = tint;
    }

    /// Sets the rain intensity in `0..=1`, its animation clock and the wind.
    pub fn set_rain(&mut self, intensity: f32, time: f32, wind: f32) {
        self.rain = intensity.clamp(0.0, 1.0);
        self.rain_time = time;
        self.wind = wind;
    }

    /// Sets the tint multiplied into the parallax background layers.
    pub fn set_background_tint(&mut self, tint: [f32; 3]) {
        self.background_tint = tint;
    }

    /// Sets the zenith and horizon colors of the sky gradient.
    pub fn set_sky_gradient(&mut self, (zenith, horizon): ([f32; 3], [f32; 3])) {
        self.sky_gradient = (
            [zenith[0], zenith[1], zenith[2], 1.0],
            [horizon[0], horizon[1], horizon[2], 1.0],
        );
    }

    /// Reconfigures the surface after a resize.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.queue.write_buffer(
            &self.ui_camera_buffer,
            0,
            bytemuck::bytes_of(&CameraUniform {
                // UI coordinates start at the top-left corner.
                offset: [width as f32 / 2.0, height as f32 / 2.0],
                scale: [2.0 / width as f32, -2.0 / height as f32],
            }),
        );
    }

    /// Draws one frame to the window surface.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        world: &World,
        camera: &Camera,
        overlays: &[Overlay],
        sprites: &[EntitySprite],
        ui_sprites: &[EntitySprite],
        ui: &[Overlay],
        icons: &[ItemIcon],
        text: &[TextOverlay],
        lighting: &Lighting,
        carried_light: Option<(f32, f32)>,
    ) -> Result<(), RenderError> {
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
        self.draw(
            &view,
            world,
            camera,
            overlays,
            sprites,
            ui_sprites,
            ui,
            icons,
            text,
            lighting,
            carried_light,
        )?;
        self.queue.present(frame);
        Ok(())
    }

    // One ordered draw sequence shared by the window and screenshot paths.
    #[allow(clippy::too_many_lines, clippy::too_many_arguments)]
    fn draw(
        &mut self,
        view: &wgpu::TextureView,
        world: &World,
        camera: &Camera,
        overlays: &[Overlay],
        sprites: &[EntitySprite],
        ui_sprites: &[EntitySprite],
        ui: &[Overlay],
        icons: &[ItemIcon],
        text: &[TextOverlay],
        lighting: &Lighting,
        carried_light: Option<(f32, f32)>,
    ) -> Result<(), RenderError> {
        self.ensure_visible_textures(world, camera);
        self.ensure_item_textures(icons);
        self.ensure_sprite_textures(sprites);
        self.ensure_sprite_textures(ui_sprites);
        let infos = self.texture_infos(world, camera);
        let groups = build_grouped_vertices(
            world,
            camera,
            &infos,
            Some(lighting),
            carried_light,
            &self.tree_styles,
        );
        // The sky gradient and parallax layers are drawn first, under the
        // world, in screen space.
        let mut vertices = Vec::new();
        push_gradient(
            &mut vertices,
            0.0,
            0.0,
            self.config.width as f32,
            self.config.height as f32,
            self.sky_gradient.0,
            self.sky_gradient.1,
        );
        let background_range = 0..vertices.len() as u32;
        let mut background_draws = Vec::new();
        push_backgrounds(
            &mut vertices,
            &infos,
            camera,
            self.background_tint,
            &mut background_draws,
        );
        // Stars sit in front of the parallax layers, like in the original.
        let star_start = vertices.len() as u32;
        push_stars(&mut vertices, camera, self.star_alpha);
        let star_range = star_start..vertices.len() as u32;
        let mut cloud_draws = Vec::new();
        push_clouds(
            &mut vertices,
            &infos,
            camera,
            self.cloud_tint,
            self.wind,
            &mut cloud_draws,
        );
        let mut draws = Vec::new();
        for (key, mut group) in groups {
            let start = vertices.len() as u32;
            vertices.append(&mut group);
            let end = vertices.len() as u32;
            draws.push((key, start..end));
        }
        // Entity sprites sit in world space over the tiles, grouped by sheet.
        let mut sprite_draws = Vec::new();
        for (key, mut group) in build_sprite_vertices(sprites, |key| {
            self.sprite_textures
                .get(&key)
                .map(|entry| (entry.width, entry.height))
        }) {
            let start = vertices.len() as u32;
            vertices.append(&mut group);
            let end = vertices.len() as u32;
            sprite_draws.push((key, start..end));
        }
        // Rain falls in front of the world, like in the original.
        let rain_start = vertices.len() as u32;
        push_rain(&mut vertices, camera, self.rain, self.rain_time, self.wind);
        let rain_range = rain_start..vertices.len() as u32;
        // Screen-space sprites (UI frames) sit under the HUD.
        let mut ui_sprite_draws = Vec::new();
        for (key, mut group) in build_sprite_vertices(ui_sprites, |key| {
            self.sprite_textures
                .get(&key)
                .map(|entry| (entry.width, entry.height))
        }) {
            let start = vertices.len() as u32;
            vertices.append(&mut group);
            let end = vertices.len() as u32;
            ui_sprite_draws.push((key, start..end));
        }
        let overlay_range = if overlays.is_empty() {
            None
        } else {
            let start = vertices.len() as u32;
            for overlay in overlays {
                let info = TextureInfo {
                    width: 1,
                    height: 1,
                    tint: overlay.color,
                };
                push_rect(
                    &mut vertices,
                    overlay.bounds.x,
                    overlay.bounds.y,
                    overlay.bounds.right(),
                    overlay.bounds.bottom(),
                    &info,
                    0.0,
                    0.0,
                );
            }
            Some(start..vertices.len() as u32)
        };
        let ui_range = if ui.is_empty() {
            None
        } else {
            let start = vertices.len() as u32;
            for overlay in ui {
                let info = TextureInfo {
                    width: 1,
                    height: 1,
                    tint: overlay.color,
                };
                push_rect(
                    &mut vertices,
                    overlay.bounds.x,
                    overlay.bounds.y,
                    overlay.bounds.right(),
                    overlay.bounds.bottom(),
                    &info,
                    0.0,
                    0.0,
                );
            }
            Some(start..vertices.len() as u32)
        };
        let mut icon_draws = Vec::new();
        if !icons.is_empty() {
            let mut groups: BTreeMap<u16, Vec<Vertex>> = BTreeMap::new();
            for icon in icons {
                let Some(entry) = self.item_textures.get(&icon.texture_id) else {
                    continue;
                };
                let destination = fit_rect(icon.bounds, entry.width as f32, entry.height as f32);
                let group = groups.entry(icon.texture_id).or_default();
                push_sprite(
                    group,
                    destination.x,
                    destination.y,
                    destination.right(),
                    destination.bottom(),
                    entry.width as f32,
                    entry.height as f32,
                    0.0,
                    0.0,
                    entry.width as f32,
                    entry.height as f32,
                    false,
                    [1.0, 1.0, 1.0, 1.0],
                );
            }
            for (id, mut group) in groups {
                let start = vertices.len() as u32;
                vertices.append(&mut group);
                let end = vertices.len() as u32;
                icon_draws.push((id, start..end));
            }
        }
        let text_range = if text.is_empty() {
            None
        } else {
            let start = vertices.len() as u32;
            for overlay in text {
                for quad in layout_text(
                    &self.font.glyphs,
                    self.font.default_character,
                    self.font.line_spacing,
                    &overlay.text,
                    overlay.x,
                    overlay.y,
                    overlay.scale,
                ) {
                    push_sprite(
                        &mut vertices,
                        quad.x0,
                        quad.y0,
                        quad.x1,
                        quad.y1,
                        self.font.entry.width as f32,
                        self.font.entry.height as f32,
                        quad.glyph.source_x,
                        quad.glyph.source_y,
                        quad.glyph.width,
                        quad.glyph.height,
                        false,
                        overlay.color,
                    );
                }
            }
            Some(start..vertices.len() as u32)
        };
        if vertices.len() > MAX_VERTICES {
            return Err(RenderError::TooManyVertices(vertices.len()));
        }
        self.last_draw_calls = 1
            + background_draws.len()
            + usize::from(!star_range.is_empty())
            + cloud_draws.len()
            + usize::from(!rain_range.is_empty())
            + draws.len()
            + sprite_draws.len()
            + ui_sprite_draws.len()
            + usize::from(overlay_range.is_some())
            + usize::from(ui_range.is_some())
            + icon_draws.len()
            + usize::from(text_range.is_some());
        if !vertices.is_empty() {
            self.queue
                .write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
        let world_view = camera.world_view();
        let (center_x, center_y) = camera.center();
        let uniform = CameraUniform {
            // The shader maps `offset` to the screen center, so it must be
            // the camera center, not the corner of its world view.
            offset: [center_x, center_y],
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
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: f64::from(self.sky_color[0]),
                            g: f64::from(self.sky_color[1]),
                            b: f64::from(self.sky_color[2]),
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
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_bind_group(0, &self.ui_camera_bind_group, &[]);
            pass.set_bind_group(1, &self.fallback.bind_group, &[]);
            pass.draw(background_range, 0..1);
            for (key, range) in background_draws {
                let bind_group = self
                    .textures
                    .get(&key)
                    .map_or(&self.fallback.bind_group, |entry| &entry.bind_group);
                pass.set_bind_group(1, bind_group, &[]);
                pass.draw(range, 0..1);
            }
            if !star_range.is_empty() {
                pass.set_bind_group(1, &self.fallback.bind_group, &[]);
                pass.draw(star_range, 0..1);
            }
            for (key, range) in cloud_draws {
                let bind_group = self
                    .textures
                    .get(&key)
                    .map_or(&self.fallback.bind_group, |entry| &entry.bind_group);
                pass.set_bind_group(1, bind_group, &[]);
                pass.draw(range, 0..1);
            }
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            for (key, range) in draws {
                let bind_group = self
                    .textures
                    .get(&key)
                    .map_or(&self.fallback.bind_group, |entry| &entry.bind_group);
                pass.set_bind_group(1, bind_group, &[]);
                pass.draw(range, 0..1);
            }
            for (key, range) in sprite_draws {
                if let Some(entry) = self.sprite_textures.get(&key) {
                    pass.set_bind_group(1, &entry.bind_group, &[]);
                    pass.draw(range, 0..1);
                }
            }
            if let Some(range) = overlay_range {
                pass.set_bind_group(1, &self.fallback.bind_group, &[]);
                pass.draw(range, 0..1);
            }
            pass.set_bind_group(0, &self.ui_camera_bind_group, &[]);
            for (key, range) in ui_sprite_draws {
                if let Some(entry) = self.sprite_textures.get(&key) {
                    pass.set_bind_group(1, &entry.bind_group, &[]);
                    pass.draw(range, 0..1);
                }
            }
            if let Some(range) = ui_range {
                pass.set_bind_group(0, &self.ui_camera_bind_group, &[]);
                pass.set_bind_group(1, &self.fallback.bind_group, &[]);
                pass.draw(range, 0..1);
            }
            for (id, range) in icon_draws {
                if let Some(entry) = self.item_textures.get(&id) {
                    pass.set_bind_group(1, &entry.bind_group, &[]);
                    pass.draw(range, 0..1);
                }
            }
            if let Some(range) = text_range {
                pass.set_bind_group(1, &self.font.entry.bind_group, &[]);
                pass.draw(range, 0..1);
            }
            // Rain is built in screen space, so it needs the UI camera.
            if !rain_range.is_empty() {
                pass.set_bind_group(0, &self.ui_camera_bind_group, &[]);
                pass.set_bind_group(1, &self.fallback.bind_group, &[]);
                pass.draw(rain_range, 0..1);
            }
        }
        self.queue.submit(Some(encoder.finish()));
        Ok(())
    }

    /// Renders one frame offscreen and writes it as a PNG.
    #[allow(clippy::too_many_arguments)]
    pub fn screenshot(
        &mut self,
        world: &World,
        camera: &Camera,
        overlays: &[Overlay],
        sprites: &[EntitySprite],
        ui_sprites: &[EntitySprite],
        ui: &[Overlay],
        icons: &[ItemIcon],
        text: &[TextOverlay],
        lighting: &Lighting,
        carried_light: Option<(f32, f32)>,
        path: &Path,
    ) -> Result<(), RenderError> {
        let width = self.config.width;
        let height = self.config.height;
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("screenshot color"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.draw(
            &view,
            world,
            camera,
            overlays,
            sprites,
            ui_sprites,
            ui,
            icons,
            text,
            lighting,
            carried_light,
        )?;

        let unpadded = width as usize * 4;
        let padded = unpadded.div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("screenshot readback"),
            size: (padded * height as usize) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("screenshot encoder"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: Some(height),
                },
            },
            size,
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = buffer.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|err| RenderError::Readback(err.to_string()))?;
        receiver
            .recv()
            .map_err(|err| RenderError::Readback(err.to_string()))?
            .map_err(|err| RenderError::Readback(err.to_string()))?;
        let mapped = slice
            .get_mapped_range()
            .map_err(|err| RenderError::Readback(err.to_string()))?;
        let mut rgba = Vec::with_capacity(unpadded * height as usize);
        for row in 0..height as usize {
            let start = row * padded;
            let row_data = &mapped[start..start + unpadded];
            match self.config.format {
                wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => {
                    rgba.extend_from_slice(row_data);
                }
                wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => {
                    for pixel in row_data.as_chunks::<4>().0 {
                        rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
                    }
                }
                other => return Err(RenderError::UnsupportedFormat(other)),
            }
        }
        drop(mapped);
        buffer.unmap();
        write_screenshot(path, width, height, &rgba)
    }

    fn ensure_item_textures(&mut self, icons: &[ItemIcon]) {
        for icon in icons {
            let id = icon.texture_id;
            if self.item_textures.contains_key(&id) || self.missing_item_textures.contains(&id) {
                continue;
            }
            let path = format!("Images/Item_{id}.xnb");
            match self.assets.load(Path::new(&path)) {
                Ok(asset) => match &*asset {
                    Asset::Texture(texture) => {
                        let entry = Self::create_texture_entry(
                            &self.device,
                            &self.queue,
                            &self.texture_layout,
                            &self.sampler,
                            &texture.to_rgba8(),
                            texture.width(),
                            texture.height(),
                        );
                        self.item_textures.insert(id, entry);
                    }
                    _ => {
                        self.missing_item_textures.insert(id);
                    }
                },
                Err(_) => {
                    self.missing_item_textures.insert(id);
                }
            }
        }
    }

    fn ensure_sprite_textures(&mut self, sprites: &[EntitySprite]) {
        for sprite in sprites {
            let key = sprite.texture;
            if self.sprite_textures.contains_key(&key)
                || self.missing_sprite_textures.contains(&key)
            {
                continue;
            }
            let path = key.path();
            match self.assets.load(Path::new(&path)) {
                Ok(asset) => match &*asset {
                    Asset::Texture(texture) => {
                        let entry = Self::create_texture_entry(
                            &self.device,
                            &self.queue,
                            &self.texture_layout,
                            &self.sampler,
                            &texture.to_rgba8(),
                            texture.width(),
                            texture.height(),
                        );
                        self.sprite_textures.insert(key, entry);
                    }
                    _ => {
                        self.missing_sprite_textures.insert(key);
                    }
                },
                Err(_) => {
                    self.missing_sprite_textures.insert(key);
                }
            }
        }
    }

    fn ensure_visible_textures(&mut self, world: &World, camera: &Camera) {
        for key in visible_keys(world, camera, &self.tree_styles, self.wind) {
            if self.textures.contains_key(&key) || self.missing.contains(&key) {
                continue;
            }
            let path = key.path();
            let loaded = self.assets.load(Path::new(&path));
            match loaded {
                Ok(asset) => match &*asset {
                    Asset::Texture(texture) => {
                        let entry = Self::create_texture_entry(
                            &self.device,
                            &self.queue,
                            &self.texture_layout,
                            &self.sampler,
                            &texture.to_rgba8(),
                            texture.width(),
                            texture.height(),
                        );
                        self.textures.insert(key, entry);
                    }
                    _ => {
                        self.missing.insert(key);
                    }
                },
                Err(_) => {
                    self.missing.insert(key);
                }
            }
        }
    }

    fn texture_infos(&self, world: &World, camera: &Camera) -> HashMap<TextureKey, TextureInfo> {
        let mut infos = HashMap::new();
        for key in visible_keys(world, camera, &self.tree_styles, self.wind) {
            let info = match self.textures.get(&key) {
                Some(entry) => TextureInfo {
                    width: entry.width,
                    height: entry.height,
                    tint: key.tint(),
                },
                None => TextureInfo {
                    width: 1,
                    height: 1,
                    tint: key.debug_tint(),
                },
            };
            infos.insert(key, info);
        }
        infos
    }

    fn create_texture_entry(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        rgba: &[u8],
        width: u32,
        height: u32,
    ) -> TextureEntry {
        let size = wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sprite sheet"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width.max(1)),
                rows_per_image: Some(height.max(1)),
            },
            size,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sprite bind group"),
            layout: texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        TextureEntry {
            _texture: texture,
            bind_group,
            width: width.max(1),
            height: height.max(1),
        }
    }
}

fn load_font(
    assets: &mut AssetCache,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture_layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
) -> Result<FontAtlas, RenderError> {
    let asset = assets
        .load(Path::new("Fonts/Mouse_Text.xnb"))
        .map_err(|err| RenderError::Font(err.to_string()))?;
    let Asset::Font(font) = &*asset else {
        return Err(RenderError::Font(
            "Fonts/Mouse_Text.xnb is not a font".to_owned(),
        ));
    };
    let page = font
        .pages()
        .first()
        .ok_or_else(|| RenderError::Font("font has no pages".to_owned()))?;
    let texture = page.texture();
    let entry = Renderer::create_texture_entry(
        device,
        queue,
        texture_layout,
        sampler,
        &texture.to_rgba8(),
        texture.width(),
        texture.height(),
    );
    let mut glyphs = HashMap::new();
    for (index, character) in page.characters().iter().enumerate() {
        let (Some(source), Some(cropping), Some(kerning)) = (
            page.glyphs().get(index),
            page.cropping().get(index),
            page.kerning().get(index),
        ) else {
            continue;
        };
        glyphs.insert(
            *character,
            Glyph {
                source_x: source.x as f32,
                source_y: source.y as f32,
                width: source.width as f32,
                height: source.height as f32,
                offset_x: cropping.x as f32,
                offset_y: cropping.y as f32,
                advance: kerning.x + kerning.y + kerning.z,
            },
        );
    }
    Ok(FontAtlas {
        entry,
        glyphs,
        default_character: font.default_character(),
        line_spacing: font.line_spacing() as f32,
    })
}

fn layout_text(
    glyphs: &HashMap<char, Glyph>,
    default_character: char,
    line_spacing: f32,
    text: &str,
    x: f32,
    y: f32,
    scale: f32,
) -> Vec<TextQuad> {
    let mut quads = Vec::new();
    let mut pen_x = x;
    let mut pen_y = y;
    for character in text.chars() {
        if character == '\n' {
            pen_x = x;
            pen_y += line_spacing * scale;
            continue;
        }
        let glyph = glyphs
            .get(&character)
            .or_else(|| glyphs.get(&default_character));
        let Some(glyph) = glyph else {
            continue;
        };
        if character != ' ' && glyph.width > 1.0 && glyph.height > 1.0 {
            let x0 = pen_x + glyph.offset_x * scale;
            let y0 = pen_y + glyph.offset_y * scale;
            quads.push(TextQuad {
                glyph: *glyph,
                x0,
                y0,
                x1: x0 + glyph.width * scale,
                y1: y0 + glyph.height * scale,
            });
        }
        pen_x += glyph.advance * scale;
    }
    quads
}

fn visible_keys(
    world: &World,
    camera: &Camera,
    styles: &TreeStyles,
    wind: f32,
) -> BTreeSet<TextureKey> {
    let range = camera.visible_tiles(world.width(), world.height());
    let mut keys = BTreeSet::new();
    for (id, _) in BACKGROUND_LAYERS {
        keys.insert(TextureKey::Background(id));
    }
    for (id, ..) in cloud_field(camera, wind) {
        keys.insert(TextureKey::Cloud(id));
    }
    for y in range.min_y..range.max_y {
        for x in range.min_x..range.max_x {
            let Some(tile) = world.tile(x, y) else {
                continue;
            };
            if tile.is_active() {
                keys.insert(TextureKey::Block(tile.block));
            }
            if let Some(style) = tree_top_style(world, x, y, styles) {
                keys.insert(TextureKey::TreeTop(style));
            }
            if let Some((_, _, style)) = tree_branch_cell(world, x, y, styles) {
                keys.insert(TextureKey::TreeBranch(style));
            }
            if tile.is_active() && tile.block == 323 && (88..=132).contains(&tile.frame_x) {
                keys.insert(TextureKey::TreeTop(
                    palm_canopy(palm_biome(world, x, y)).style,
                ));
            }
            if tile.wall != 0 {
                keys.insert(TextureKey::Wall(tile.wall));
            }
        }
    }
    keys
}

/// Tree frame variant from the top tile's row: `frameY` 220 is variant 1 and
/// 242 variant 2, everything else is the base variant.
fn tree_frame(tile: &Tile) -> usize {
    match tile.frame_y {
        220 => 1,
        242 => 2,
        _ => 0,
    }
}

/// Saved tree-top styles, indexed the way the original does.
#[derive(Debug, Clone, Default)]
pub struct TreeStyles {
    tree_x: [i32; 3],
    variations: Vec<i32>,
    world_surface: f64,
    max_tiles_x: i32,
}

impl TreeStyles {
    /// Builds the lookup from the world header's tree boundaries, styles,
    /// surface layer and width.
    #[must_use]
    pub fn new(tree_x: [i32; 3], variations: &[i32], world_surface: f64, max_tiles_x: i32) -> Self {
        Self {
            tree_x,
            variations: variations.to_vec(),
            world_surface,
            max_tiles_x,
        }
    }

    /// Area index for a tree at `x` growing on `ground`.
    ///
    /// The four forest areas are split by `tree_x`, followed by one area per
    /// biome in the original's ordering. Ocean sand is not split from beach
    /// sand yet.
    fn area(&self, x: usize, ground: u16) -> usize {
        let x = i32::try_from(x).unwrap_or(i32::MAX);
        let forest = if x < self.tree_x[0] {
            0
        } else if x < self.tree_x[1] {
            1
        } else if x < self.tree_x[2] {
            2
        } else {
            3
        };
        match ground {
            23 => 4,        // corrupt grass
            60 => 5,        // jungle grass
            147 => 6,       // snow
            109 | 492 => 7, // hallow grass
            199 => 8,       // crimson grass
            53 => 9,        // sand
            70 => 11,       // mushroom grass
            633 => 12,      // ash grass
            _ => forest,    // grass, hallowed grass and unknown grounds
        }
    }

    /// Canopy style for a tree at `x` growing on `ground` at `floor_y`.
    ///
    /// Each family maps its saved variation to a `Tree_Tops` sheet as the
    /// original does (see `docs/specs/trees.md`).
    #[must_use]
    pub fn style(&self, x: usize, ground: u16, floor_y: usize) -> u8 {
        let variation = self
            .variations
            .get(self.area(x, ground))
            .copied()
            .unwrap_or(0);
        let style = match ground {
            23 => 1, // corruption
            60 => {
                if variation == 1 {
                    11
                } else if floor_y as f64 > self.world_surface {
                    13
                } else {
                    2
                }
            }
            147 => {
                if variation == 0 {
                    if x.is_multiple_of(10) { 18 } else { 12 }
                } else if matches!(variation, 2 | 3 | 4 | 5 | 7 | 32 | 42) {
                    // Side variants: even variations use 16 on the left half,
                    // odd ones on the right.
                    let left = x < usize::try_from(self.max_tiles_x).unwrap_or(0) / 2;
                    if (variation % 2 == 0) == left { 16 } else { 17 }
                } else {
                    4
                }
            }
            109 | 492 => match variation {
                2 | 3 => 20,
                4 => 19,
                _ => 3,
            },
            199 => 5, // crimson
            70 => 14, // mushroom
            // Grass, hallowed grass and unknown grounds use the forest rule.
            _ => match variation {
                0 => 0,
                5 => 10,
                other => 5 + other,
            },
        };
        u8::try_from(style.clamp(0, 31)).unwrap_or(0)
    }
}

/// Frame size of a tree-top style, from the original's foliage data.
fn tree_top_size(style: u8) -> (f32, f32) {
    match style {
        2 => (114.0, 96.0),
        11 | 13 | 22..=28 | 31 => (116.0, 96.0),
        3 | 20 => (80.0, 140.0),
        19 => (120.0, 140.0),
        21 => (114.0, 98.0),
        29 | 30 => (118.0, 96.0),
        _ => (80.0, 80.0),
    }
}

/// Palm canopy layout for a biome index: sheet style, source row, sprite size
/// and destination offsets.
struct PalmCanopy {
    style: u8,
    row: f32,
    width: f32,
    height: f32,
    offset_x: f32,
    offset_y: f32,
}

/// Palm canopy layout; biomes 0..3 use the ocean sheet, 4..7 the oasis one.
fn palm_canopy(biome: u8) -> PalmCanopy {
    if biome < 4 {
        PalmCanopy {
            style: 15,
            row: f32::from(biome) * 82.0,
            width: 80.0,
            height: 80.0,
            offset_x: 32.0,
            offset_y: 0.0,
        }
    } else {
        PalmCanopy {
            style: 21,
            row: f32::from(biome - 4) * 98.0,
            width: 114.0,
            height: 98.0,
            offset_x: 48.0,
            offset_y: 2.0,
        }
    }
}

/// Palm biome index from the ground under a palm column.
///
/// The original adds 4 for oasis palms; the oasis check is not implemented
/// yet, so every palm is an ocean palm.
fn palm_biome(world: &World, x: usize, y: usize) -> u8 {
    let mut ground = y;
    while world
        .tile(x, ground)
        .is_some_and(|tile| tile.is_active() && tile.block == 323)
    {
        ground += 1;
    }
    match world.tile(x, ground).map(|tile| tile.block) {
        Some(234) => 1,
        Some(116) => 2,
        Some(112) => 3,
        // Sand and unknown grounds are the base palm biome.
        _ => 0,
    }
}

/// Ground under the trunk at `(x, y)`: block id and tile Y.
fn tree_base(world: &World, x: usize, y: usize) -> (u16, usize) {
    let mut ground = y;
    while world
        .tile(x, ground)
        .is_some_and(|tile| tile.is_active() && tile.block == 5)
    {
        ground += 1;
    }
    (world.tile(x, ground).map_or(0, |tile| tile.block), ground)
}

/// Biome group of a trunk at `(x, y)`, indexing the 8 groups of `Tiles_5`.
///
/// The groups follow the original's ground ordering: forest, corruption,
/// jungle, hallow, snow, crimson, jungle below the surface, mushroom.
fn tree_group(world: &World, x: usize, y: usize, styles: &TreeStyles) -> usize {
    let (ground, floor_y) = tree_base(world, x, y);
    match ground {
        23 => 1, // corrupt grass
        60 => {
            // Jungle trees use a different group underground.
            if floor_y as f64 > styles.world_surface {
                6
            } else {
                2
            }
        }
        109 | 492 => 3, // hallow grass
        147 | 161 => 4, // snow, ice
        199 => 5,       // crimson grass
        70 => 7,        // mushroom grass
        _ => 0,         // forest
    }
}

/// Style of the canopy anchored at `(x, y)`, if the tile is one.
///
/// The original draws a canopy for `frameX == 22` with `frameY >= 198`.
fn tree_top_style(world: &World, x: usize, y: usize, styles: &TreeStyles) -> Option<u8> {
    let tile = world.tile(x, y)?;
    if !tile.is_active() || tile.block != 5 || tile.frame_x != 22 || tile.frame_y < 198 {
        return None;
    }
    let (ground, floor_y) = tree_base(world, x, y);
    Some(styles.style(x, ground, floor_y))
}

/// Branch of a tree tile: `(right side, frame variant, style)`.
///
/// The original draws a right branch for `frameX == 44` and a left branch for
/// `frameX == 66`, both only below `frameY == 198`.
fn tree_branch_cell(
    world: &World,
    x: usize,
    y: usize,
    styles: &TreeStyles,
) -> Option<(bool, usize, u8)> {
    let tile = world.tile(x, y)?;
    if !tile.is_active() || tile.block != 5 || tile.frame_y < 198 {
        return None;
    }
    let right = match tile.frame_x {
        44 => true,
        66 => false,
        _ => return None,
    };
    // Branch styles look at the column beside the tile.
    let column = if right { x + 1 } else { x.saturating_sub(1) };
    let (ground, floor_y) = tree_base(world, x, y);
    Some((
        right,
        tree_frame(tile),
        styles.style(column, ground, floor_y),
    ))
}

fn build_grouped_vertices(
    world: &World,
    camera: &Camera,
    infos: &HashMap<TextureKey, TextureInfo>,
    lighting: Option<&Lighting>,
    carried_light: Option<(f32, f32)>,
    styles: &TreeStyles,
) -> BTreeMap<TextureKey, Vec<Vertex>> {
    let range = camera.visible_tiles(world.width(), world.height());
    let mut groups: BTreeMap<TextureKey, Vec<Vertex>> = BTreeMap::new();
    for y in range.min_y..range.max_y {
        for x in range.min_x..range.max_x {
            let Some(tile) = world.tile(x, y) else {
                continue;
            };
            let light = lighting.map_or([1.0; 4], |lighting| lighting.tint(x, y));
            let light = match carried_light {
                Some(source) => torch_glow(light, (x, y), source),
                None => light,
            };
            if tile.wall != 0 {
                let key = TextureKey::Wall(tile.wall);
                if let Some(info) = infos.get(&key) {
                    let (sx, sy) = wall_source(tile, world, x, y);
                    let lit = lit_info(info, light);
                    push_quad(groups.entry(key).or_default(), x, y, &lit, sx, sy);
                }
            }
            if tile.is_active() {
                let key = TextureKey::Block(tile.block);
                if let Some(info) = infos.get(&key) {
                    let (sx, sy) = block_source(tile, world, x, y);
                    let lit = lit_info(info, light);
                    if tile.block == 323 {
                        // Palm trunks are 20x20 with the row of their biome,
                        // two pixels left of the tile.
                        let biome = palm_biome(world, x, y);
                        push_sprite(
                            groups.entry(key).or_default(),
                            x as f32 * TILE_SIZE - 2.0,
                            y as f32 * TILE_SIZE,
                            x as f32 * TILE_SIZE + 18.0,
                            y as f32 * TILE_SIZE + 20.0,
                            info.width as f32,
                            info.height as f32,
                            f32::from(tile.frame_x.max(0)),
                            f32::from(biome) * 22.0,
                            20.0,
                            20.0,
                            false,
                            lit.tint,
                        );
                    } else if tile.block == 5 {
                        // Trunk cells are 20x20, drawn in the group of the
                        // biome two pixels left of the tile.
                        let group = tree_group(world, x, y, styles);
                        push_sprite(
                            groups.entry(key).or_default(),
                            x as f32 * TILE_SIZE - 2.0,
                            y as f32 * TILE_SIZE,
                            x as f32 * TILE_SIZE + 18.0,
                            y as f32 * TILE_SIZE + 20.0,
                            info.width as f32,
                            info.height as f32,
                            sx + 176.0 * (group + 1) as f32,
                            sy,
                            20.0,
                            20.0,
                            false,
                            lit.tint,
                        );
                    } else if tile.is_half_block() {
                        // The original samples the upper half of the frame and
                        // draws it in the lower half of the tile.
                        push_sprite(
                            groups.entry(key).or_default(),
                            x as f32 * TILE_SIZE,
                            y as f32 * TILE_SIZE + TILE_SIZE / 2.0,
                            x as f32 * TILE_SIZE + TILE_SIZE,
                            y as f32 * TILE_SIZE + TILE_SIZE,
                            info.width as f32,
                            info.height as f32,
                            sx,
                            sy,
                            TILE_SIZE,
                            TILE_SIZE / 2.0,
                            false,
                            lit.tint,
                        );
                    } else {
                        push_quad(groups.entry(key).or_default(), x, y, &lit, sx, sy);
                    }
                }
            }
            push_tree_foliage(&mut groups, infos, world, x, y, light, styles);
            if tile.liquid > 0 {
                let info = TextureInfo {
                    width: 1,
                    height: 1,
                    tint: liquid_tint(tile.liquid_kind, tile.liquid),
                };
                push_quad(
                    groups.entry(TextureKey::Liquid).or_default(),
                    x,
                    y,
                    &info,
                    0.0,
                    0.0,
                );
            }
        }
    }
    groups
}

/// Pushes the canopy and branch sprites of tree tile `(x, y)`.
fn push_tree_foliage(
    groups: &mut BTreeMap<TextureKey, Vec<Vertex>>,
    infos: &HashMap<TextureKey, TextureInfo>,
    world: &World,
    x: usize,
    y: usize,
    light: [f32; 4],
    styles: &TreeStyles,
) {
    let Some(tile) = world.tile(x, y) else {
        return;
    };
    if tile.is_active() && tile.block == 323 && (88..=132).contains(&tile.frame_x) {
        let canopy = palm_canopy(palm_biome(world, x, y));
        let key = TextureKey::TreeTop(canopy.style);
        if let Some(info) = infos.get(&key) {
            let lit = lit_info(info, light);
            let column = f32::from((tile.frame_x - 88) / 22).min(2.0);
            // frameY shifts the canopy horizontally; it is bottom-anchored.
            let left = x as f32 * TILE_SIZE - canopy.offset_x + f32::from(tile.frame_y.max(0));
            let top = y as f32 * TILE_SIZE + 16.0 + canopy.offset_y - canopy.height;
            push_sprite(
                groups.entry(key).or_default(),
                left,
                top,
                left + canopy.width,
                top + canopy.height,
                info.width as f32,
                info.height as f32,
                column * (canopy.width + 2.0),
                canopy.row,
                canopy.width,
                canopy.height,
                false,
                lit.tint,
            );
        }
    }
    if let Some(style) = tree_top_style(world, x, y, styles) {
        let key = TextureKey::TreeTop(style);
        if let Some(info) = infos.get(&key) {
            let lit = lit_info(info, light);
            // One cell per frame variant, bottom-anchored on the trunk top;
            // the cell and sprite sizes depend on the style.
            let (top_w, top_h) = tree_top_size(style);
            let frame = tree_frame(tile) as f32;
            let center_x = x as f32 * TILE_SIZE + TILE_SIZE / 2.0;
            let bottom = y as f32 * TILE_SIZE + TILE_SIZE;
            push_sprite(
                groups.entry(key).or_default(),
                center_x - top_w / 2.0,
                bottom - top_h,
                center_x + top_w / 2.0,
                bottom,
                info.width as f32,
                info.height as f32,
                frame * (top_w + 2.0),
                0.0,
                top_w,
                top_h,
                false,
                lit.tint,
            );
        }
    }
    if let Some((right, frame, style)) = tree_branch_cell(world, x, y, styles) {
        let key = TextureKey::TreeBranch(style);
        if let Some(info) = infos.get(&key) {
            let lit = lit_info(info, light);
            // 40x40 branch sprites in 42-pixel cells: the left column is the
            // right branch, the right column the left branch; rows follow the
            // frame variant.
            let source_x = if right { 0.0 } else { 42.0 };
            let left = if right {
                x as f32 * TILE_SIZE - 24.0
            } else {
                x as f32 * TILE_SIZE
            };
            let top = y as f32 * TILE_SIZE - 12.0;
            push_sprite(
                groups.entry(key).or_default(),
                left,
                top,
                left + 40.0,
                top + 40.0,
                info.width as f32,
                info.height as f32,
                source_x,
                frame as f32 * 42.0,
                40.0,
                40.0,
                false,
                lit.tint,
            );
        }
    }
}

/// Radius of a carried torch's light in world pixels.
const TORCH_LIGHT_RADIUS: f32 = 8.0 * TILE_SIZE;

/// Adds a warm radial light from a carried torch.
///
/// This is a render-time approximation: the glow does not go through the
/// lighting BFS yet, so walls do not cast shadows on it.
fn torch_glow(mut light: [f32; 4], tile: (usize, usize), source: (f32, f32)) -> [f32; 4] {
    let center_x = tile.0 as f32 * TILE_SIZE + TILE_SIZE / 2.0;
    let center_y = tile.1 as f32 * TILE_SIZE + TILE_SIZE / 2.0;
    let distance = ((center_x - source.0).powi(2) + (center_y - source.1).powi(2)).sqrt();
    if distance >= TORCH_LIGHT_RADIUS {
        return light;
    }
    let strength = 1.0 - distance / TORCH_LIGHT_RADIUS;
    for (channel, warm) in light.iter_mut().zip([1.0f32, 0.85, 0.5]) {
        *channel = (*channel + strength * warm).min(1.0);
    }
    light
}

fn liquid_tint(kind: LiquidKind, amount: u8) -> [f32; 4] {
    let base = match kind {
        LiquidKind::Water => [0.1, 0.3, 0.9, 0.55],
        LiquidKind::Lava => [0.95, 0.3, 0.05, 0.6],
        LiquidKind::Honey => [0.9, 0.7, 0.1, 0.6],
        LiquidKind::Shimmer => [0.8, 0.3, 0.9, 0.6],
        LiquidKind::None => [0.2, 0.2, 0.2, 0.4],
    };
    [
        base[0],
        base[1],
        base[2],
        base[3] * f32::from(amount) / 255.0,
    ]
}

fn lit_info(info: &TextureInfo, light: [f32; 4]) -> TextureInfo {
    TextureInfo {
        width: info.width,
        height: info.height,
        tint: [
            info.tint[0] * light[0],
            info.tint[1] * light[1],
            info.tint[2] * light[2],
            info.tint[3] * light[3],
        ],
    }
}

fn block_source(tile: &Tile, world: &World, x: usize, y: usize) -> (f32, f32) {
    if tile.frame_x != 0 || tile.frame_y != 0 {
        return (
            f32::from(tile.frame_x.max(0)),
            f32::from(tile.frame_y.max(0)),
        );
    }
    let same = |dx: isize, dy: isize| -> bool {
        let nx = x.checked_add_signed(dx);
        let ny = y.checked_add_signed(dy);
        match (nx, ny) {
            (Some(nx), Some(ny)) => world
                .tile(nx, ny)
                .is_some_and(|other| other.block == tile.block),
            _ => false,
        }
    };
    let col = edge_index(same(-1, 0), same(1, 0));
    let row = edge_index(same(0, -1), same(0, 1));
    (col as f32 * SHEET_CELL, row as f32 * SHEET_CELL)
}

fn edge_index(first: bool, second: bool) -> usize {
    match (first, second) {
        (true, true) | (false, false) => 1,
        (true, false) => 2,
        (false, true) => 0,
    }
}

fn wall_source(tile: &Tile, world: &World, x: usize, y: usize) -> (f32, f32) {
    let same = |dx: isize, dy: isize| -> bool {
        let nx = x.checked_add_signed(dx);
        let ny = y.checked_add_signed(dy);
        match (nx, ny) {
            (Some(nx), Some(ny)) => world
                .tile(nx, ny)
                .is_some_and(|other| other.wall == tile.wall),
            _ => false,
        }
    };
    let col = edge_index(same(-1, 0), same(1, 0));
    let row = edge_index(same(0, -1), same(0, 1));
    (col as f32 * SHEET_CELL, row as f32 * SHEET_CELL)
}

fn fit_rect(bounds: Rect, texture_width: f32, texture_height: f32) -> Rect {
    let texture_width = texture_width.max(1.0);
    let texture_height = texture_height.max(1.0);
    let scale = (bounds.width / texture_width).min(bounds.height / texture_height);
    let width = texture_width * scale;
    let height = texture_height * scale;
    Rect::new(
        bounds.x + (bounds.width - width) / 2.0,
        bounds.y + (bounds.height - height) / 2.0,
        width,
        height,
    )
}

/// Parallax background layers: texture id and parallax factor.
///
/// Ids were identified by exporting the textures and matching them against a
/// capture of the original (mountains and the pine line). Factors are
/// provisional until a reference frame pins them down.
const BACKGROUND_LAYERS: [(u16, f32); 2] = [(7, 0.10), (11, 0.20)];

/// Pushes the parallax background layers, tiled across the viewport.
fn push_backgrounds(
    out: &mut Vec<Vertex>,
    infos: &HashMap<TextureKey, TextureInfo>,
    camera: &Camera,
    tint: [f32; 3],
    draws: &mut Vec<(TextureKey, std::ops::Range<u32>)>,
) {
    let (viewport_width, viewport_height) = camera.viewport();
    // The player is centered; the ground sits half a player below.
    let horizon = viewport_height / 2.0 + 21.0;
    for (id, factor) in BACKGROUND_LAYERS {
        let key = TextureKey::Background(id);
        let Some(info) = infos.get(&key) else {
            continue;
        };
        let width = info.width as f32;
        let height = info.height as f32;
        if width < 1.0 || height < 1.0 {
            continue;
        }
        let start = out.len() as u32;
        let pan = camera.center().0 * factor;
        // The mountain line sits on the horizon; the pine line is anchored to
        // the bottom of the screen so only its tree tops rise above ground.
        let bottom = if id == 7 { horizon } else { viewport_height };
        let top = bottom - height;
        let mut x = -pan.rem_euclid(width);
        while x < viewport_width {
            push_sprite(
                out,
                x,
                top,
                x + width,
                top + height,
                width,
                height,
                0.0,
                0.0,
                width,
                height,
                false,
                [tint[0], tint[1], tint[2], 1.0],
            );
            x += width;
        }
        let end = out.len() as u32;
        if end > start {
            draws.push((key, start..end));
        }
    }
}

/// Spacing of the rain grid in screen pixels.
const RAIN_CELL: f32 = 24.0;
/// Fall speed of a raindrop in screen pixels per second.
const RAIN_SPEED: f32 = 900.0;
/// Height of a raindrop streak.
const RAIN_LENGTH: f32 = 14.0;

/// Pushes falling rain streaks over the whole viewport.
///
/// Like the original, drops are random; the grid hash keeps them stable across
/// frames while `time` moves them down.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn push_rain(out: &mut Vec<Vertex>, camera: &Camera, intensity: f32, time: f32, wind: f32) {
    if intensity <= 0.0 {
        return;
    }
    // The wind slants the streaks sideways.
    let slant = wind * 6.0;
    let (viewport_width, viewport_height) = camera.viewport();
    let span = viewport_height + 2.0 * RAIN_LENGTH;
    let fall = (time * RAIN_SPEED).rem_euclid(span);
    let columns = (viewport_width / RAIN_CELL).ceil() as i64;
    let rows = (span / RAIN_CELL).ceil() as i64;
    for row in 0..rows {
        for col in 0..columns {
            let hash = star_hash(((col as u64) << 32) ^ (row as u64) ^ 0x51ed_270b_9a3c_e4f1);
            let chance = (hash % 100) as f32 / 100.0;
            if chance >= intensity {
                continue;
            }
            let x =
                col as f32 * RAIN_CELL + ((hash >> 8) & 0xff) as f32 / 256.0 * RAIN_CELL + slant;
            let base = row as f32 * RAIN_CELL + ((hash >> 16) & 0xff) as f32 / 256.0 * RAIN_CELL;
            let y = (base + fall).rem_euclid(span) - RAIN_LENGTH;
            push_sprite(
                out,
                x,
                y,
                x + 2.0,
                y + RAIN_LENGTH,
                1.0,
                1.0,
                0.0,
                0.0,
                1.0,
                1.0,
                false,
                [0.55, 0.65, 0.85, 0.5 * intensity],
            );
        }
    }
}

/// Spacing of the cloud field in the virtual sky, in pixels.
const CLOUD_CELL: (f32, f32) = (512.0, 256.0);
/// Parallax factor of the cloud field.
const CLOUD_PARALLAX: f32 = 0.1;

/// Clouds visible from the camera: texture id, left, top and scale.
///
/// The original generates its clouds randomly at load and never saves them,
/// so no exact reproduction is possible; this field matches the distribution
/// instead: hashed cells give stable positions, types and scales per view.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn cloud_field(camera: &Camera, wind: f32) -> Vec<(u16, f32, f32, f32)> {
    let (viewport_width, viewport_height) = camera.viewport();
    let horizon = viewport_height / 2.0 + 21.0;
    let pan_x = camera.center().0 * CLOUD_PARALLAX;
    let pan_y = camera.center().1 * CLOUD_PARALLAX;
    let first_col = ((pan_x - viewport_width / 2.0) / CLOUD_CELL.0).floor() as i64 - 1;
    let last_col = ((pan_x + viewport_width / 2.0) / CLOUD_CELL.0).ceil() as i64 + 1;
    let first_row = ((pan_y - viewport_height / 2.0) / CLOUD_CELL.1).floor() as i64 - 1;
    let last_row = ((pan_y + horizon) / CLOUD_CELL.1).ceil() as i64 + 1;
    let mut clouds = Vec::new();
    for row in first_row..=last_row {
        for col in first_col..=last_col {
            let hash = star_hash(((col as u64) << 32) ^ (row as u64) ^ 0x9e37_79b9_7f4a_7c15);
            // One in four cells holds a cloud.
            if !hash.is_multiple_of(4) {
                continue;
            }
            let Some(id) = u16::try_from(hash % 42).ok() else {
                continue;
            };
            let offset_x = ((hash >> 8) & 0xff) as f32 / 256.0 * CLOUD_CELL.0;
            let offset_y = ((hash >> 16) & 0xff) as f32 / 256.0 * CLOUD_CELL.1;
            let scale = 0.7 + ((hash >> 24) & 0xff) as f32 / 255.0 * 0.6;
            // The wind pushes the whole field sideways.
            let x =
                col as f32 * CLOUD_CELL.0 + offset_x - pan_x + viewport_width / 2.0 + wind * 48.0;
            let y = row as f32 * CLOUD_CELL.1 + offset_y - pan_y + viewport_height / 2.0;
            if y < 0.0 || y >= horizon {
                continue;
            }
            clouds.push((id, x, y, scale));
        }
    }
    clouds
}

/// Pushes the cloud sprites with `tint`, recording one draw per cloud.
fn push_clouds(
    out: &mut Vec<Vertex>,
    infos: &HashMap<TextureKey, TextureInfo>,
    camera: &Camera,
    tint: [f32; 4],
    wind: f32,
    draws: &mut Vec<(TextureKey, std::ops::Range<u32>)>,
) {
    for (id, x, y, scale) in cloud_field(camera, wind) {
        let key = TextureKey::Cloud(id);
        let Some(info) = infos.get(&key) else {
            continue;
        };
        let start = out.len() as u32;
        let width = info.width as f32 * scale;
        let height = info.height as f32 * scale;
        push_sprite(
            out,
            x,
            y,
            x + width,
            y + height,
            info.width as f32,
            info.height as f32,
            0.0,
            0.0,
            info.width as f32,
            info.height as f32,
            false,
            tint,
        );
        let end = out.len() as u32;
        draws.push((key, start..end));
    }
}

/// Spacing of the star grid in the virtual sky, in pixels.
const STAR_CELL: f32 = 64.0;
/// One in this many grid cells holds a star.
const STAR_DENSITY: u64 = 4;
/// Parallax factor of the star field.
const STAR_PARALLAX: f32 = 0.02;

/// A small deterministic integer hash (murmur3 finalizer).
fn star_hash(value: u64) -> u64 {
    let mut hash = value;
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    hash ^= hash >> 33;
    hash
}

/// Pushes a deterministic star field above the horizon, faded by `alpha`.
///
/// Star positions come from a hash of their grid cell, so they are stable
/// across frames and runs without any stored state.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn push_stars(out: &mut Vec<Vertex>, camera: &Camera, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    let (viewport_width, viewport_height) = camera.viewport();
    let horizon = viewport_height / 2.0 + 21.0;
    let pan_x = camera.center().0 * STAR_PARALLAX;
    let pan_y = camera.center().1 * STAR_PARALLAX;
    let first_col = ((pan_x - viewport_width / 2.0) / STAR_CELL).floor() as i64 - 1;
    let last_col = ((pan_x + viewport_width / 2.0) / STAR_CELL).ceil() as i64 + 1;
    let first_row = ((pan_y - viewport_height / 2.0) / STAR_CELL).floor() as i64 - 1;
    let last_row = ((pan_y + horizon) / STAR_CELL).ceil() as i64 + 1;
    for row in first_row..=last_row {
        for col in first_col..=last_col {
            let hash = star_hash(((col as u64) << 32) ^ (row as u64));
            if !hash.is_multiple_of(STAR_DENSITY) {
                continue;
            }
            let offset_x = ((hash >> 8) & 0xff) as f32 / 256.0 * STAR_CELL;
            let offset_y = ((hash >> 16) & 0xff) as f32 / 256.0 * STAR_CELL;
            let x = col as f32 * STAR_CELL + offset_x - pan_x + viewport_width / 2.0;
            let y = row as f32 * STAR_CELL + offset_y - pan_y + viewport_height / 2.0;
            if x < 0.0 || x >= viewport_width || y < 0.0 || y >= horizon {
                continue;
            }
            // The original's stars stay below a display value of 60.
            let brightness = 0.05 + ((hash >> 24) & 0xff) as f32 / 255.0 * 0.10;
            let size = if (hash >> 32).trailing_zeros() >= 2 {
                2.0
            } else {
                1.0
            };
            push_sprite(
                out,
                x,
                y,
                x + size,
                y + size,
                1.0,
                1.0,
                0.0,
                0.0,
                1.0,
                1.0,
                false,
                [brightness, brightness, brightness, alpha],
            );
        }
    }
}

/// Pushes a screen-space quad whose top and bottom edges have their own
/// colors, sampling the top-left pixel of the texture.
fn push_gradient(
    out: &mut Vec<Vertex>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    top: [f32; 4],
    bottom: [f32; 4],
) {
    let vertex = |position, color| Vertex {
        position,
        uv: [0.0, 0.0],
        color,
    };
    let top_left = vertex([x0, y0], top);
    let top_right = vertex([x1, y0], top);
    let bottom_left = vertex([x0, y1], bottom);
    let bottom_right = vertex([x1, y1], bottom);
    out.extend_from_slice(&[
        top_left,
        bottom_left,
        top_right,
        top_right,
        bottom_left,
        bottom_right,
    ]);
}

fn push_quad(
    out: &mut Vec<Vertex>,
    x: usize,
    y: usize,
    info: &TextureInfo,
    source_x: f32,
    source_y: f32,
) {
    push_rect(
        out,
        x as f32 * TILE_SIZE,
        y as f32 * TILE_SIZE,
        (x + 1) as f32 * TILE_SIZE,
        (y + 1) as f32 * TILE_SIZE,
        info,
        source_x,
        source_y,
    );
}

/// Batches entity sprite quads into runs of the same texture sheet.
///
/// The run order follows the sprite order, so layered sprites keep their
/// intended back-to-front order across different textures; only adjacent
/// quads of the same sheet share a draw call.
///
/// `size_of` returns the sheet size for a key; sprites whose sheet is
/// unknown are skipped, matching the renderer's missing-texture behavior.
fn build_sprite_vertices(
    sprites: &[EntitySprite],
    size_of: impl Fn(SpriteKey) -> Option<(u32, u32)>,
) -> Vec<(SpriteKey, Vec<Vertex>)> {
    let mut runs: Vec<(SpriteKey, Vec<Vertex>)> = Vec::new();
    for sprite in sprites {
        let Some((width, height)) = size_of(sprite.texture) else {
            continue;
        };
        let source = sprite
            .source
            .unwrap_or_else(|| Rect::new(0.0, 0.0, width as f32, height as f32));
        let destination = if sprite.natural_size {
            let (width, height) = (width as f32, height as f32);
            Rect::new(
                sprite.bounds.x + sprite.bounds.width / 2.0 - width / 2.0,
                sprite.bounds.y + sprite.bounds.height / 2.0 - height / 2.0,
                width,
                height,
            )
        } else {
            sprite.bounds
        };
        if runs.last().is_none_or(|(key, _)| *key != sprite.texture) {
            runs.push((sprite.texture, Vec::new()));
        }
        let Some((_, group)) = runs.last_mut() else {
            continue;
        };
        let (u0, v0, u1, v1) = sprite_uvs(
            width as f32,
            height as f32,
            source.x,
            source.y,
            source.width,
            source.height,
            sprite.flip_x,
        );
        let corners = [
            ((destination.x, destination.y), (u0, v0)),
            ((destination.x, destination.bottom()), (u0, v1)),
            ((destination.right(), destination.y), (u1, v0)),
            ((destination.right(), destination.y), (u1, v0)),
            ((destination.x, destination.bottom()), (u0, v1)),
            ((destination.right(), destination.bottom()), (u1, v1)),
        ];
        for (point, uv) in corners {
            let position = rotate_point(point, sprite.pivot, sprite.rotation);
            group.push(Vertex {
                position: [position.0, position.1],
                uv: [uv.0, uv.1],
                color: sprite.tint,
            });
        }
    }
    runs
}

/// Rotates `point` around `pivot` by `angle` radians (clockwise on screen).
fn rotate_point(point: (f32, f32), pivot: (f32, f32), angle: f32) -> (f32, f32) {
    if angle == 0.0 {
        return point;
    }
    let (sin, cos) = angle.sin_cos();
    let (dx, dy) = (point.0 - pivot.0, point.1 - pivot.1);
    (pivot.0 + dx * cos - dy * sin, pivot.1 + dx * sin + dy * cos)
}

#[allow(clippy::too_many_arguments)]
fn push_rect(
    out: &mut Vec<Vertex>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    info: &TextureInfo,
    source_x: f32,
    source_y: f32,
) {
    let width = info.width as f32;
    let height = info.height as f32;
    let frame_w = FRAME.min(width);
    let frame_h = FRAME.min(height);
    push_sprite(
        out, x0, y0, x1, y1, width, height, source_x, source_y, frame_w, frame_h, false, info.tint,
    );
}

/// Clamped texture coordinates of a source rectangle: `(u0, v0, u1, v1)`.
#[allow(clippy::too_many_arguments)]
fn sprite_uvs(
    texture_width: f32,
    texture_height: f32,
    source_x: f32,
    source_y: f32,
    source_width: f32,
    source_height: f32,
    flip_x: bool,
) -> (f32, f32, f32, f32) {
    let width = texture_width.max(1.0);
    let height = texture_height.max(1.0);
    let source_width = source_width.min(width);
    let source_height = source_height.min(height);
    let sx = source_x.min((width - source_width).max(0.0));
    let sy = source_y.min((height - source_height).max(0.0));
    let mut u0 = sx / width;
    let mut u1 = (sx + source_width) / width;
    if flip_x {
        std::mem::swap(&mut u0, &mut u1);
    }
    (u0, sy / height, u1, (sy + source_height) / height)
}

#[allow(clippy::too_many_arguments)]
fn push_sprite(
    out: &mut Vec<Vertex>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    texture_width: f32,
    texture_height: f32,
    source_x: f32,
    source_y: f32,
    source_width: f32,
    source_height: f32,
    flip_x: bool,
    color: [f32; 4],
) {
    let (u0, v0, u1, v1) = sprite_uvs(
        texture_width,
        texture_height,
        source_x,
        source_y,
        source_width,
        source_height,
        flip_x,
    );
    let vertex = |position, uv| Vertex {
        position,
        uv,
        color,
    };
    let top_left = vertex([x0, y0], [u0, v0]);
    let top_right = vertex([x1, y0], [u1, v0]);
    let bottom_left = vertex([x0, y1], [u0, v1]);
    let bottom_right = vertex([x1, y1], [u1, v1]);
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
    if tile.is_active() {
        return Some(block_color(tile.block));
    }
    if tile.wall != 0 {
        let [r, g, b, _] = block_color(tile.wall.wrapping_add(4096));
        return Some([r * 0.35, g * 0.35, b * 0.35, 1.0]);
    }
    if tile.liquid != 0 {
        return Some(match tile.liquid_kind {
            terraria_core::LiquidKind::Water => [0.1, 0.3, 0.9, 1.0],
            terraria_core::LiquidKind::Lava => [0.95, 0.3, 0.05, 1.0],
            terraria_core::LiquidKind::Honey => [0.9, 0.7, 0.1, 1.0],
            terraria_core::LiquidKind::Shimmer => [0.8, 0.3, 0.9, 1.0],
            terraria_core::LiquidKind::None => [0.2, 0.2, 0.2, 1.0],
        });
    }
    None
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

fn write_screenshot(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), RenderError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|err| RenderError::Save(format!("{}: {err}", parent.display())))?;
    }
    let file = std::fs::File::create(path)
        .map_err(|err| RenderError::Save(format!("{}: {err}", path.display())))?;
    let writer = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png = encoder
        .write_header()
        .map_err(|err| RenderError::Save(err.to_string()))?;
    png.write_image_data(rgba)
        .map_err(|err| RenderError::Save(err.to_string()))?;
    Ok(())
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

    fn info(width: u32, height: u32) -> TextureInfo {
        TextureInfo {
            width,
            height,
            tint: [1.0; 4],
        }
    }

    fn glyph(width: f32, height: f32, offset_x: f32, advance: f32) -> Glyph {
        Glyph {
            source_x: 0.0,
            source_y: 0.0,
            width,
            height,
            offset_x,
            offset_y: 0.0,
            advance,
        }
    }

    fn sprite(texture_id: u16, flip_x: bool) -> EntitySprite {
        EntitySprite {
            texture: SpriteKey::Npc(texture_id),
            bounds: Rect::new(0.0, 0.0, 32.0, 40.0),
            source: Some(Rect::new(0.0, 0.0, 16.0, 20.0)),
            flip_x,
            tint: [1.0; 4],
            natural_size: false,
            rotation: 0.0,
            pivot: (0.0, 0.0),
        }
    }

    #[test]
    fn natural_size_centers_the_texture_in_its_anchor() {
        let mut anchored = sprite(1, false);
        anchored.bounds = Rect::new(100.0, 100.0, 0.0, 0.0);
        anchored.natural_size = true;
        let runs = build_sprite_vertices(&[anchored], |_| Some((64, 80)));
        let quad = &runs[0].1;
        // The 64x80 sheet is centered on the anchor point.
        assert_eq!(quad[0].position, [68.0, 60.0]);
        assert_eq!(quad[5].position, [132.0, 140.0]);
    }

    #[test]
    fn rotated_sprites_turn_around_the_pivot() {
        let mut turned = sprite(1, false);
        turned.bounds = Rect::new(10.0, -10.0, 20.0, 20.0);
        turned.pivot = (10.0, 10.0);
        turned.rotation = std::f32::consts::FRAC_PI_2;
        let runs = build_sprite_vertices(&[turned], |_| Some((64, 80)));
        // The top-left corner (10,-10) turns to (30,10) around (10,10).
        let first = runs[0].1[0].position;
        assert!((first[0] - 30.0).abs() < 0.01, "{first:?}");
        assert!((first[1] - 10.0).abs() < 0.01, "{first:?}");
    }

    #[test]
    fn a_sprite_without_a_source_draws_the_whole_sheet() {
        let mut whole = sprite(1, false);
        whole.source = None;
        let runs = build_sprite_vertices(&[whole], |_| Some((64, 80)));
        assert_eq!(runs[0].1.len(), 6);
    }

    #[test]
    fn sprite_keys_name_their_sheets() {
        assert_eq!(SpriteKey::Npc(21).path(), "Images/NPC_21.xnb");
        assert_eq!(
            SpriteKey::PlayerPart("Player_Body_0").path(),
            "Images/Player_Body_0.xnb"
        );
    }

    #[test]
    fn sprite_batches_keep_layer_order() {
        // The same sheet on both sides of another one keeps three runs, so
        // the middle sprite stays on top.
        let sprites = [sprite(1, false), sprite(2, false), sprite(1, true)];
        let runs = build_sprite_vertices(&sprites, |key| {
            (key != SpriteKey::Npc(9)).then_some((64, 80))
        });
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].0, SpriteKey::Npc(1));
        assert_eq!(runs[0].1.len(), 6);
        assert_eq!(runs[1].0, SpriteKey::Npc(2));
        assert_eq!(runs[2].0, SpriteKey::Npc(1));
        assert_eq!(runs[2].1.len(), 6);
        // Adjacent quads of one sheet still share a run.
        let merged =
            build_sprite_vertices(&[sprite(1, false), sprite(1, true)], |_| Some((64, 80)));
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].1.len(), 12);
    }

    #[test]
    fn sprite_batches_skip_unknown_sheets() {
        let runs = build_sprite_vertices(&[sprite(9, false)], |_| None);
        assert_eq!(runs.len(), 0);
    }

    #[test]
    fn flipped_sprites_mirror_their_uvs() {
        let runs = build_sprite_vertices(&[sprite(1, false), sprite(1, true)], |_| Some((64, 80)));
        let quads = &runs[0].1;
        assert_eq!(quads[0].uv[0], 0.0);
        // The flipped quad starts from the frame's right edge.
        assert_eq!(quads[6].uv[0], 16.0 / 64.0);
        assert_eq!(quads[9].uv[0], 0.0);
    }

    #[test]
    fn icon_fit_preserves_aspect_ratio() {
        let destination = fit_rect(Rect::new(0.0, 0.0, 40.0, 40.0), 16.0, 20.0);
        assert_eq!(destination.width, 32.0);
        assert_eq!(destination.height, 40.0);
        assert_eq!(destination.x, 4.0);
        assert_eq!(destination.y, 0.0);
    }

    #[test]
    fn text_layout_advances_by_kerning() {
        let mut glyphs = HashMap::new();
        glyphs.insert('A', glyph(10.0, 10.0, 1.0, 12.0));
        glyphs.insert('B', glyph(8.0, 8.0, 2.0, 9.0));
        let quads = layout_text(&glyphs, '?', 29.0, "AB", 10.0, 20.0, 2.0);
        assert_eq!(quads.len(), 2);
        assert_eq!(quads[0].x0, 12.0);
        assert_eq!(quads[1].x0, 38.0);
    }

    #[test]
    fn newline_resets_the_pen() {
        let mut glyphs = HashMap::new();
        glyphs.insert('A', glyph(10.0, 10.0, 0.0, 12.0));
        let quads = layout_text(&glyphs, '?', 29.0, "A\nA", 5.0, 10.0, 1.0);
        assert_eq!(quads.len(), 2);
        assert_eq!(quads[1].x0, 5.0);
        assert_eq!(quads[1].y0, 39.0);
    }

    #[test]
    fn spaces_advance_without_emitting_quads() {
        let mut glyphs = HashMap::new();
        glyphs.insert(' ', glyph(1.0, 1.0, 0.0, 7.0));
        glyphs.insert('A', glyph(10.0, 10.0, 0.0, 12.0));
        let quads = layout_text(&glyphs, '?', 29.0, " A", 0.0, 0.0, 1.0);
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].x0, 7.0);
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
    fn a_block_becomes_one_textured_quad() {
        let mut world = World::new(1, 1).unwrap();
        world.set_tile(0, 0, block(1));
        let camera = Camera::new(64, 64);
        let mut infos = HashMap::new();
        infos.insert(TextureKey::Block(1), info(288, 270));
        let groups =
            build_grouped_vertices(&world, &camera, &infos, None, None, &TreeStyles::default());
        let vertices = groups.get(&TextureKey::Block(1)).unwrap();
        assert_eq!(vertices.len(), 6);
        assert!((vertices[0].uv[0] - 18.0 / 288.0).abs() < 0.0001);
        assert!((vertices[1].uv[1] - 34.0 / 270.0).abs() < 0.0001);
    }

    #[test]
    fn wall_frames_use_the_18_pixel_cell() {
        let mut world = World::new(1, 1).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                wall: 2,
                ..Tile::default()
            },
        );
        let camera = Camera::new(64, 64);
        let mut infos = HashMap::new();
        infos.insert(TextureKey::Wall(2), info(468, 180));
        let groups =
            build_grouped_vertices(&world, &camera, &infos, None, None, &TreeStyles::default());
        let first = groups[&TextureKey::Wall(2)][0];
        assert!((first.uv[0] - 18.0 / 468.0).abs() < 0.0001);
        assert!((first.uv[1] - 18.0 / 180.0).abs() < 0.0001);
    }

    #[test]
    fn frame_important_tiles_use_the_saved_frame() {
        let mut world = World::new(1, 1).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                block: 1,
                frame_x: 36,
                frame_y: 18,
                ..Tile::default()
            },
        );
        let camera = Camera::new(64, 64);
        let mut infos = HashMap::new();
        infos.insert(TextureKey::Block(1), info(288, 270));
        let groups =
            build_grouped_vertices(&world, &camera, &infos, None, None, &TreeStyles::default());
        let first = groups[&TextureKey::Block(1)][0];
        assert!((first.uv[0] - 36.0 / 288.0).abs() < 0.0001);
        assert!((first.uv[1] - 18.0 / 270.0).abs() < 0.0001);
    }

    #[test]
    fn rain_scales_with_intensity_and_moves() {
        let camera = Camera::new(320, 180);
        let mut dry = Vec::new();
        push_rain(&mut dry, &camera, 0.0, 0.0, 0.0);
        assert_eq!(dry.len(), 0);
        let mut light = Vec::new();
        push_rain(&mut light, &camera, 0.25, 0.0, 0.0);
        let mut heavy = Vec::new();
        push_rain(&mut heavy, &camera, 1.0, 0.0, 0.0);
        assert!(
            light.len() < heavy.len(),
            "{} vs {}",
            light.len(),
            heavy.len()
        );
        let mut later = Vec::new();
        push_rain(&mut later, &camera, 1.0, 0.05, 0.0);
        assert_ne!(heavy[0].position, later[0].position);
        // Wind slants the streaks sideways.
        let mut windy = Vec::new();
        push_rain(&mut windy, &camera, 1.0, 0.0, 1.0);
        assert_ne!(heavy[0].position[0], windy[0].position[0]);
    }

    #[test]
    fn the_star_field_is_sparse_but_present() {
        let camera = Camera::new(1280, 720);
        let mut night = Vec::new();
        push_stars(&mut night, &camera, 1.0);
        // Six vertices per star quad.
        let stars = night.len() / 6;
        assert!(stars >= 10, "only {stars} stars");
        let mut day = Vec::new();
        push_stars(&mut day, &camera, 0.0);
        assert_eq!(day.len(), 0);
    }

    #[test]
    fn palm_canopies_use_their_biome_sheet() {
        let mut world = World::new(8, 16).unwrap();
        for y in 4..8 {
            world.set_tile(
                2,
                y,
                Tile {
                    active: true,
                    block: 323,
                    ..Tile::default()
                },
            );
        }
        world.set_tile(
            2,
            8,
            Tile {
                active: true,
                block: 53,
                ..Tile::default()
            },
        );
        assert_eq!(palm_biome(&world, 2, 4), 0);
        let ocean = palm_canopy(0);
        assert_eq!(ocean.style, 15);
        assert!((ocean.row - 0.0).abs() < f32::EPSILON);
        let oasis = palm_canopy(5);
        assert_eq!(oasis.style, 21);
        assert!((oasis.row - 98.0).abs() < f32::EPSILON);
    }

    #[test]
    fn palm_canopy_samples_the_column_of_its_frame() {
        let mut world = World::new(8, 24).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                active: true,
                block: 323,
                frame_x: 110,
                ..Tile::default()
            },
        );
        world.set_tile(
            0,
            1,
            Tile {
                active: true,
                block: 53,
                ..Tile::default()
            },
        );
        let camera = Camera::new(128, 384);
        let mut infos = HashMap::new();
        infos.insert(TextureKey::Block(323), info(242, 176));
        infos.insert(TextureKey::TreeTop(15), info(246, 82));
        let groups =
            build_grouped_vertices(&world, &camera, &infos, None, None, &TreeStyles::default());
        let canopy = groups.get(&TextureKey::TreeTop(15)).expect("palm canopy");
        // frameX 110 is column 1 of the sheet.
        assert!((canopy[0].uv[0] - 82.0 / 246.0).abs() < 0.0001);
    }

    #[test]
    fn canopy_styles_follow_each_family() {
        // RustTest's saved variations.
        let variations = [2, 4, 0, 0, 1, 5, 0, 2, 3, 2, 5, 2, 0];
        let styles = TreeStyles::new([2858, 4200, 4200], &variations, 331.0, 4200);
        // Forest: area 0, variation 2 -> style 7.
        assert_eq!(styles.style(1000, 2, 200), 7);
        // Corruption always uses 1.
        assert_eq!(styles.style(1000, 23, 200), 1);
        // Jungle: base 2 above the surface, 13 below it.
        assert_eq!(styles.style(1000, 60, 200), 2);
        assert_eq!(styles.style(1000, 60, 400), 13);
        // Crimson and mushroom are fixed.
        assert_eq!(styles.style(1000, 199, 200), 5);
        assert_eq!(styles.style(1000, 70, 200), 14);
        // Hallow: variation 2 -> 20, variation 0 -> 3.
        assert_eq!(styles.style(1000, 109, 200), 20);
        // Snow without a stored variation uses 12, or 18 on every tenth x.
        assert_eq!(styles.style(1001, 147, 200), 12);
        assert_eq!(styles.style(1000, 147, 200), 18);
        // Snow side variants: even variation prefers the left half.
        let mut side = variations;
        side[6] = 2;
        let even = TreeStyles::new([2858, 4200, 4200], &side, 331.0, 4200);
        assert_eq!(even.style(1000, 147, 200), 16);
        assert_eq!(even.style(3200, 147, 200), 17);
        side[6] = 3;
        let odd = TreeStyles::new([2858, 4200, 4200], &side, 331.0, 4200);
        assert_eq!(odd.style(1000, 147, 200), 17);
        assert_eq!(odd.style(3200, 147, 200), 16);
    }

    #[test]
    fn tree_top_sizes_follow_the_style() {
        assert_eq!(tree_top_size(0), (80.0, 80.0));
        assert_eq!(tree_top_size(2), (114.0, 96.0));
        assert_eq!(tree_top_size(3), (80.0, 140.0));
        assert_eq!(tree_top_size(11), (116.0, 96.0));
        assert_eq!(tree_top_size(20), (80.0, 140.0));
        assert_eq!(tree_top_size(21), (114.0, 98.0));
        assert_eq!(tree_top_size(31), (116.0, 96.0));
    }

    #[test]
    fn the_trunk_group_follows_the_ground() {
        let mut world = World::new(4, 8).unwrap();
        world.set_tile(
            1,
            4,
            Tile {
                active: true,
                block: 5,
                ..Tile::default()
            },
        );
        let ground = |block| Tile {
            active: true,
            block,
            ..Tile::default()
        };
        let surface = TreeStyles::new([0; 3], &[], 100.0, 4);
        world.set_tile(1, 5, ground(60));
        assert_eq!(tree_group(&world, 1, 4, &surface), 2);
        // Jungle trees below the surface use their own group.
        let underground = TreeStyles::new([0; 3], &[], 2.0, 4);
        assert_eq!(tree_group(&world, 1, 4, &underground), 6);
        world.set_tile(1, 5, ground(147));
        assert_eq!(tree_group(&world, 1, 4, &surface), 4);
        world.set_tile(1, 5, ground(2));
        assert_eq!(tree_group(&world, 1, 4, &surface), 0);
    }

    #[test]
    fn half_blocks_draw_the_upper_frame_in_the_lower_half() {
        let mut world = World::new(1, 1).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                active: true,
                block: 1,
                frame_x: 36,
                frame_y: 18,
                flags: 1 << 20,
                ..Tile::default()
            },
        );
        let camera = Camera::new(64, 64);
        let mut infos = HashMap::new();
        infos.insert(TextureKey::Block(1), info(288, 270));
        let groups =
            build_grouped_vertices(&world, &camera, &infos, None, None, &TreeStyles::default());
        let first = groups[&TextureKey::Block(1)][0];
        assert!((first.uv[0] - 36.0 / 288.0).abs() < 0.0001);
        assert!((first.uv[1] - 18.0 / 270.0).abs() < 0.0001);
        // The quad starts at the middle of the tile.
        assert!((first.position[1] - 8.0).abs() < f32::EPSILON);
    }

    #[test]
    fn canopy_and_branches_are_recognized_by_their_frames() {
        let mut world = World::new(4, 8).unwrap();
        let canopy = Tile {
            active: true,
            block: 5,
            frame_x: 22,
            frame_y: 242,
            ..Tile::default()
        };
        let branch = Tile {
            active: true,
            block: 5,
            frame_x: 44,
            frame_y: 198,
            ..Tile::default()
        };
        let trunk = Tile {
            active: true,
            block: 5,
            frame_x: 0,
            frame_y: 22,
            ..Tile::default()
        };
        world.set_tile(1, 4, canopy);
        world.set_tile(1, 5, branch);
        world.set_tile(1, 6, trunk);
        // Only the canopy frame anchors a canopy, and its variant comes from
        // the frame row.
        let styles = TreeStyles::default();
        assert_eq!(tree_top_style(&world, 1, 4, &styles), Some(0));
        assert_eq!(tree_top_style(&world, 1, 5, &styles), None);
        assert_eq!(tree_top_style(&world, 1, 6, &styles), None);
        assert_eq!(tree_frame(&canopy), 2);
        // frameX 44 is a right branch, frameX 0 is not a branch at all.
        assert_eq!(tree_branch_cell(&world, 1, 5, &styles), Some((true, 0, 0)));
        assert_eq!(tree_branch_cell(&world, 1, 6, &styles), None);
    }

    #[test]
    fn tree_frames_start_at_the_sheet_cell() {
        let world = World::new(4, 4).unwrap();
        let tree = Tile {
            active: true,
            block: 5,
            frame_x: 44,
            frame_y: 22,
            ..Tile::default()
        };
        assert_eq!(block_source(&tree, &world, 0, 0), (44.0, 22.0));
        let stone = Tile {
            active: true,
            block: 1,
            frame_x: 36,
            frame_y: 18,
            ..Tile::default()
        };
        assert_eq!(block_source(&stone, &world, 0, 0), (36.0, 18.0));
    }

    #[test]
    fn a_carried_torch_lights_nearby_tiles_warmly() {
        let dark = [0.0; 4];
        let source = (100.0, 100.0);
        let near = torch_glow(dark, (6, 6), source);
        let mid = torch_glow(dark, (12, 6), source);
        let far = torch_glow(dark, (40, 40), source);
        assert!(near[0] > near[1] && near[1] > near[2], "warm {near:?}");
        assert!(near[0] > mid[0], "{near:?} vs {mid:?}");
        assert_eq!(far, dark);
    }

    #[test]
    fn walls_are_emitted_before_blocks() {
        let mut world = World::new(1, 1).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                block: 3,
                wall: 2,
                ..Tile::default()
            },
        );
        let camera = Camera::new(64, 64);
        let mut infos = HashMap::new();
        infos.insert(TextureKey::Block(3), info(288, 270));
        infos.insert(TextureKey::Wall(2), info(468, 180));
        let groups =
            build_grouped_vertices(&world, &camera, &infos, None, None, &TreeStyles::default());
        let keys: Vec<_> = groups.keys().copied().collect();
        assert_eq!(keys, [TextureKey::Wall(2), TextureKey::Block(3)]);
    }

    #[test]
    fn liquids_are_emitted_after_blocks() {
        let mut world = World::new(1, 1).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                block: 3,
                wall: 2,
                liquid: 255,
                liquid_kind: LiquidKind::Water,
                ..Tile::default()
            },
        );
        let camera = Camera::new(64, 64);
        let mut infos = HashMap::new();
        infos.insert(TextureKey::Block(3), info(288, 270));
        infos.insert(TextureKey::Wall(2), info(468, 180));
        let groups =
            build_grouped_vertices(&world, &camera, &infos, None, None, &TreeStyles::default());
        let keys: Vec<_> = groups.keys().copied().collect();
        assert_eq!(
            keys,
            [
                TextureKey::Wall(2),
                TextureKey::Block(3),
                TextureKey::Liquid
            ]
        );
        assert_eq!(groups[&TextureKey::Liquid].len(), 6);
    }

    #[test]
    fn empty_air_is_not_emitted() {
        let world = World::new(2, 2).unwrap();
        let camera = Camera::new(64, 64);
        let groups = build_grouped_vertices(
            &world,
            &camera,
            &HashMap::new(),
            None,
            None,
            &TreeStyles::default(),
        );
        assert!(groups.is_empty());
    }
}
