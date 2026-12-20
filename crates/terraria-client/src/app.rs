//! winit application loop.

use std::collections::HashSet;
use std::sync::Arc;

use terraria_assets::{AssetCache, AssetCatalog, TerrariaInstall};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::camera::Camera;
use crate::loader::LoadedWorld;
use crate::render::Renderer;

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
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    keys: HashSet<KeyCode>,
    max_frames: Option<u64>,
    frames: u64,
}

impl App {
    fn new(loaded: LoadedWorld, install: TerrariaInstall, max_frames: Option<u64>) -> Self {
        let mut camera = Camera::new(1280, 720);
        camera.center_tile(loaded.info.spawn_x(), loaded.info.spawn_y());
        Self {
            world: loaded.world,
            install,
            camera,
            window: None,
            renderer: None,
            keys: HashSet::new(),
            max_frames,
            frames: 0,
        }
    }

    fn apply_camera_input(&mut self) {
        const SPEED: f32 = 12.0;
        let mut dx = 0.0;
        let mut dy = 0.0;
        if self.keys.contains(&KeyCode::KeyA) || self.keys.contains(&KeyCode::ArrowLeft) {
            dx -= SPEED;
        }
        if self.keys.contains(&KeyCode::KeyD) || self.keys.contains(&KeyCode::ArrowRight) {
            dx += SPEED;
        }
        if self.keys.contains(&KeyCode::KeyW) || self.keys.contains(&KeyCode::ArrowUp) {
            dy -= SPEED;
        }
        if self.keys.contains(&KeyCode::KeyS) || self.keys.contains(&KeyCode::ArrowDown) {
            dy += SPEED;
        }
        if dx != 0.0 || dy != 0.0 {
            self.camera.pan_screen(dx, dy);
        }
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
                if let Err(err) = renderer.render(&self.world, &self.camera) {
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
        self.apply_camera_input();
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
