//! Dropped item entities.
//!
//! A drop falls with gravity, rests on solid tiles and can be collected after
//! a short delay. Partial collection keeps the leftover stack in the world.

// Physics coordinates are f32; tile indices are bounded by the world.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_world::world::World;

use crate::collision::{TileRegistry, rect_collision};
use crate::inventory::Inventory;
use crate::item::{ItemRegistry, ItemStack};

const GRAVITY: f32 = 1200.0;
const MAX_FALL: f32 = 700.0;
const MAX_SUBSTEP: f32 = 8.0;
const SIZE: f32 = 16.0;
const PICKUP_DELAY: f32 = 0.5;

/// An item stack lying in the world.
#[derive(Debug, Clone)]
pub struct ItemDrop {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    width: f32,
    height: f32,
    item: ItemStack,
    pickup_delay: f32,
    remaining: Option<f32>,
    active: bool,
    net_id: Option<i16>,
}

impl ItemDrop {
    /// Creates a drop at `(x, y)`.
    #[must_use]
    pub fn new(item: ItemStack, x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            width: SIZE,
            height: SIZE,
            item,
            pickup_delay: PICKUP_DELAY,
            remaining: None,
            active: true,
            net_id: None,
        }
    }

    /// Gives the drop a finite lifetime in seconds.
    #[must_use]
    pub fn with_lifetime(mut self, seconds: f32) -> Self {
        self.remaining = Some(seconds.max(0.0));
        self
    }

    /// Tags the drop with the server's item id.
    #[must_use]
    pub fn with_net_id(mut self, net_id: i16) -> Self {
        self.net_id = Some(net_id);
        self
    }

    /// Server item id, when this drop comes from the network.
    #[must_use]
    pub fn net_id(&self) -> Option<i16> {
        self.net_id
    }

    /// Remaining lifetime, if finite.
    #[must_use]
    pub fn remaining_lifetime(&self) -> Option<f32> {
        self.remaining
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

    /// Horizontal velocity.
    #[must_use]
    pub fn vx(&self) -> f32 {
        self.vx
    }

    /// Vertical velocity.
    #[must_use]
    pub fn vy(&self) -> f32 {
        self.vy
    }

    /// Remaining stack.
    #[must_use]
    pub fn item(&self) -> ItemStack {
        self.item
    }

    /// Whether the drop still exists.
    #[must_use]
    pub fn active(&self) -> bool {
        self.active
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

    /// Moves the drop (used by network sync).
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    /// Advances gravity, movement and the pickup delay.
    pub fn update(&mut self, dt: f32, world: &World, registry: &TileRegistry) {
        if !self.active {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);
        if let Some(remaining) = &mut self.remaining {
            *remaining -= dt;
            if *remaining <= 0.0 {
                self.active = false;
                return;
            }
        }
        self.pickup_delay = (self.pickup_delay - dt).max(0.0);
        self.vy = (self.vy + GRAVITY * dt).min(MAX_FALL);

        let dx = self.vx * dt;
        if dx != 0.0 {
            self.x += dx;
            if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
                self.x -= dx;
                self.vx = 0.0;
            }
        }
        let dy = self.vy * dt;
        let steps = (dy.abs() / MAX_SUBSTEP).ceil().max(1.0) as usize;
        let step = dy / steps as f32;
        for _ in 0..steps {
            self.y += step;
            if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
                self.y -= step;
                self.vy = 0.0;
                break;
            }
        }
    }

    /// Tries to collect the drop into `inventory`.
    ///
    /// Returns `true` when the whole stack was collected.
    pub fn try_pickup(
        &mut self,
        player: Rect,
        inventory: &mut Inventory,
        registry: &ItemRegistry,
    ) -> bool {
        if !self.active || self.pickup_delay > 0.0 || !self.bounds().intersects(&player) {
            return false;
        }
        let leftover = inventory.add(self.item.item, self.item.stack, registry);
        if leftover == 0 {
            self.active = false;
            true
        } else {
            self.item.stack = leftover;
            false
        }
    }
}
