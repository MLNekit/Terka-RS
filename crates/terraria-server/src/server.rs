//! Networked server loop that owns a [`GameState`].

use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use terraria_core::{SplitMix64, Tile};
use terraria_entities::drop::ItemDrop;
use terraria_entities::fishing::{
    Bobber, BobberEvent, BobberState, FishingContext, FishingGear, MoonPhase, bait_loss_chance,
    bait_power, catch_item, catch_kind, fishing_power, pole_power, water_body_tiles,
};
use terraria_entities::inventory::Inventory;
use terraria_entities::item::{Consumable, ItemRegistry, ItemStack, consumable_effect};
use terraria_entities::npc::town::{self, ShopProgress};
use terraria_entities::npc::{Npc, NpcType};
use terraria_entities::player::{Input, Player};
use terraria_entities::projectile::{Projectile, ProjectileType};
use terraria_net::buff_sync::{BuffEntry, BuffSync};
use terraria_net::chest_sync::{CHEST_CONTENTS, CHEST_REMOVE, CHEST_REQUEST, ChestSlot, ChestSync};
use terraria_net::event_status::EventStatus;
use terraria_net::fishing_sync::{
    FISHING_BITE, FISHING_CAST, FISHING_CAUGHT, FISHING_LOST, FISHING_REEL, FishingSync,
};
use terraria_net::inventory_sync::{InventoryItem, InventorySync};
use terraria_net::item_sync::ItemSync;
use terraria_net::npc_sync::NpcSync;
use terraria_net::player_hp::PlayerHp;
use terraria_net::player_sync::{PlayerSync, with_sequence};
use terraria_net::projectile_sync::{ProjectileRemove, ProjectileSpawn};
use terraria_net::remote_equip::RemoteEquip;
use terraria_net::server::{ServerConfig, ServerError, SessionServer};
use terraria_net::session::{SessionRegistry, SessionResponse};
use terraria_net::shop_sync::{SHOP_BUY, SHOP_CONTENTS, SHOP_OPEN, ShopRow, ShopSync};
use terraria_net::tile_edit::TileEdit;
use terraria_net::time_sync::TimeSync;
use terraria_net::world_info::WorldInfo;
use terraria_world::chest::{Chest, ChestItem};
use terraria_world::world::World;

use crate::game::{GameState, InvasionKind};
use crate::world_sync::{self, WorldSyncError};

/// Seconds between projectile snapshots.
const PROJECTILE_SNAPSHOT_INTERVAL: f32 = 0.1;
/// Tile size in world pixels.
const TILE: f32 = 16.0;
/// Owner slot used for server-owned hazards.
const SERVER_OWNER: u8 = 255;

/// Authoritative game plus its network session loop.
pub struct GameServer {
    net: SessionServer,
    game: GameState,
    last_health: BTreeMap<u8, (i32, i32)>,
    last_buffs: BTreeMap<u8, Vec<(u8, u8)>>,
    last_event: Option<EventStatus>,
    last_sequence: BTreeMap<u8, u32>,
    synced_inventory: BTreeSet<u8>,
    inventory_known: BTreeSet<u8>,
    inventory_sequence: BTreeMap<u8, u32>,
    next_projectile_id: i16,
    projectile_snapshot_timer: f32,
    published_npcs: BTreeSet<i16>,
    published_projectiles: BTreeSet<i16>,
    published_hazards: BTreeSet<i16>,
    last_published_time: f32,
    /// Server-owned fishing sessions by player slot.
    fishing: BTreeMap<u8, ServerFishing>,
    /// Random source for server catches.
    fishing_rng: SplitMix64,
}

/// One server-owned bobber.
struct ServerFishing {
    bobber: Bobber,
    position: (f32, f32),
    power: u32,
    bait: Option<u16>,
}

impl GameServer {
    /// Binds a listening socket around `game`.
    pub fn bind(
        address: &str,
        config: ServerConfig,
        sessions: SessionRegistry,
        release: i32,
        game: GameState,
    ) -> Result<Self, ServerError> {
        Ok(Self {
            net: SessionServer::bind(address, config, sessions, release)?,
            game,
            last_health: BTreeMap::new(),
            last_buffs: BTreeMap::new(),
            last_event: None,
            last_sequence: BTreeMap::new(),
            synced_inventory: BTreeSet::new(),
            inventory_known: BTreeSet::new(),
            inventory_sequence: BTreeMap::new(),
            next_projectile_id: 1,
            projectile_snapshot_timer: 0.0,
            published_npcs: BTreeSet::new(),
            published_projectiles: BTreeSet::new(),
            published_hazards: BTreeSet::new(),
            last_published_time: 0.0,
            fishing: BTreeMap::new(),
            fishing_rng: SplitMix64::new(0x5EED_F15A_5EED),
        })
    }

    /// Listening address.
    pub fn local_addr(&self) -> std::io::Result<SocketAddr> {
        self.net.local_addr()
    }

    /// Encodes the current world and sends it to clients that connect later.
    ///
    /// When the simulation knows the frame-important bitset it is sent first,
    /// so block frames survive the Tile Section transfer.
    ///
    /// Returns the number of frames (bitset, World Info and Tile Sections).
    pub fn publish_world(&mut self, info: &WorldInfo) -> Result<usize, WorldSyncError> {
        let frame_important = self.game.frame_important().to_vec();
        let mut frames = Vec::new();
        if let Some(frame) = world_sync::frames_message(&frame_important)? {
            frames.push(frame);
        }
        frames.extend(world_sync::world_frames(
            self.game.world(),
            info,
            &frame_important,
        )?);
        let count = frames.len();
        self.net.set_initial_frames(frames);
        Ok(count)
    }

    /// Shared session registry.
    #[must_use]
    pub fn sessions(&self) -> &Arc<Mutex<SessionRegistry>> {
        self.net.sessions()
    }

    /// Simulation state.
    #[must_use]
    pub fn game(&self) -> &GameState {
        &self.game
    }

    /// Mutable simulation state.
    pub fn game_mut(&mut self) -> &mut GameState {
        &mut self.game
    }

    /// Accepts one client and starts its handler.
    pub fn spawn_one(
        &mut self,
        now: f64,
    ) -> Result<Option<JoinHandle<Result<SessionResponse, ServerError>>>, ServerError> {
        self.net.spawn_one(now)
    }

    /// Adds a server-owned NPC and publishes it immediately.
    ///
    /// Returns the NPC's index in the simulation.
    pub fn spawn_npc(&mut self, npc: Npc) -> Result<usize, ServerError> {
        let index = self.game.add_npc(npc);
        self.publish_entities()?;
        Ok(index)
    }

    /// Advances the game and broadcasts NPC and player snapshots.
    ///
    /// Connected session inputs are applied to the simulation first, so the
    /// published player state is authoritative.
    ///
    /// Returns the number of NPC/item frames published.
    pub fn tick(&mut self, dt: f32) -> Result<usize, ServerError> {
        self.apply_sessions()?;
        for (slot, mut spawn) in self.net.take_pending_projectiles() {
            spawn.owner = slot;
            spawn.id = self.allocate_projectile_id();
            self.game.add_projectile(
                Projectile::new(spawn.x, spawn.y, spawn.vx, spawn.vy, spawn.damage)
                    .with_kind(ProjectileType::from_id(spawn.kind).unwrap_or_default())
                    .with_net_id(spawn.id)
                    .with_owner(slot),
            );
            self.net.broadcast_frame_except(slot, &spawn.to_frame())?;
        }
        for net_id in self.net.take_pending_pickups() {
            if self.game.remove_drop(net_id) {
                self.net.broadcast_item(&ItemSync {
                    item_id: net_id,
                    x: 0.0,
                    y: 0.0,
                    vx: 0.0,
                    vy: 0.0,
                    stack: 0,
                    prefix: 0,
                    no_delay: 0,
                    net_id: 0,
                })?;
            }
        }
        for (slot, sync) in self.net.take_pending_chests() {
            self.apply_chest_sync(slot, &sync)?;
        }
        for (slot, sync) in self.net.take_pending_shops() {
            self.apply_shop_sync(slot, &sync)?;
        }
        self.apply_fishing(dt)?;
        for (slot, edit) in self.net.take_pending_tile_edits() {
            self.apply_tile_edit(slot, edit)?;
        }
        self.apply_consumables();
        self.apply_equips()?;
        for (_slot, toggle) in self.net.take_pending_wire_toggles() {
            self.game
                .toggle_wire(usize::from(toggle.x), usize::from(toggle.y));
        }
        for (slot, sync) in self.net.take_pending_inventories() {
            let Some(inventory) = self.game.inventory_mut(slot) else {
                continue;
            };
            let slots = sync
                .items
                .iter()
                .map(|item| {
                    (!item.is_empty()).then_some(ItemStack {
                        item: item.item,
                        stack: item.stack,
                    })
                })
                .collect();
            if inventory.replace(slots, usize::from(sync.selected)) {
                self.inventory_known.insert(slot);
                self.inventory_sequence.insert(slot, sync.sequence);
            }
        }
        self.apply_summons();
        self.game.tick(dt);
        for (x, y) in self.game.take_tile_edits() {
            if let Some(edit) = tile_edit_at(self.game.world(), x, y) {
                self.net.broadcast_frame(&edit.to_frame())?;
            }
        }
        self.publish_time()?;
        self.projectile_snapshot_timer -= dt;
        if self.projectile_snapshot_timer <= 0.0 {
            self.projectile_snapshot_timer = PROJECTILE_SNAPSHOT_INTERVAL;
            self.publish_projectiles()?;
        }
        let count = self.publish_entities()?;
        self.publish_players()?;
        self.publish_inventories()?;
        self.publish_health()?;
        self.publish_buffs()?;
        self.publish_event()?;
        Ok(count)
    }

    /// Applies one client tile edit, forwards it, and handles a removed chest.
    fn apply_tile_edit(&mut self, slot: u8, edit: TileEdit) -> Result<(), ServerError> {
        let (Ok(x), Ok(y)) = (usize::try_from(edit.x), usize::try_from(edit.y)) else {
            return Ok(());
        };
        if !self.game.world_mut().set_tile(x, y, tile_from(edit)) {
            return Ok(());
        }
        self.game.on_tile_edited(x, y);
        self.net.broadcast_frame_except(slot, &edit.to_frame())?;
        if edit.active {
            return Ok(());
        }
        let Some(chest) = self.game.world_mut().remove_chest(x, y) else {
            return Ok(());
        };
        let removal = ChestSync {
            x: edit.x,
            y: edit.y,
            kind: CHEST_REMOVE,
            slots: Vec::new(),
        };
        if let Ok(frame) = removal.to_frame() {
            self.net.broadcast_frame_except(slot, &frame)?;
        }
        // Spill the contents as networked drops so every client can pick them up.
        let drop_x = u16::try_from(x).map_or(0.0, f32::from) * TILE + TILE / 2.0;
        let drop_y = u16::try_from(y).map_or(0.0, f32::from) * TILE + TILE / 2.0;
        let mut offset = 0.0;
        for item in chest.items().iter().flatten() {
            self.game.add_drop(ItemDrop::new(
                ItemStack {
                    item: item.item,
                    stack: item.stack,
                },
                drop_x + offset,
                drop_y,
            ));
            offset += 2.0;
        }
        Ok(())
    }

    /// Copies connected session input into the simulation.
    ///
    /// A slot without a simulated player is created at the last position the
    /// client reported.
    fn apply_sessions(&mut self) -> Result<(), ServerError> {
        let players = {
            let sessions = self
                .net
                .sessions()
                .lock()
                .map_err(|_| ServerError::SessionLock)?;
            sessions.players()
        };
        for (slot, state) in players {
            if self.game.player(slot).is_none() {
                self.game.add_player(slot, Player::new(state.x, state.y));
            }
            self.game
                .set_player_input(slot, Input::from_control_bits(state.control));
            self.last_sequence.insert(slot, state.sequence);
        }
        Ok(())
    }

    /// Publishes one authoritative snapshot per networked player slot.
    fn publish_players(&mut self) -> Result<(), ServerError> {
        let slots: Vec<u8> = self.last_sequence.keys().copied().collect();
        let mut snapshots = Vec::with_capacity(slots.len());
        for slot in slots {
            let sequence = self.last_sequence[&slot];
            let Some(player) = self.game.player(slot) else {
                continue;
            };
            let sync = PlayerSync::new(slot, player.x(), player.y())
                .with_direction(player.facing())
                .with_velocity(player.vx(), player.vy());
            snapshots.push(with_sequence(sync, sequence));
        }
        for sync in snapshots {
            self.net.broadcast_player(&sync)?;
        }
        Ok(())
    }

    /// Serves chest requests and applies client chest updates.
    fn apply_chest_sync(&mut self, slot: u8, sync: &ChestSync) -> Result<(), ServerError> {
        let (Ok(x), Ok(y)) = (usize::try_from(sync.x), usize::try_from(sync.y)) else {
            return Ok(());
        };
        match sync.kind {
            CHEST_REQUEST => {
                let Some(chest) = self.game.world().chest(x, y) else {
                    return Ok(());
                };
                let reply = ChestSync {
                    x: sync.x,
                    y: sync.y,
                    kind: CHEST_CONTENTS,
                    slots: chest_slots(chest),
                };
                if let Ok(frame) = reply.to_frame() {
                    let _ = self.net.send_to(slot, frame)?;
                }
            }
            CHEST_CONTENTS => {
                self.game
                    .world_mut()
                    .set_chest(x, y, chest_from_slots(&sync.slots));
                if let Ok(frame) = sync.to_frame() {
                    self.net.broadcast_frame(&frame)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Serves shop requests and applies purchases.
    ///
    /// The NPC must still exist and sell something; the price comes from the
    /// server's own shop table, never from the client. A nearby-range check is
    /// not done (the chest path has none either).
    fn apply_shop_sync(&mut self, slot: u8, sync: &ShopSync) -> Result<(), ServerError> {
        let net_id = u16::try_from(sync.npc_id).unwrap_or(0);
        let Some(kind) = self
            .game
            .npcs()
            .iter()
            .find(|npc| npc.net_id() == net_id)
            .and_then(|npc| NpcType::from_id(npc.id()))
        else {
            return Ok(());
        };
        if town::shop_entries(kind).is_empty() {
            return Ok(());
        }
        let offers = town::resolve_shop(kind, ShopProgress::default());
        match sync.kind {
            SHOP_OPEN => {
                let reply = ShopSync {
                    npc_id: sync.npc_id,
                    kind: SHOP_CONTENTS,
                    row: 0,
                    rows: offers
                        .iter()
                        .map(|offer| ShopRow {
                            item: offer.item,
                            price: offer.price,
                        })
                        .collect(),
                };
                if let Ok(frame) = reply.to_frame() {
                    let _ = self.net.send_to(slot, frame)?;
                }
            }
            SHOP_BUY => {
                let Some(offer) = offers.get(usize::from(sync.row)).copied() else {
                    return Ok(());
                };
                let registry = ItemRegistry::prototype();
                let bought = self
                    .game
                    .inventory_mut(slot)
                    .is_some_and(|inventory| town::buy(inventory, &registry, offer));
                if !bought {
                    return Ok(());
                }
                let sequence = self
                    .inventory_sequence
                    .get(&slot)
                    .copied()
                    .unwrap_or(0)
                    .wrapping_add(1);
                self.inventory_sequence.insert(slot, sequence);
                if let Some(inventory) = self.game.inventory(slot) {
                    let message = inventory_message(slot, sequence, inventory);
                    if let Ok(frame) = message.to_frame() {
                        let _ = self.net.send_to(slot, frame)?;
                        self.synced_inventory.insert(slot);
                    }
                }
            }
            // SHOP_CLOSE needs no server state.
            _ => {}
        }
        Ok(())
    }

    /// Serves fishing casts, reels and bobber events.
    fn apply_fishing(&mut self, dt: f32) -> Result<(), ServerError> {
        for (slot, sync) in self.net.take_pending_fishing() {
            match sync.kind {
                FISHING_CAST => self.cast_fishing(slot, &sync),
                FISHING_REEL => self.reel_fishing(slot)?,
                _ => {}
            }
        }
        self.tick_fishing(dt)
    }

    /// Starts a server-owned bobber after checking the inventory and water.
    fn cast_fishing(&mut self, slot: u8, sync: &FishingSync) {
        let Some(rod_power) = pole_power(sync.item) else {
            return;
        };
        let bait = (sync.bait != 0 && bait_power(sync.bait).is_some()).then_some(sync.bait);
        let Some(inventory) = self.game.inventory(slot) else {
            return;
        };
        if inventory.count(sync.item) == 0 {
            return;
        }
        if let Some(bait) = bait
            && inventory.count(bait) == 0
        {
            return;
        }
        if sync.x < 0.0 || sync.y < 0.0 {
            return;
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let (tx, ty) = ((sync.x / TILE) as usize, (sync.y / TILE) as usize);
        let Some(tile) = self.game.world().tile(tx, ty) else {
            return;
        };
        let liquid = tile.liquid_kind;
        let context = FishingContext {
            time: self.game.time(),
            raining: self.game.weather().is_raining(),
            cloudy: false,
            moon: MoonPhase::Full,
            blood_moon: false,
            water_tiles: water_body_tiles(self.game.world(), tx, ty),
            liquid,
        };
        let gear = FishingGear {
            rod: rod_power,
            bait: bait.and_then(bait_power).unwrap_or(0),
            ..FishingGear::default()
        };
        let power = fishing_power(gear, context);
        if power == 0 {
            return;
        }
        let high_test_line =
            inventory.count(terraria_entities::fishing::items::HIGH_TEST_FISHING_LINE) > 0;
        let mut bobber = Bobber::new(power, high_test_line, self.fishing_rng.next_u64());
        bobber.cast();
        self.fishing.insert(
            slot,
            ServerFishing {
                bobber,
                position: (sync.x, sync.y),
                power,
                bait,
            },
        );
    }

    /// Pulls in a biting fish and grants it, or reports a lost bite.
    fn reel_fishing(&mut self, slot: u8) -> Result<(), ServerError> {
        let Some(mut session) = self.fishing.remove(&slot) else {
            return Ok(());
        };
        if session.bobber.state() != BobberState::Biting
            || session.bobber.reel() != BobberEvent::Caught
        {
            return self.send_fishing_event(slot, FISHING_LOST, 0, session.position);
        }
        let kind = catch_kind(&mut self.fishing_rng, session.power, false, false);
        let item = catch_item(kind);
        if let Some(inventory) = self.game.inventory_mut(slot) {
            let registry = ItemRegistry::prototype();
            let _ = inventory.add(item, 1, &registry);
            if let Some(bait) = session.bait {
                let chance = bait_loss_chance(bait_power(bait).unwrap_or(0), false);
                let roll = u16::try_from(self.fishing_rng.next_u64() % 1000).unwrap_or(0);
                if f32::from(roll) / 1000.0 < chance {
                    let _ = inventory.remove(bait, 1);
                }
            }
        }
        self.send_fishing_event(slot, FISHING_CAUGHT, item, session.position)?;
        // Publish the changed inventory.
        let sequence = self
            .inventory_sequence
            .get(&slot)
            .copied()
            .unwrap_or(0)
            .wrapping_add(1);
        self.inventory_sequence.insert(slot, sequence);
        if let Some(inventory) = self.game.inventory(slot) {
            let message = inventory_message(slot, sequence, inventory);
            if let Ok(frame) = message.to_frame() {
                let _ = self.net.send_to(slot, frame)?;
                self.synced_inventory.insert(slot);
            }
        }
        Ok(())
    }

    /// Advances server bobbers and reports bites and losses.
    fn tick_fishing(&mut self, _dt: f32) -> Result<(), ServerError> {
        let mut events = Vec::new();
        let mut done = Vec::new();
        for (slot, session) in &mut self.fishing {
            match session.bobber.update() {
                BobberEvent::Bite => events.push((*slot, FISHING_BITE, session.position)),
                BobberEvent::Lost => {
                    events.push((*slot, FISHING_LOST, session.position));
                    done.push(*slot);
                }
                _ => {}
            }
        }
        for slot in done {
            self.fishing.remove(&slot);
        }
        for (slot, kind, position) in events {
            self.send_fishing_event(slot, kind, 0, position)?;
        }
        Ok(())
    }

    /// Sends a fishing event to one client.
    fn send_fishing_event(
        &mut self,
        slot: u8,
        kind: u8,
        item: u16,
        position: (f32, f32),
    ) -> Result<(), ServerError> {
        let mut event = FishingSync::event(kind, item);
        event.x = position.0;
        event.y = position.1;
        if let Ok(frame) = event.to_frame() {
            let _ = self.net.send_to(slot, frame)?;
        }
        Ok(())
    }

    /// Sends the stored inventory once per connected session.
    ///
    /// A reconnecting client gets the copy kept from its earlier session so it
    /// can reconcile before sending new changes.
    fn publish_inventories(&mut self) -> Result<(), ServerError> {
        let slots: Vec<u8> = {
            let sessions = self
                .net
                .sessions()
                .lock()
                .map_err(|_| ServerError::SessionLock)?;
            sessions
                .players()
                .into_iter()
                .map(|(slot, _)| slot)
                .collect()
        };
        self.synced_inventory.retain(|slot| slots.contains(slot));
        for slot in slots {
            if !self.inventory_known.contains(&slot) || self.synced_inventory.contains(&slot) {
                continue;
            }
            let Some(inventory) = self.game.inventory(slot) else {
                continue;
            };
            let sequence = self.inventory_sequence.get(&slot).copied().unwrap_or(0);
            let sync = inventory_message(slot, sequence, inventory);
            if let Ok(frame) = sync.to_frame()
                && self.net.send_to(slot, frame)?
            {
                self.synced_inventory.insert(slot);
            }
        }
        Ok(())
    }

    /// Spawns bosses requested by clients, clamped to the world.
    /// Applies consumable uses to the authoritative players.
    ///
    /// The item must be in the slot's authoritative inventory; the effect
    /// comes from the shared table, so a client cannot choose it.
    fn apply_consumables(&mut self) {
        for (slot, request) in self.net.take_pending_consumables() {
            let Some(effect) = consumable_effect(request.item) else {
                continue;
            };
            let Some(inventory) = self.game.inventory_mut(slot) else {
                continue;
            };
            let Some(index) = inventory.slots().iter().position(|entry| {
                matches!(entry, Some(stack) if stack.item == request.item && stack.stack > 0)
            }) else {
                continue;
            };
            if inventory.take_one(index).is_none() {
                continue;
            }
            match effect {
                Consumable::Potion { .. } => {
                    if let Some(player) = self.game.player_mut(slot) {
                        effect.apply(player);
                    }
                }
                Consumable::GoblinBattleStandard => self.game.start_invasion(),
                Consumable::PumpkinMoonMedallion => self.game.start_pumpkin_moon(),
                Consumable::NaughtyPresent => self.game.start_frost_moon(),
                Consumable::PirateMap => self.game.start_pirate_invasion(),
                Consumable::MartianBeacon => self.game.start_martian_madness(),
            }
        }
    }

    /// Applies equipped armor reported by clients to the authoritative players.
    ///
    /// Item ids are validated against the shared armor table; a piece that
    /// does not fit its slot is ignored.
    fn apply_equips(&mut self) -> Result<(), ServerError> {
        for (slot, sync) in self.net.take_pending_equips() {
            let Some(player) = self.game.player_mut(slot) else {
                continue;
            };
            for armor_slot in [
                terraria_entities::armor::ArmorSlot::Head,
                terraria_entities::armor::ArmorSlot::Chest,
                terraria_entities::armor::ArmorSlot::Legs,
            ] {
                let item = sync.item(armor_slot.index());
                if item == 0 {
                    player.equip(armor_slot, None);
                } else if terraria_entities::armor::armor_stats(item)
                    .is_some_and(|stats| stats.slot == armor_slot)
                {
                    player.equip(armor_slot, Some(ItemStack { item, stack: 1 }));
                }
            }
            for index in 0..terraria_entities::accessory::ACCESSORY_SLOTS {
                let item = sync.item(3 + index);
                if item == 0 {
                    player.equip_accessory(index, None);
                } else if terraria_entities::accessory::accessory_stats(item).is_some() {
                    player.equip_accessory(index, Some(ItemStack { item, stack: 1 }));
                }
            }
            // Relay the equipment to the other clients.
            self.net.broadcast_remote_equip(&RemoteEquip {
                slot,
                head: sync.head,
                chest: sync.chest,
                legs: sync.legs,
                accessory1: sync.accessory1,
                accessory2: sync.accessory2,
            })?;
        }
        Ok(())
    }

    fn apply_summons(&mut self) {
        for (_slot, summon) in self.net.take_pending_summons() {
            let Some(kind) = NpcType::from_summon_item(summon.item) else {
                continue;
            };
            let world_width =
                u16::try_from(self.game.world().width()).map_or(0.0, f32::from) * TILE;
            let world_height =
                u16::try_from(self.game.world().height()).map_or(0.0, f32::from) * TILE;
            let x = summon.x.clamp(0.0, (world_width - 64.0).max(0.0));
            let y = summon.y.clamp(0.0, (world_height - 64.0).max(0.0));
            self.game.try_add_npc(kind.spawn(x, y));
        }
    }

    fn allocate_projectile_id(&mut self) -> i16 {
        let id = self.next_projectile_id;
        self.next_projectile_id = if id == i16::MAX { 1 } else { id + 1 };
        id
    }

    /// Sends periodic projectile snapshots to every client except the owner.
    ///
    /// Projectiles that left the simulation since the last pass are removed
    /// on clients first.
    fn publish_projectiles(&mut self) -> Result<(), ServerError> {
        let snapshots: Vec<ProjectileSpawn> = self
            .game
            .projectiles()
            .iter()
            .filter(|projectile| projectile.active())
            .filter_map(|projectile| {
                Some(ProjectileSpawn {
                    id: projectile.net_id()?,
                    owner: projectile.owner().unwrap_or(0),
                    x: projectile.x(),
                    y: projectile.y(),
                    vx: projectile.vx(),
                    vy: projectile.vy(),
                    damage: projectile.damage(),
                    kind: projectile.kind().id(),
                })
            })
            .collect();
        let current: BTreeSet<i16> = snapshots.iter().map(|spawn| spawn.id).collect();
        let removed: Vec<i16> = self
            .published_projectiles
            .difference(&current)
            .copied()
            .collect();
        for id in removed {
            self.net
                .broadcast_frame(&ProjectileRemove { id }.to_frame())?;
            self.published_projectiles.remove(&id);
        }
        for spawn in snapshots {
            self.published_projectiles.insert(spawn.id);
            self.net
                .broadcast_frame_except(spawn.owner, &spawn.to_frame())?;
        }

        // Boss hazards are server-owned projectiles, negative ids and owner 255.
        let hazards: Vec<ProjectileSpawn> = self
            .game
            .hazards()
            .iter()
            .map(|hazard| ProjectileSpawn {
                id: hazard.net_id,
                owner: SERVER_OWNER,
                x: hazard.x,
                y: hazard.y,
                vx: hazard.vx,
                vy: hazard.vy,
                damage: hazard.damage,
                kind: hazard.kind.id(),
            })
            .collect();
        let current: BTreeSet<i16> = hazards.iter().map(|hazard| hazard.id).collect();
        let removed: Vec<i16> = self
            .published_hazards
            .difference(&current)
            .copied()
            .collect();
        for id in removed {
            self.net
                .broadcast_frame(&ProjectileRemove { id }.to_frame())?;
            self.published_hazards.remove(&id);
        }
        for hazard in hazards {
            self.published_hazards.insert(hazard.id);
            self.net.broadcast_frame(&hazard.to_frame())?;
        }
        Ok(())
    }

    /// Sends the world time once per simulated second.
    fn publish_time(&mut self) -> Result<(), ServerError> {
        let time = self.game.time();
        if (time - self.last_published_time).abs() < 1.0 {
            return Ok(());
        }
        self.last_published_time = time;
        let rain = self.game.weather().intensity();
        let wind = self.game.weather().wind();
        self.net
            .broadcast_frame(&TimeSync { time, rain, wind }.to_frame())
    }

    fn publish_health(&mut self) -> Result<(), ServerError> {
        for (slot, life, max_life) in self.game.player_health() {
            let current = (life, max_life);
            match self.last_health.get(&slot) {
                None => {
                    self.last_health.insert(slot, current);
                }
                Some(previous) if *previous != current => {
                    self.last_health.insert(slot, current);
                    self.net.broadcast_player_hp(&PlayerHp {
                        slot,
                        hp: life as i16,
                        max_hp: max_life as i16,
                    })?;
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    /// Sends a player's full buff list whenever it changes by a whole second.
    ///
    /// Quantizing the remaining time keeps change detection cheap and limits
    /// traffic to about one frame per second per active buff while the exact
    /// remaining time is still sent in the frame.
    fn publish_buffs(&mut self) -> Result<(), ServerError> {
        for (slot, buffs) in self.game.player_buffs() {
            let quantized: Vec<(u8, u8)> = buffs
                .iter()
                .map(|(kind, remaining)| (kind.id(), remaining.ceil().clamp(0.0, 60.0) as u8))
                .collect();
            match self.last_buffs.get(&slot) {
                None => {
                    self.last_buffs.insert(slot, quantized);
                }
                Some(previous) if *previous != quantized => {
                    let sync = BuffSync {
                        slot,
                        buffs: buffs
                            .iter()
                            .map(|(kind, remaining)| BuffEntry {
                                kind: kind.id(),
                                remaining: *remaining,
                            })
                            .collect(),
                    };
                    self.last_buffs.insert(slot, quantized);
                    self.net.broadcast_buffs(&sync)?;
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    /// Sends the invasion status when it starts, changes or ends.
    fn publish_event(&mut self) -> Result<(), ServerError> {
        let current = if let Some(invasion) = self.game.invasion() {
            Some(match invasion.kind {
                InvasionKind::Goblin => {
                    EventStatus::invasion(invasion.wave, invasion.required, invasion.kills)
                }
                InvasionKind::PumpkinMoon => {
                    EventStatus::pumpkin_moon(invasion.wave, invasion.required, invasion.kills)
                }
                InvasionKind::FrostMoon => {
                    EventStatus::frost_moon(invasion.wave, invasion.required, invasion.kills)
                }
                InvasionKind::Pirate => {
                    EventStatus::pirate_invasion(invasion.wave, invasion.required, invasion.kills)
                }
                InvasionKind::MartianMadness => {
                    EventStatus::martian_madness(invasion.wave, invasion.required, invasion.kills)
                }
            })
        } else if self.game.blood_moon() {
            Some(EventStatus::blood_moon())
        } else if self.game.solar_eclipse() {
            Some(EventStatus::solar_eclipse())
        } else {
            None
        };
        if self.last_event == current {
            return Ok(());
        }
        let status = current.unwrap_or_else(EventStatus::none);
        self.net.broadcast_event(&status)?;
        self.last_event = current;
        Ok(())
    }

    fn publish_entities(&mut self) -> Result<usize, ServerError> {
        let npcs = self.game.npc_snapshots();
        let items = self.game.item_snapshots();
        let count = npcs.len() + items.len();
        let current: BTreeSet<i16> = npcs.iter().map(|npc| npc.npc_id).collect();
        let removed: Vec<i16> = self.published_npcs.difference(&current).copied().collect();
        for id in removed {
            // Life 0 tells clients to remove the NPC.
            let removal = NpcSync::new(id, 0, 0.0, 0.0).with_life(0);
            self.net.broadcast_npc(&removal)?;
            self.published_npcs.remove(&id);
        }
        for npc in npcs {
            self.published_npcs.insert(npc.npc_id);
            self.net.broadcast_npc(&npc)?;
        }
        for item in items {
            self.net.broadcast_item(&item)?;
        }
        Ok(count)
    }
}

fn chest_slots(chest: &Chest) -> Vec<ChestSlot> {
    chest
        .items()
        .iter()
        .map(|slot| match slot {
            Some(item) => ChestSlot {
                item: item.item,
                stack: item.stack,
            },
            None => ChestSlot::EMPTY,
        })
        .collect()
}

fn chest_from_slots(slots: &[ChestSlot]) -> Chest {
    Chest::from_items(
        slots
            .iter()
            .map(|slot| (!slot.is_empty()).then_some(ChestItem::new(slot.item, slot.stack)))
            .collect(),
    )
}

/// Network form of the current tile at `(x, y)`.
fn tile_edit_at(world: &World, x: usize, y: usize) -> Option<TileEdit> {
    let tile = world.tile(x, y)?;
    Some(TileEdit {
        x: i16::try_from(x).ok()?,
        y: i16::try_from(y).ok()?,
        active: tile.is_active(),
        block: tile.block,
        wall: tile.wall,
        liquid: tile.liquid,
        liquid_kind: tile.liquid_kind,
        wire: tile.wire_bits(),
        frame_x: tile.frame_x,
        frame_y: tile.frame_y,
    })
}

fn tile_from(edit: TileEdit) -> Tile {
    let mut tile = Tile {
        active: edit.active,
        block: edit.block,
        wall: edit.wall,
        liquid: edit.liquid,
        liquid_kind: edit.liquid_kind,
        frame_x: edit.frame_x,
        frame_y: edit.frame_y,
        ..Tile::default()
    };
    tile.set_wire_bits(edit.wire);
    tile
}

fn inventory_message(slot: u8, sequence: u32, inventory: &Inventory) -> InventorySync {
    InventorySync {
        slot,
        sequence,
        selected: u8::try_from(inventory.selected_index()).unwrap_or(0),
        items: inventory
            .slots()
            .iter()
            .map(|slot| match slot {
                Some(stack) => InventoryItem {
                    item: stack.item,
                    stack: stack.stack,
                },
                None => InventoryItem::EMPTY,
            })
            .collect(),
    }
}
