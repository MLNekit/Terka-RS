//! Projectiles and their hit detection.

// Physics coordinates are f32; tile indices are bounded by the world.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_world::world::World;

use crate::collision::{TileRegistry, rect_collision};
use crate::npc::Npc;

const PROJECTILE_SIZE: f32 = 8.0;
const DEFAULT_LIFE: f32 = 3.0;
const MAX_SUBSTEP: f32 = 8.0;
/// Push speed applied to an NPC on hit.
const KNOCKBACK_SPEED: f32 = 140.0;
/// Seconds an NPC is pushed before its AI resumes.
const KNOCKBACK_SECONDS: f32 = 0.18;

/// Kind of projectile, shared by client and server.
///
/// Ids are the prototype's own space; the Terraria texture mapping lives in
/// `docs/specs/projectiles.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProjectileType {
    /// Unclassified projectile.
    #[default]
    Generic = 0,
    /// Arrow shot by a bow.
    Arrow = 1,
    /// Eye of Cthulhu laser.
    EyeLaser = 2,
    /// Harpy feather.
    Feather = 3,
    /// Hornet stinger.
    Stinger = 4,
    /// Dark Caster water sphere.
    WaterSphere = 5,
    /// Skeletron skull.
    Skull = 6,
}

impl ProjectileType {
    /// Raw id stored in snapshots.
    #[must_use]
    pub fn id(self) -> u16 {
        self as u16
    }

    /// Type for a raw id, if known.
    #[must_use]
    pub fn from_id(id: u16) -> Option<Self> {
        Some(match id {
            0 => Self::Generic,
            1 => Self::Arrow,
            2 => Self::EyeLaser,
            3 => Self::Feather,
            4 => Self::Stinger,
            5 => Self::WaterSphere,
            6 => Self::Skull,
            _ => return None,
        })
    }
}

/// A moving projectile that damages NPCs and stops on solid tiles.
#[derive(Debug, Clone)]
pub struct Projectile {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    width: f32,
    height: f32,
    damage: i32,
    life: f32,
    active: bool,
    net_id: Option<i16>,
    owner: Option<u8>,
    kind: ProjectileType,
}

impl Projectile {
    /// Creates an 8×8 projectile with a three-second lifetime.
    #[must_use]
    pub fn new(x: f32, y: f32, vx: f32, vy: f32, damage: i32) -> Self {
        Self {
            x,
            y,
            vx,
            vy,
            width: PROJECTILE_SIZE,
            height: PROJECTILE_SIZE,
            damage: damage.max(0),
            life: DEFAULT_LIFE,
            active: true,
            net_id: None,
            owner: None,
            kind: ProjectileType::Generic,
        }
    }

    /// Kind of projectile, for sprites and sync.
    #[must_use]
    pub fn kind(&self) -> ProjectileType {
        self.kind
    }

    /// Sets the projectile kind.
    #[must_use]
    pub fn with_kind(mut self, kind: ProjectileType) -> Self {
        self.kind = kind;
        self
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

    /// Server network id, when assigned.
    #[must_use]
    pub fn net_id(&self) -> Option<i16> {
        self.net_id
    }

    /// Owning player slot, when known.
    #[must_use]
    pub fn owner(&self) -> Option<u8> {
        self.owner
    }

    /// Tags the projectile with a server network id.
    #[must_use]
    pub fn with_net_id(mut self, net_id: i16) -> Self {
        self.net_id = Some(net_id);
        self
    }

    /// Tags the projectile with its owning player slot.
    #[must_use]
    pub fn with_owner(mut self, owner: u8) -> Self {
        self.owner = Some(owner);
        self
    }

    /// Overrides position (network snapshots).
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    /// Overrides velocity (network snapshots).
    pub fn set_velocity(&mut self, vx: f32, vy: f32) {
        self.vx = vx;
        self.vy = vy;
    }

    /// Damage on hit.
    #[must_use]
    pub fn damage(&self) -> i32 {
        self.damage
    }

    /// Remaining lifetime in seconds.
    #[must_use]
    pub fn life(&self) -> f32 {
        self.life
    }

    /// Whether the projectile can still hit or move.
    #[must_use]
    pub fn active(&self) -> bool {
        self.active
    }

    /// Hitbox in world pixels.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    /// Moves the projectile, expiring it on timeout or solid terrain.
    pub fn update(&mut self, dt: f32, world: &World, registry: &TileRegistry) {
        if !self.active {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);
        self.life -= dt;
        if self.life <= 0.0 {
            self.active = false;
            return;
        }
        let dx = self.vx * dt;
        let dy = self.vy * dt;
        let distance = dx.abs().max(dy.abs());
        let steps = (distance / MAX_SUBSTEP).ceil().max(1.0) as usize;
        let step_x = dx / steps as f32;
        let step_y = dy / steps as f32;
        for _ in 0..steps {
            self.x += step_x;
            self.y += step_y;
            if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
                self.active = false;
                return;
            }
        }
    }

    /// Damages `npc` if the hitboxes overlap. Returns whether it hit.
    ///
    /// A hit also knocks the NPC back along the projectile's direction.
    pub fn hit_npc(&mut self, npc: &mut Npc) -> bool {
        if !self.active || !npc.active() || !self.bounds().intersects(&npc.bounds()) {
            return false;
        }
        npc.take_damage(self.damage);
        let length = (self.vx * self.vx + self.vy * self.vy).sqrt().max(1.0);
        npc.apply_knockback(
            self.vx / length * KNOCKBACK_SPEED,
            self.vy / length * KNOCKBACK_SPEED,
            KNOCKBACK_SECONDS,
        );
        self.active = false;
        true
    }
}
