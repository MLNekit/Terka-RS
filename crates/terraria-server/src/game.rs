//! Server-owned world state and fixed-step simulation.

use std::collections::BTreeMap;

use terraria_core::Rect;
use terraria_entities::collision::TileRegistry;
use terraria_entities::drop::ItemDrop;
use terraria_entities::inventory::Inventory;
use terraria_entities::item::ItemRegistry;
use terraria_entities::npc::Npc;
use terraria_entities::player::{Input, Player};
use terraria_entities::projectile::Projectile;
use terraria_net::item_sync::ItemSync;
use terraria_net::npc_sync::NpcSync;
use terraria_world::world::World;

const INVENTORY_SLOTS: usize = 50;
const DEFAULT_DROP_LIFETIME: f32 = 300.0;
const SERVANT_INTERVAL: f32 = 3.0;
const MAX_NPCS: usize = 100;
/// Distance between worm segments in pixels.
const WORM_SPACING: f32 = 20.0;
/// Maximum body segments spawned with one worm.
const MAX_WORM_SEGMENTS: u16 = 10;

struct ServerPlayer {
    player: Player,
    inventory: Inventory,
    input: Input,
}

/// Server-owned hostile projectile from a boss attack.
#[derive(Debug, Clone, Copy)]
pub struct Hazard {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Horizontal velocity.
    pub vx: f32,
    /// Vertical velocity.
    pub vy: f32,
    /// Hitbox width.
    pub width: f32,
    /// Hitbox height.
    pub height: f32,
    /// Damage on contact.
    pub damage: i32,
    /// Remaining lifetime.
    pub life: f32,
}

impl Hazard {
    /// Hitbox.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }
}

/// Server-owned simulation state.
pub struct GameState {
    world: World,
    tile_registry: TileRegistry,
    players: BTreeMap<u8, ServerPlayer>,
    npcs: Vec<Npc>,
    projectiles: Vec<Projectile>,
    drops: Vec<ItemDrop>,
    hazards: Vec<Hazard>,
    item_registry: ItemRegistry,
    drop_lifetime: f32,
    next_drop_id: i16,
    servant_timer: f32,
    time: f32,
}

impl GameState {
    /// Creates an empty simulation over `world`.
    #[must_use]
    pub fn new(world: World, tile_registry: TileRegistry) -> Self {
        Self {
            world,
            tile_registry,
            players: BTreeMap::new(),
            npcs: Vec::new(),
            projectiles: Vec::new(),
            drops: Vec::new(),
            hazards: Vec::new(),
            item_registry: ItemRegistry::default(),
            drop_lifetime: DEFAULT_DROP_LIFETIME,
            next_drop_id: 1,
            servant_timer: SERVANT_INTERVAL,
            time: 0.0,
        }
    }

    /// World.
    #[must_use]
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Mutable world for authoritative edits.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Accumulated simulation time.
    #[must_use]
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Adds or replaces a player slot.
    pub fn add_player(&mut self, slot: u8, player: Player) -> Option<Player> {
        let inventory = Inventory::try_new(INVENTORY_SLOTS).ok()?;
        self.players
            .insert(
                slot,
                ServerPlayer {
                    player,
                    inventory,
                    input: Input::default(),
                },
            )
            .map(|old| old.player)
    }

    /// Removes a player slot.
    pub fn remove_player(&mut self, slot: u8) -> Option<Player> {
        self.players.remove(&slot).map(|entry| entry.player)
    }

    /// Player by slot.
    #[must_use]
    pub fn player(&self, slot: u8) -> Option<&Player> {
        self.players.get(&slot).map(|entry| &entry.player)
    }

    /// Mutable player by slot.
    pub fn player_mut(&mut self, slot: u8) -> Option<&mut Player> {
        self.players.get_mut(&slot).map(|entry| &mut entry.player)
    }

    /// Sets the input applied to a player slot on the next tick.
    pub fn set_player_input(&mut self, slot: u8, input: Input) {
        if let Some(entry) = self.players.get_mut(&slot) {
            entry.input = input;
        }
    }

    /// Player slots with their entities, ordered by slot.
    pub fn player_entries(&self) -> impl Iterator<Item = (u8, &Player)> {
        self.players
            .iter()
            .map(|(&slot, entry)| (slot, &entry.player))
    }

    /// Inventory by slot.
    #[must_use]
    pub fn inventory(&self, slot: u8) -> Option<&Inventory> {
        self.players.get(&slot).map(|entry| &entry.inventory)
    }

    /// Mutable inventory by slot.
    pub fn inventory_mut(&mut self, slot: u8) -> Option<&mut Inventory> {
        self.players
            .get_mut(&slot)
            .map(|entry| &mut entry.inventory)
    }

    /// Replaces the item registry used for pickups.
    pub fn set_item_registry(&mut self, registry: ItemRegistry) {
        self.item_registry = registry;
    }

    /// Sets how long newly spawned drops live, in seconds.
    pub fn set_drop_lifetime(&mut self, seconds: f32) {
        self.drop_lifetime = seconds.max(0.0);
    }

    /// Adds an item drop, assigning a network id when it has none.
    pub fn add_drop(&mut self, drop: ItemDrop) {
        let drop = if drop.net_id().is_some() {
            drop
        } else {
            let id = self.allocate_drop_id();
            drop.with_net_id(id)
        };
        self.drops.push(drop);
    }

    /// Removes the drop with `net_id`. Returns whether one was removed.
    pub fn remove_drop(&mut self, net_id: i16) -> bool {
        let before = self.drops.len();
        self.drops.retain(|drop| drop.net_id() != Some(net_id));
        self.drops.len() != before
    }

    fn allocate_drop_id(&mut self) -> i16 {
        let id = self.next_drop_id;
        self.next_drop_id = if id == i16::MAX { 1 } else { id + 1 };
        id
    }

    fn push_hazard(&mut self, x: f32, y: f32, vx: f32, vy: f32, damage: i32) {
        self.hazards.push(Hazard {
            x,
            y,
            vx,
            vy,
            width: 12.0,
            height: 12.0,
            damage,
            life: 4.0,
        });
    }

    /// Connected player count.
    #[must_use]
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Adds an NPC and returns its index.
    pub fn add_npc(&mut self, npc: Npc) -> usize {
        self.npcs.push(npc);
        self.npcs.len() - 1
    }

    /// Spawns an Eater of Worlds head with `segments` body segments.
    ///
    /// Returns the head's index in the NPC list.
    pub fn add_eater_of_worlds(&mut self, x: f32, y: f32, segments: usize) -> usize {
        let head = self.add_npc(Npc::eater_of_worlds(9, x, y));
        let segments = segments.min(usize::from(MAX_WORM_SEGMENTS));
        let mut offset = WORM_SPACING;
        for index in 0..segments {
            let id = 10 + u16::try_from(index).unwrap_or(0);
            self.add_npc(Npc::worm_segment(id, (x - offset).max(0.0), y));
            offset += WORM_SPACING;
        }
        head
    }

    /// NPCs.
    #[must_use]
    pub fn npcs(&self) -> &[Npc] {
        &self.npcs
    }

    /// Adds a projectile.
    pub fn add_projectile(&mut self, projectile: Projectile) {
        self.projectiles.push(projectile);
    }

    /// Projectiles.
    #[must_use]
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    /// Item drops.
    #[must_use]
    pub fn drops(&self) -> &[ItemDrop] {
        &self.drops
    }

    /// Hostile boss hazards.
    #[must_use]
    pub fn hazards(&self) -> &[Hazard] {
        &self.hazards
    }

    /// Keeps worm body segments spaced behind their head.
    ///
    /// Without an active head the whole body is killed, so a worm never
    /// outlives its head.
    fn update_worm_chains(&mut self) {
        let head = self
            .npcs
            .iter()
            .find(|npc| npc.id() == 9 && npc.active())
            .map(|npc| (npc.x(), npc.y()));
        let Some((mut previous_x, mut previous_y)) = head else {
            for npc in &mut self.npcs {
                if (10..10 + MAX_WORM_SEGMENTS).contains(&npc.id()) {
                    npc.take_damage(i32::MAX);
                }
            }
            return;
        };
        let mut order: Vec<usize> = (0..self.npcs.len())
            .filter(|&index| {
                (10..10 + MAX_WORM_SEGMENTS).contains(&self.npcs[index].id())
                    && self.npcs[index].active()
            })
            .collect();
        order.sort_by_key(|&index| self.npcs[index].id());
        for index in order {
            let (x, y) = (self.npcs[index].x(), self.npcs[index].y());
            let (mut dx, mut dy) = (x - previous_x, y - previous_y);
            let length = (dx * dx + dy * dy).sqrt();
            if length < 0.001 {
                dx = -1.0;
                dy = 0.0;
            } else {
                dx /= length;
                dy /= length;
            }
            let target_x = previous_x + dx * WORM_SPACING;
            let target_y = previous_y + dy * WORM_SPACING;
            self.npcs[index].set_position(target_x, target_y);
            previous_x = target_x;
            previous_y = target_y;
        }
    }

    /// Current `(slot, life, max_life)` for every player.
    #[must_use]
    pub fn player_health(&self) -> Vec<(u8, i32, i32)> {
        self.players
            .iter()
            .map(|(slot, entry)| (*slot, entry.player.life(), entry.player.max_life()))
            .collect()
    }

    /// Network snapshots of item drops, using each drop's stable id.
    #[must_use]
    pub fn item_snapshots(&self) -> Vec<ItemSync> {
        self.drops
            .iter()
            .filter_map(|drop| {
                let item = drop.item();
                Some(ItemSync {
                    item_id: drop.net_id()?,
                    x: drop.x(),
                    y: drop.y(),
                    vx: drop.vx(),
                    vy: drop.vy(),
                    stack: item.stack as i16,
                    prefix: 0,
                    no_delay: 0,
                    net_id: item.item as i16,
                })
            })
            .collect()
    }

    /// Advances all server-owned entities by `dt` seconds.
    // One ordered simulation step; splitting it would hide update ordering.
    #[allow(clippy::too_many_lines)]
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.25);
        if dt == 0.0 {
            return;
        }
        self.time += dt;
        for player in self.players.values_mut() {
            player
                .player
                .update(dt, player.input, &self.world, &self.tile_registry);
        }
        let targets: Vec<(f32, f32)> = self
            .players
            .values()
            .map(|entry| entry.player.center())
            .collect();

        for npc in &mut self.npcs {
            let target = nearest(npc, &targets);
            npc.update_toward(dt, &self.world, &self.tile_registry, target);
            for player in self.players.values_mut() {
                npc.damage_player(&mut player.player);
            }
        }
        self.update_worm_chains();
        let boss = self
            .npcs
            .iter()
            .find(|npc| npc.boss_phase() == Some(2))
            .map(|npc| (npc.id(), npc.x(), npc.y()));
        if let Some((id, x, y)) = boss {
            self.servant_timer -= dt;
            if self.servant_timer <= 0.0 {
                let servant = match id {
                    4 => Some(Npc::demon_eye(3, x, y)),
                    5 => Some(Npc::slime(2, x, y)),
                    6 => Some(Npc::cave_bat(7, x, y)),
                    _ => None,
                };
                if let Some(servant) = servant
                    && self.npcs.len() < MAX_NPCS
                {
                    self.npcs.push(servant);
                }
                if !targets.is_empty() {
                    match id {
                        4 => {
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.25f32, 0.0, 0.25] {
                                    let angle = base + spread;
                                    self.push_hazard(
                                        x,
                                        y,
                                        angle.cos() * 240.0,
                                        angle.sin() * 240.0,
                                        15,
                                    );
                                }
                            }
                        }
                        5 => {
                            for index in 0..8u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 8.0;
                                self.push_hazard(
                                    x,
                                    y,
                                    angle.cos() * 180.0,
                                    angle.sin() * 180.0,
                                    12,
                                );
                            }
                        }
                        6 => {
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.4f32, -0.2, 0.0, 0.2, 0.4] {
                                    let angle = base + spread;
                                    self.push_hazard(
                                        x,
                                        y,
                                        angle.cos() * 260.0,
                                        angle.sin() * 260.0,
                                        11,
                                    );
                                }
                            }
                        }
                        8 => {
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.3f32, 0.0, 0.3] {
                                    let angle = base + spread;
                                    self.push_hazard(
                                        x,
                                        y,
                                        angle.cos() * 200.0,
                                        angle.sin() * 200.0,
                                        18,
                                    );
                                }
                            }
                        }
                        9 => {
                            for index in 0..6u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 6.0;
                                self.push_hazard(
                                    x,
                                    y,
                                    angle.cos() * 160.0,
                                    angle.sin() * 160.0,
                                    10,
                                );
                            }
                        }
                        _ => {
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let dx = target_x - x;
                                let dy = target_y - y;
                                let length = (dx * dx + dy * dy).sqrt().max(1.0);
                                self.push_hazard(
                                    x,
                                    y,
                                    dx / length * 240.0,
                                    dy / length * 240.0,
                                    15,
                                );
                            }
                        }
                    }
                }
                self.servant_timer = SERVANT_INTERVAL;
            }
        } else {
            self.servant_timer = SERVANT_INTERVAL;
        }

        for projectile in &mut self.projectiles {
            projectile.update(dt, &self.world, &self.tile_registry);
            for npc in &mut self.npcs {
                projectile.hit_npc(npc);
            }
        }
        for hazard in &mut self.hazards {
            hazard.x += hazard.vx * dt;
            hazard.y += hazard.vy * dt;
            hazard.life -= dt;
            if hazard.life <= 0.0 {
                continue;
            }
            for player in self.players.values_mut() {
                if hazard.bounds().intersects(&player.player.bounds())
                    && player.player.take_damage(hazard.damage)
                {
                    hazard.life = 0.0;
                    break;
                }
            }
        }
        self.hazards.retain(|hazard| hazard.life > 0.0);

        let loot: Vec<_> = self
            .npcs
            .iter()
            .filter(|npc| !npc.active())
            .flat_map(|npc| {
                let (x, y) = (npc.x(), npc.y());
                npc.loot().iter().map(move |item| (*item, x, y))
            })
            .collect();
        for (item, x, y) in loot {
            let id = self.allocate_drop_id();
            self.drops.push(
                ItemDrop::new(item, x, y)
                    .with_lifetime(self.drop_lifetime)
                    .with_net_id(id),
            );
        }
        self.npcs.retain(Npc::active);
        self.projectiles.retain(Projectile::active);
        for drop in &mut self.drops {
            drop.update(dt, &self.world, &self.tile_registry);
            if !drop.active() {
                continue;
            }
            for player in self.players.values_mut() {
                drop.try_pickup(
                    player.player.bounds(),
                    &mut player.inventory,
                    &self.item_registry,
                );
                if !drop.active() {
                    break;
                }
            }
        }
        self.drops.retain(ItemDrop::active);
    }

    /// Network snapshots of all active NPCs.
    #[must_use]
    pub fn npc_snapshots(&self) -> Vec<NpcSync> {
        self.npcs
            .iter()
            .map(|npc| {
                let mut sync = NpcSync::new(npc.id() as i16, npc.id() as i16, npc.x(), npc.y())
                    .with_life(npc.life());
                sync.vx = npc.vx();
                sync.vy = npc.vy();
                if let Some(phase) = npc.boss_phase() {
                    sync.ai = vec![f32::from(phase)];
                }
                sync
            })
            .collect()
    }
}

fn nearest(npc: &Npc, targets: &[(f32, f32)]) -> Option<(f32, f32)> {
    nearest_target(
        npc.x() + npc.width() / 2.0,
        npc.y() + npc.height() / 2.0,
        targets,
    )
}

fn nearest_target(x: f32, y: f32, targets: &[(f32, f32)]) -> Option<(f32, f32)> {
    targets.iter().copied().min_by(|a, b| {
        let da = (a.0 - x).powi(2) + (a.1 - y).powi(2);
        let db = (b.0 - x).powi(2) + (b.1 - y).powi(2);
        da.total_cmp(&db)
    })
}
