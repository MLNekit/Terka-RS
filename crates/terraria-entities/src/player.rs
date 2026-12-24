//! Player movement and tile collision.
//!
//! Units are world pixels and seconds. The constants are provisional values
//! chosen for a stable 60 Hz prototype; exact Terraria constants are a parity
//! task once the original values are reconstructed.

// Physics coordinates are f32; tile indices are bounded by the world size.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_world::world::World;

use crate::accessory::{ACCESSORY_SLOTS, accessory_stats};
use crate::armor::{ArmorSlot, armor_stats, set_defense};
use crate::buffs::{BuffKind, Buffs};
use crate::collision::{CollisionKind, TileRegistry, collision_kind, rect_collision};
use crate::item::ItemStack;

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

/// Control bit for left movement in `PlayerSync.control`.
pub const CONTROL_LEFT: u8 = 1;
/// Control bit for right movement in `PlayerSync.control`.
pub const CONTROL_RIGHT: u8 = 2;
/// Control bit for the up direction in `PlayerSync.control`.
pub const CONTROL_UP: u8 = 4;
/// Control bit for down movement in `PlayerSync.control`.
pub const CONTROL_DOWN: u8 = 8;
/// Control bit for jumping in `PlayerSync.control`.
pub const CONTROL_JUMP: u8 = 16;

impl Input {
    /// Packs movement into the player-sync control bits.
    #[must_use]
    pub fn to_control_bits(self) -> u8 {
        let mut bits = 0;
        if self.left {
            bits |= CONTROL_LEFT;
        }
        if self.right {
            bits |= CONTROL_RIGHT;
        }
        if self.jump {
            bits |= CONTROL_UP | CONTROL_JUMP;
        }
        if self.down {
            bits |= CONTROL_DOWN;
        }
        bits
    }

    /// Unpacks movement from the player-sync control bits.
    #[must_use]
    pub fn from_control_bits(bits: u8) -> Self {
        Self {
            left: bits & CONTROL_LEFT != 0,
            right: bits & CONTROL_RIGHT != 0,
            jump: bits & (CONTROL_UP | CONTROL_JUMP) != 0,
            down: bits & CONTROL_DOWN != 0,
        }
    }
}

/// A player hitbox with velocity.
#[derive(Debug, Clone)]
pub struct Player {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    width: f32,
    height: f32,
    on_ground: bool,
    jump_latch: bool,
    life: i32,
    max_life: i32,
    invulnerability: f32,
    buffs: Buffs,
    armor: [Option<ItemStack>; 3],
    accessories: [Option<ItemStack>; ACCESSORY_SLOTS],
    defense: i32,
    accessory_speed: f32,
    accessory_regen: f32,
    regen_accumulator: f32,
    facing: f32,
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
            life: 100,
            max_life: 100,
            invulnerability: 0.0,
            buffs: Buffs::default(),
            armor: [None; 3],
            accessories: [None; ACCESSORY_SLOTS],
            defense: 0,
            accessory_speed: 0.0,
            accessory_regen: 0.0,
            regen_accumulator: 0.0,
            facing: 1.0,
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

    /// Facing: `1.0` right, `-1.0` left.
    #[must_use]
    pub fn facing(&self) -> f32 {
        self.facing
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

    /// Hitbox in world pixels.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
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

    /// Whether damage is currently ignored.
    #[must_use]
    pub fn is_invulnerable(&self) -> bool {
        self.invulnerability > 0.0
    }

    /// Active buffs.
    #[must_use]
    pub fn buffs(&self) -> &Buffs {
        &self.buffs
    }

    /// Mutable buffs (applied by the world and combat).
    pub fn buffs_mut(&mut self) -> &mut Buffs {
        &mut self.buffs
    }

    /// Whether the player may use items; the Cursed debuff disables it.
    #[must_use]
    pub fn can_use_items(&self) -> bool {
        !self.buffs.is_active(BuffKind::Cursed)
    }

    /// Applies authoritative health from the network.
    ///
    /// A positive `max_life` replaces the maximum; life is clamped to
    /// `0..=max_life`.
    pub fn sync_health(&mut self, life: i32, max_life: i32) {
        if max_life > 0 {
            self.max_life = max_life;
        }
        self.life = life.clamp(0, self.max_life);
    }

    /// Applies damage unless invulnerable. Returns whether it landed.
    ///
    /// Armor halves its defense value, and at least one point always gets
    /// through.
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if amount <= 0 || self.invulnerability > 0.0 {
            return false;
        }
        let reduced = (amount - self.effective_defense() / 2).max(1);
        self.life = (self.life - reduced).max(0);
        self.invulnerability = 0.5;
        true
    }

    /// Equipped armor by slot (`Head`, `Chest`, `Legs`).
    #[must_use]
    pub fn armor(&self) -> &[Option<ItemStack>; 3] {
        &self.armor
    }

    /// Defense after debuffs: Broken Armor halves the printed value.
    #[must_use]
    fn effective_defense(&self) -> i32 {
        if self.buffs.is_active(BuffKind::BrokenArmor) {
            self.defense / 2
        } else {
            self.defense
        }
    }

    /// Total defense from equipped armor.
    #[must_use]
    pub fn defense(&self) -> i32 {
        self.defense
    }

    /// Equips or clears one armor slot and returns the replaced piece.
    ///
    /// An item that does not fit the slot is ignored (nothing changes and
    /// `None` is returned).
    pub fn equip(&mut self, slot: ArmorSlot, item: Option<ItemStack>) -> Option<ItemStack> {
        if let Some(stack) = item
            && !armor_stats(stack.item).is_some_and(|stats| stats.slot == slot)
        {
            return None;
        }
        let previous = self.armor[slot.index()].take();
        self.armor[slot.index()] = item;
        self.recompute_equipment();
        previous
    }

    /// Equipped accessories.
    #[must_use]
    pub fn accessories(&self) -> &[Option<ItemStack>; ACCESSORY_SLOTS] {
        &self.accessories
    }

    /// Equips or clears one accessory slot and returns the replaced piece.
    ///
    /// An item without accessory stats is ignored.
    pub fn equip_accessory(&mut self, index: usize, item: Option<ItemStack>) -> Option<ItemStack> {
        if index >= ACCESSORY_SLOTS {
            return None;
        }
        if let Some(stack) = item
            && accessory_stats(stack.item).is_none()
        {
            return None;
        }
        let previous = self.accessories[index].take();
        self.accessories[index] = item;
        self.recompute_equipment();
        previous
    }

    /// Recomputes defense and accessory effects from the equipped items.
    fn recompute_equipment(&mut self) {
        let mut defense = set_defense(&self.armor);
        let mut speed = 0.0;
        let mut regen = 0.0;
        for stats in self
            .accessories
            .iter()
            .flatten()
            .filter_map(|stack| accessory_stats(stack.item))
        {
            defense += stats.defense;
            speed += stats.move_speed;
            regen += stats.regen_per_second;
        }
        self.defense = defense;
        self.accessory_speed = speed;
        self.accessory_regen = regen;
    }

    /// Whether the player has no life left.
    #[must_use]
    pub fn is_dead(&self) -> bool {
        self.life <= 0
    }

    /// Restores life, clamped to the maximum. Non-positive amounts do nothing.
    pub fn heal(&mut self, amount: i32) {
        if amount > 0 {
            self.life = (self.life + amount).min(self.max_life);
        }
    }

    /// Revives at `(x, y)` with full life and brief spawn immunity.
    pub fn respawn(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.vx = 0.0;
        self.vy = 0.0;
        self.on_ground = false;
        self.jump_latch = false;
        self.life = self.max_life;
        self.invulnerability = 1.0;
        self.buffs = Buffs::default();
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

    /// Moves the hitbox (used by respawn, teleport and tests).
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    /// Advances the player by `dt` seconds.
    pub fn update(&mut self, dt: f32, input: Input, world: &World, registry: &TileRegistry) {
        let dt = dt.clamp(0.0, 0.25);
        if dt == 0.0 {
            return;
        }
        // Petrified or frozen players cannot move or act, but still fall.
        let input =
            if self.buffs.is_active(BuffKind::Stoned) || self.buffs.is_active(BuffKind::Frozen) {
                Input::default()
            } else if self.buffs.is_active(BuffKind::Confused) {
                // Confused reverses the horizontal controls.
                Input {
                    left: input.right,
                    right: input.left,
                    ..input
                }
            } else {
                input
            };
        self.invulnerability = (self.invulnerability - dt).max(0.0);
        let mut life_change = self.buffs.tick(dt);
        // Bleeding disables natural regeneration.
        if life_change > 0 && self.buffs.is_active(BuffKind::Bleeding) {
            life_change = 0;
        }
        if life_change != 0 {
            self.life = (self.life + life_change).clamp(0, self.max_life);
        }
        if self.accessory_regen > 0.0
            && self.life > 0
            && self.life < self.max_life
            && !self.buffs.is_active(BuffKind::Bleeding)
        {
            self.regen_accumulator += self.accessory_regen * dt;
            while self.regen_accumulator >= 1.0 {
                self.regen_accumulator -= 1.0;
                self.heal(1);
            }
        }

        let direction = i8::from(input.right) - i8::from(input.left);
        if direction != 0 {
            self.facing = f32::from(direction);
            // The Slow and Chilled debuffs halve movement speed.
            let speed_scale = if self.buffs.is_active(BuffKind::Slow)
                || self.buffs.is_active(BuffKind::Chilled)
            {
                0.5
            } else {
                1.0
            };
            let target =
                f32::from(direction) * (MAX_MOVE_SPEED + self.accessory_speed) * speed_scale;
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
        let collision = rect_collision(self.x, self.y, self.width, self.height, world, registry);
        if collision.blocked() {
            self.x = old;
            if collision.slope && !collision.solid && self.try_step_up(dx, world, registry) {
                return;
            }
            self.vx = 0.0;
        }
    }

    /// Lifts the player just enough to walk onto a slope, never through a wall.
    fn try_step_up(&mut self, dx: f32, world: &World, registry: &TileRegistry) -> bool {
        let max_lift = TILE as usize;
        for lift in 1..=max_lift {
            let y = self.y - lift as f32;
            if !Self::collides_rect(self.x + dx, y, self.width, self.height, world, registry) {
                self.x += dx;
                self.y = y;
                return true;
            }
        }
        false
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
        rect_collision(x, y, width, height, world, registry).blocked()
    }
}

fn approach(current: f32, target: f32, delta: f32) -> f32 {
    if current < target {
        (current + delta).min(target)
    } else {
        (current - delta).max(target)
    }
}
