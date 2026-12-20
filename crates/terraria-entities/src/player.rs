//! Player movement and tile collision.
//!
//! Units are world pixels and seconds. The constants are provisional values
//! chosen for a stable 60 Hz prototype; exact Terraria constants are a parity
//! task once the original values are reconstructed.

// Physics coordinates are f32; tile indices are bounded by the world size.
#![allow(clippy::cast_precision_loss)]

use terraria_world::world::World;

use crate::collision::{CollisionKind, TileRegistry, collision_kind, slope_overlaps_rect};

/// Player hitbox width in pixels.
pub const PLAYER_WIDTH: f32 = 20.0;
/// Player hitbox height in pixels.
pub const PLAYER_HEIGHT: f32 = 42.0;
const TILE: f32 = 16.0;
const GRAVITY: f32 = 1500.0;
const MAX_FALL: f32 = 900.0;
const MOVE_ACCELERATION: f32 = 2400.0;
const MAX_MOVE_SPEED: f32 = 180.0;
const GROUND_FRICTION: f32 = 3000.0;
const AIR_FRICTION: f32 = 300.0;
const JUMP_SPEED: f32 = 480.0;
const MAX_SUBSTEP: f32 = 8.0;
const EPSILON: f32 = 0.001;

/// Movement requested for one update.
// Independent buttons, not states of one machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Input {
    /// Move left.
    pub left: bool,
    /// Move right.
    pub right: bool,
    /// Jump (held or pressed).
    pub jump: bool,
    /// Move down / drop through a platform.
    pub down: bool,
}

/// A player hitbox with velocity.
#[derive(Debug, Clone, Copy)]
pub struct Player {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    width: f32,
    height: f32,
    on_ground: bool,
    jump_latch: bool,
}

impl Player {
    /// Creates a player with its top-left corner at `(x, y)`.
    #[must_use]
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            width: PLAYER_WIDTH,
            height: PLAYER_HEIGHT,
            on_ground: false,
            jump_latch: false,
        }
    }

    /// Left edge in world pixels.
    #[must_use]
    pub fn x(&self) -> f32 {
        self.x
    }

    /// Top edge in world pixels.
    #[must_use]
    pub fn y(&self) -> f32 {
        self.y
    }

    /// Horizontal velocity in pixels per second.
    #[must_use]
    pub fn vx(&self) -> f32 {
        self.vx
    }

    /// Vertical velocity in pixels per second.
    #[must_use]
    pub fn vy(&self) -> f32 {
        self.vy
    }

    /// Hitbox width.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Hitbox height.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.height
    }

    /// Whether the player stands on a solid tile or platform.
    #[must_use]
    pub fn on_ground(&self) -> bool {
        self.on_ground
    }

    /// Center in world pixels.
    #[must_use]
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// Overrides velocity (used by teleports and tests).
    pub fn set_velocity(&mut self, vx: f32, vy: f32) {
        self.vx = vx;
        self.vy = vy;
    }

    /// Advances the player by `dt` seconds.
    pub fn update(&mut self, dt: f32, input: Input, world: &World, registry: &TileRegistry) {
        let dt = dt.clamp(0.0, 0.25);
        if dt == 0.0 {
            return;
        }

        let direction = i8::from(input.right) - i8::from(input.left);
        if direction != 0 {
            let target = f32::from(direction) * MAX_MOVE_SPEED;
            let acceleration = if self.on_ground {
                MOVE_ACCELERATION
            } else {
                MOVE_ACCELERATION * 0.6
            };
            self.vx = approach(self.vx, target, acceleration * dt);
        } else {
            let friction = if self.on_ground {
                GROUND_FRICTION
            } else {
                AIR_FRICTION
            };
            self.vx = approach(self.vx, 0.0, friction * dt);
        }

        if input.jump && self.on_ground && !self.jump_latch {
            self.vy = -JUMP_SPEED;
            self.on_ground = false;
            self.jump_latch = true;
        } else if !input.jump {
            self.jump_latch = false;
        }

        self.vy = (self.vy + GRAVITY * dt).min(MAX_FALL);

        let dx = self.vx * dt;
        let dy = self.vy * dt;
        let distance = dx.abs().max(dy.abs());
        let steps = (distance / MAX_SUBSTEP).ceil().max(1.0) as usize;
        let step_x = dx / steps as f32;
        let step_y = dy / steps as f32;
        self.on_ground = false;
        for _ in 0..steps {
            if step_x != 0.0 {
                self.move_x(step_x, world, registry);
            }
            if step_y != 0.0 {
                self.move_y(step_y, world, registry, !input.down);
            }
        }
        let feet = self.y + self.height;
        let on_platform = !input.down
            && self
                .platform_landing(self.y - 1.0, self.y, world, registry)
                .is_some();
        if Self::collides_rect(self.x, feet, self.width, 1.0, world, registry) || on_platform {
            self.on_ground = true;
        }
    }

    fn move_x(&mut self, dx: f32, world: &World, registry: &TileRegistry) {
        let old = self.x;
        self.x += dx;
        if Self::collides_rect(self.x, self.y, self.width, self.height, world, registry) {
            self.x = old;
            self.vx = 0.0;
        }
    }

    fn move_y(&mut self, dy: f32, world: &World, registry: &TileRegistry, allow_platform: bool) {
        let old = self.y;
        self.y += dy;
        if Self::collides_rect(self.x, self.y, self.width, self.height, world, registry) {
            self.y = old;
            if dy > 0.0 {
                self.on_ground = true;
            }
            self.vy = 0.0;
            return;
        }
        if dy > 0.0
            && allow_platform
            && let Some(top) = self.platform_landing(old, self.y, world, registry)
        {
            self.y = top - self.height;
            self.vy = 0.0;
            self.on_ground = true;
        }
    }

    fn platform_landing(
        &self,
        old_y: f32,
        new_y: f32,
        world: &World,
        registry: &TileRegistry,
    ) -> Option<f32> {
        let old_bottom = old_y + self.height;
        let new_bottom = new_y + self.height;
        if new_bottom <= old_bottom {
            return None;
        }
        let min_x = (self.x / TILE).floor() as i32;
        let max_x = ((self.x + self.width - EPSILON) / TILE).floor() as i32;
        let min_y = (old_bottom / TILE).floor() as i32;
        let max_y = (new_bottom / TILE).floor() as i32;
        let mut best: Option<f32> = None;
        for ty in min_y..=max_y {
            for tx in min_x..=max_x {
                let (Ok(ux), Ok(uy)) = (usize::try_from(tx), usize::try_from(ty)) else {
                    continue;
                };
                let Some(tile) = world.tile(ux, uy) else {
                    continue;
                };
                if collision_kind(tile, registry) != CollisionKind::Platform {
                    continue;
                }
                let top = ty as f32 * TILE;
                if top + EPSILON >= old_bottom && top <= new_bottom + EPSILON {
                    best = Some(best.map_or(top, |current: f32| current.min(top)));
                }
            }
        }
        best
    }

    fn collides_rect(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        world: &World,
        registry: &TileRegistry,
    ) -> bool {
        let min_x = (x / TILE).floor() as i32;
        let max_x = ((x + width - EPSILON) / TILE).floor() as i32;
        let min_y = (y / TILE).floor() as i32;
        let max_y = ((y + height - EPSILON) / TILE).floor() as i32;
        for ty in min_y..=max_y {
            for tx in min_x..=max_x {
                let (kind, tile_x, tile_y) = match (usize::try_from(tx), usize::try_from(ty)) {
                    (Ok(ux), Ok(uy)) => (
                        world
                            .tile(ux, uy)
                            .map_or(CollisionKind::Solid, |tile| collision_kind(tile, registry)),
                        ux,
                        uy,
                    ),
                    _ => (CollisionKind::Solid, 0, 0),
                };
                match kind {
                    CollisionKind::None | CollisionKind::Platform => {}
                    CollisionKind::Solid => {
                        let tile_x = tx as f32 * TILE;
                        let tile_y = ty as f32 * TILE;
                        if x < tile_x + TILE
                            && x + width > tile_x
                            && y < tile_y + TILE
                            && y + height > tile_y
                        {
                            return true;
                        }
                    }
                    CollisionKind::Slope(slope) => {
                        if slope_overlaps_rect(slope, tile_x, tile_y, x, y, width, height) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

fn approach(current: f32, target: f32, delta: f32) -> f32 {
    if current < target {
        (current + delta).min(target)
    } else {
        (current - delta).max(target)
    }
}
