//! Player movement and tile collision.
//!
//! Units are world pixels and seconds. The constants are provisional values
//! chosen for a stable 60 Hz prototype; exact Terraria constants are a parity
//! task once the original values are reconstructed.

// Physics coordinates are f32; tile indices are bounded by the world size.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Tile;
use terraria_world::world::World;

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
    /// Move down / drop through.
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

    /// Whether the player stands on a solid tile.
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
    pub fn update<F>(&mut self, dt: f32, input: Input, world: &World, is_solid: F)
    where
        F: Fn(&Tile) -> bool,
    {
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
                self.move_x(step_x, world, &is_solid);
            }
            if step_y != 0.0 {
                self.move_y(step_y, world, &is_solid);
            }
        }
        if Self::collides_rect(
            self.x,
            self.y + self.height,
            self.width,
            1.0,
            world,
            &is_solid,
        ) {
            self.on_ground = true;
        }
    }

    fn move_x<F>(&mut self, dx: f32, world: &World, is_solid: &F)
    where
        F: Fn(&Tile) -> bool,
    {
        let old = self.x;
        self.x += dx;
        if Self::collides_rect(self.x, self.y, self.width, self.height, world, is_solid) {
            self.x = old;
            self.vx = 0.0;
        }
    }

    fn move_y<F>(&mut self, dy: f32, world: &World, is_solid: &F)
    where
        F: Fn(&Tile) -> bool,
    {
        let old = self.y;
        self.y += dy;
        if Self::collides_rect(self.x, self.y, self.width, self.height, world, is_solid) {
            self.y = old;
            if dy > 0.0 {
                self.on_ground = true;
            }
            self.vy = 0.0;
        }
    }

    fn collides_rect<F>(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        world: &World,
        is_solid: &F,
    ) -> bool
    where
        F: Fn(&Tile) -> bool,
    {
        let min_x = (x / TILE).floor() as i32;
        let max_x = ((x + width - EPSILON) / TILE).floor() as i32;
        let min_y = (y / TILE).floor() as i32;
        let max_y = ((y + height - EPSILON) / TILE).floor() as i32;
        for ty in min_y..=max_y {
            for tx in min_x..=max_x {
                let solid = match (usize::try_from(tx), usize::try_from(ty)) {
                    (Ok(tx), Ok(ty)) => world.tile(tx, ty).is_none_or(is_solid),
                    _ => true,
                };
                if !solid {
                    continue;
                }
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
