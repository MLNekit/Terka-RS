//! Hostile NPC entities.
//!
//! The first implementation is a grounded walker: gravity, horizontal patrol,
//! wall reversal, life and contact damage. Specific Terraria NPC AI is added
//! per NPC type later.

// Physics coordinates are f32; tile indices are bounded by the world.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_world::world::World;

use crate::collision::{TileRegistry, rect_collision};
use crate::player::Player;

const GRAVITY: f32 = 1500.0;
const MAX_FALL: f32 = 900.0;
const WALK_SPEED: f32 = 60.0;
const MAX_SUBSTEP: f32 = 8.0;

/// A hostile NPC with a hitbox, life and contact damage.
#[derive(Debug, Clone)]
pub struct Npc {
    id: u16,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    width: f32,
    height: f32,
    life: i32,
    max_life: i32,
    contact_damage: i32,
    direction: f32,
    active: bool,
    on_ground: bool,
}

impl Npc {
    /// Creates a walker with its top-left corner at `(x, y)`.
    #[must_use]
    pub fn new(
        id: u16,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        life: i32,
        contact_damage: i32,
    ) -> Self {
        Self {
            id,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            width: width.max(1.0),
            height: height.max(1.0),
            life: life.max(1),
            max_life: life.max(1),
            contact_damage: contact_damage.max(0),
            direction: 1.0,
            active: true,
            on_ground: false,
        }
    }

    /// NPC type id.
    #[must_use]
    pub fn id(&self) -> u16 {
        self.id
    }

    /// Left edge.
    #[must_use]
    pub fn x(&self) -> f32 {
        self.x
    }

    /// Top edge.
    #[must_use]
    pub fn y(&self) -> f32 {
        self.y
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

    /// Current life.
    #[must_use]
    pub fn life(&self) -> i32 {
        self.life
    }

    /// Maximum life.
    #[must_use]
    pub fn max_life(&self) -> i32 {
        self.max_life
    }

    /// Contact damage.
    #[must_use]
    pub fn contact_damage(&self) -> i32 {
        self.contact_damage
    }

    /// Whether the NPC is alive.
    #[must_use]
    pub fn active(&self) -> bool {
        self.active
    }

    /// Whether the NPC stands on a tile.
    #[must_use]
    pub fn on_ground(&self) -> bool {
        self.on_ground
    }

    /// Hitbox in world pixels.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    /// Overrides velocity.
    pub fn set_velocity(&mut self, vx: f32, vy: f32) {
        self.vx = vx;
        self.vy = vy;
    }

    /// Applies damage. Returns `true` when this hit killed the NPC.
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if !self.active || amount <= 0 {
            return false;
        }
        self.life = (self.life - amount).max(0);
        if self.life == 0 {
            self.active = false;
            return true;
        }
        false
    }

    /// Damages the player on contact, respecting the player's i-frames.
    pub fn damage_player(&self, player: &mut Player) -> bool {
        if !self.active || !self.bounds().intersects(&player.bounds()) {
            return false;
        }
        player.take_damage(self.contact_damage)
    }

    /// Advances the walker.
    pub fn update(&mut self, dt: f32, world: &World, registry: &TileRegistry) {
        if !self.active {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);

        self.vx = self.direction * WALK_SPEED;
        let dx = self.vx * dt;
        self.x += dx;
        if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
            self.x -= dx;
            self.direction = -self.direction;
        }

        self.vy = (self.vy + GRAVITY * dt).min(MAX_FALL);
        let dy = self.vy * dt;
        let steps = (dy.abs() / MAX_SUBSTEP).ceil().max(1.0) as usize;
        let step = dy / steps as f32;
        self.on_ground = false;
        for _ in 0..steps {
            self.y += step;
            if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
                self.y -= step;
                self.vy = 0.0;
                if step > 0.0 {
                    self.on_ground = true;
                }
                break;
            }
        }
    }
}
