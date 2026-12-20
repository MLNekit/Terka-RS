//! winit application loop.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use terraria_assets::{AssetCache, AssetCatalog, TerrariaInstall};
use terraria_entities::collision::TileRegistry;
use terraria_entities::player::{Input, PLAYER_HEIGHT, PLAYER_WIDTH, Player};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::camera::{Camera, TILE_SIZE};
use crate::loader::LoadedWorld;
use crate::render::Renderer;

const FIXED_DT: f32 = 1.0 / 60.0;

/// Runs the client until the window closes or `max_frames` frames were drawn.
pub fn run(
    loaded: LoadedWorld,
    install: TerrariaInstall,
    max_frames: Option<u64>,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(loaded, install, max_frames);
    event_loop.run_app(&mut app)?;
    Ok(())
}

struct App {
    world: terraria_world::world::World,
    install: TerrariaInstall,
    camera: Camera,
    player: Player,
    tile_registry: TileRegistry,
    last_update: Instant,
    accumulator: f32,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    keys: HashSet<KeyCode>,
    max_frames: Option<u64>,
    frames: u64,
}

impl App {
    // Spawn coordinates are bounded by the world dimensions.
    #[allow(clippy::cast_precision_loss)]
    fn new(loaded: LoadedWorld, install: TerrariaInstall, max_frames: Option<u64>) -> Self {
        let mut camera = Camera::new(1280, 720);
        camera.center_tile(loaded.info.spawn_x(), loaded.info.spawn_y());
        let player = Player::new(
            loaded.info.spawn_x() as f32 * TILE_SIZE - PLAYER_WIDTH / 2.0,
            loaded.info.spawn_y() as f32 * TILE_SIZE - PLAYER_HEIGHT,
        );
        Self {
            world: loaded.world,
            install,
            camera,
            player,
            tile_registry: loaded.tile_registry,
            last_update: Instant::now(),
            accumulator: 0.0,
            window: None,
            renderer: None,
            keys: HashSet::new(),
            max_frames,
            frames: 0,
        }
    }

    fn input(&self) -> Input {
        Input {
            left: self.keys.contains(&KeyCode::KeyA) || self.keys.contains(&KeyCode::ArrowLeft),
            right: self.keys.contains(&KeyCode::KeyD) || self.keys.contains(&KeyCode::ArrowRight),
            jump: self.keys.contains(&KeyCode::Space)
                || self.keys.contains(&KeyCode::KeyW)
                || self.keys.contains(&KeyCode::ArrowUp),
            down: self.keys.contains(&KeyCode::KeyS) || self.keys.contains(&KeyCode::ArrowDown),
        }
    }

    fn update_player(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_update).as_secs_f32().min(0.25);
        self.last_update = now;
        self.accumulator += dt;
        let input = self.input();
        while self.accumulator >= FIXED_DT {
            self.player
                .update(FIXED_DT, input, &self.world, &self.tile_registry);
            self.accumulator -= FIXED_DT;
        }
        let (center_x, center_y) = self.player.center();
        self.camera.center_world(center_x, center_y);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("Terraria-RS")
            .with_inner_size(LogicalSize::new(1280.0, 720.0));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(err) => {
                eprintln!("failed to create window: {err}");
                event_loop.exit();
                return;
            }
        };
        let size = window.inner_size();
        self.camera.set_viewport(size.width, size.height);
        let catalog = match AssetCatalog::scan(&self.install) {
            Ok(catalog) => catalog,
            Err(err) => {
                eprintln!("failed to scan assets: {err}");
                event_loop.exit();
                return;
            }
        };
        match Renderer::new(window.clone(), AssetCache::new(catalog)) {
            Ok(renderer) => self.renderer = Some(renderer),
            Err(err) => {
                eprintln!("failed to create renderer: {err}");
                event_loop.exit();
                return;
            }
        }
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self
            .window
            .as_ref()
            .is_some_and(|window| window.id() != window_id)
        {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.camera.set_viewport(size.width, size.height);
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                let Some(renderer) = &mut self.renderer else {
                    return;
                };
                if let Err(err) = renderer.render(&self.world, &self.camera, Some(&self.player)) {
                    eprintln!("render error: {err}");
                    event_loop.exit();
                    return;
                }
                self.frames += 1;
                if self.max_frames.is_some_and(|max| self.frames >= max) {
                    let (loaded, missing) = renderer.texture_stats();
                    println!(
                        "rendered {} frames ({} textures loaded, {} missing, {} draw calls)",
                        self.frames,
                        loaded,
                        missing,
                        renderer.last_draw_calls()
                    );
                    event_loop.exit();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if event.state == ElementState::Pressed && code == KeyCode::Escape {
                    event_loop.exit();
                    return;
                }
                if event.state == ElementState::Pressed {
                    self.keys.insert(code);
                } else {
                    self.keys.remove(&code);
                }
            }
            WindowEvent::Focused(false) => self.keys.clear(),
            WindowEvent::MouseWheel { delta, .. } => {
                let factor = match delta {
                    MouseScrollDelta::LineDelta(_, y) => 1.1f32.powf(y),
                    MouseScrollDelta::PixelDelta(position) => 1.0 + position.y as f32 * 0.002,
                };
                self.camera.zoom_by(factor);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        self.update_player();
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
