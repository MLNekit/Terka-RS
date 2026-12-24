//! Multiplayer session for the client.
//!
//! Wraps [`NetClient`] into a pollable session and provides the pure helpers
//! that merge authoritative server state into local entities.

use std::collections::VecDeque;
use std::sync::mpsc::Receiver;

use terraria_entities::buffs::BuffKind;
use terraria_entities::drop::ItemDrop;
use terraria_entities::inventory::Inventory;
use terraria_entities::item::ItemStack;
use terraria_entities::npc::{Npc, NpcType};
use terraria_entities::player::{Input, Player};
use terraria_entities::projectile::{Projectile, ProjectileType};
use terraria_net::boss_summon::BossSummon;
use terraria_net::buff_sync::BuffSync;
use terraria_net::chest_sync::ChestSync;
use terraria_net::client::{ClientError, NetClient, NetSender, ServerMessage};
use terraria_net::fishing_sync::FishingSync;
use terraria_net::inventory_sync::{InventoryItem, InventorySync};
use terraria_net::item_sync::{ItemPickup, ItemSync};
use terraria_net::npc_sync::NpcSync;
use terraria_net::player_hp::PlayerHp;
use terraria_net::player_sync::{PlayerSync, with_sequence};
use terraria_net::projectile_sync::ProjectileSpawn;
use terraria_net::shop_sync::ShopSync;
use terraria_net::tile_edit::TileEdit;
use terraria_net::tile_section::TileSection;
use terraria_world::chest::Chest;
use terraria_world::world::World;

/// Upper bound on NPCs spawned from the network.
const MAX_REMOTE_NPCS: usize = 200;

/// Release number used in the network handshake.
pub const RELEASE: i32 = 329;

/// One locally simulated input kept until the server acknowledges it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputFrame {
    /// Monotonic sequence number sent to the server.
    pub sequence: u32,
    /// Input applied for this frame.
    pub input: Input,
}

/// Input history for client-side prediction and server reconciliation.
///
/// Every locally simulated frame is recorded. When the server acknowledges a
/// sequence, everything up to it is discarded and the remaining inputs are
/// replayed on top of the authoritative position.
#[derive(Debug, Default, Clone)]
pub struct Prediction {
    next_sequence: u32,
    acknowledged: Option<u32>,
    history: VecDeque<InputFrame>,
}

impl Prediction {
    /// Records one simulated input and returns its sequence number.
    pub fn record(&mut self, input: Input) -> u32 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        self.history.push_back(InputFrame { sequence, input });
        sequence
    }

    /// Drops inputs up to and including `sequence`, returning the rest in
    /// order, or `None` for a stale or missing acknowledgement.
    pub fn acknowledge(&mut self, sequence: u32) -> Option<Vec<Input>> {
        if self
            .acknowledged
            .is_some_and(|acknowledged| sequence <= acknowledged)
        {
            return None;
        }
        self.acknowledged = Some(sequence);
        while self
            .history
            .front()
            .is_some_and(|frame| frame.sequence <= sequence)
        {
            self.history.pop_front();
        }
        Some(self.history.iter().map(|frame| frame.input).collect())
    }

    /// Unacknowledged inputs.
    #[must_use]
    pub fn pending(&self) -> &VecDeque<InputFrame> {
        &self.history
    }
}

/// Smoothed remote position that eases toward the latest server value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interpolated {
    current: (f32, f32),
    target: (f32, f32),
}

impl Interpolated {
    /// Starts at `position`.
    #[must_use]
    pub fn new(position: (f32, f32)) -> Self {
        Self {
            current: position,
            target: position,
        }
    }

    /// Sets the latest authoritative position.
    pub fn set_target(&mut self, position: (f32, f32)) {
        self.target = position;
    }

    /// Current smoothed position.
    #[must_use]
    pub fn position(&self) -> (f32, f32) {
        self.current
    }

    /// Eases toward the target; `rate` is the per-second convergence speed.
    pub fn update(&mut self, dt: f32, rate: f32) {
        let blend = 1.0 - (-rate.max(0.0) * dt.clamp(0.0, 0.25)).exp();
        self.current.0 += (self.target.0 - self.current.0) * blend;
        self.current.1 += (self.target.1 - self.current.1) * blend;
    }
}

/// A live connection to a server.
#[derive(Debug)]
pub struct Multiplayer {
    sender: NetSender,
    receiver: Receiver<ServerMessage>,
    prediction: Prediction,
    inventory_sequence: u32,
}

impl Multiplayer {
    /// Connects to `address` and starts the background reader.
    pub fn connect(address: &str, release: i32) -> Result<Self, ClientError> {
        let client = NetClient::connect(address, release)?;
        let (sender, receiver) = client.into_split()?;
        Ok(Self {
            sender,
            receiver,
            prediction: Prediction::default(),
            inventory_sequence: 0,
        })
    }

    /// Assigned player slot.
    #[must_use]
    pub fn slot(&self) -> u8 {
        self.sender.slot()
    }

    /// Reconnect token for this session.
    #[must_use]
    pub fn token(&self) -> u64 {
        self.sender.token()
    }

    /// Sends the local player's state to the server.
    pub fn send_player(&mut self, sync: &PlayerSync) -> Result<(), ClientError> {
        self.sender.send_player(sync)
    }

    /// Records one locally simulated input and sends the resulting state.
    ///
    /// Returns the sequence number the server will acknowledge.
    pub fn send_player_input(&mut self, input: Input, player: &Player) -> Result<u32, ClientError> {
        let sequence = self.prediction.record(input);
        let mut sync = PlayerSync::new(self.sender.slot(), player.x(), player.y())
            .with_direction(player.facing())
            .with_velocity(player.vx(), player.vy());
        sync.control = input.to_control_bits();
        self.sender.send_player(&with_sequence(sync, sequence))?;
        Ok(sequence)
    }

    /// Drops acknowledged inputs and returns the ones to replay.
    pub fn acknowledge(&mut self, sequence: u32) -> Option<Vec<Input>> {
        self.prediction.acknowledge(sequence)
    }

    /// Sends a projectile spawn to the server.
    pub fn send_projectile(&mut self, spawn: &ProjectileSpawn) -> Result<(), ClientError> {
        self.sender.send_projectile(spawn)
    }

    /// Tells the server that an item was picked up.
    pub fn send_pickup(&mut self, pickup: &ItemPickup) -> Result<(), ClientError> {
        self.sender.send_pickup(pickup)
    }

    /// Sends a chest request or contents update.
    pub fn send_chest(&mut self, chest: &ChestSync) -> Result<(), ClientError> {
        self.sender.send_chest(chest)
    }

    /// Sends a shop request, purchase or close.
    pub fn send_shop(&mut self, shop: &ShopSync) -> Result<(), ClientError> {
        self.sender.send_shop(shop)
    }

    /// Sends a fishing cast, reel or event.
    pub fn send_fishing(&mut self, fishing: &FishingSync) -> Result<(), ClientError> {
        self.sender.send_fishing(fishing)
    }

    /// Sends one tile edit to the server.
    pub fn send_tile_edit(&mut self, edit: &TileEdit) -> Result<(), ClientError> {
        self.sender.send_tile_edit(edit)
    }

    /// Requests a boss summon from the server.
    pub fn send_summon(&mut self, summon: &BossSummon) -> Result<(), ClientError> {
        self.sender.send_summon(summon)
    }

    /// Requests use of one consumable item.
    pub fn send_consumable(
        &mut self,
        request: &terraria_net::consumable_use::ConsumableUse,
    ) -> Result<(), ClientError> {
        self.sender.send_consumable(request)
    }

    /// Sends the currently equipped armor.
    pub fn send_equip(
        &mut self,
        sync: &terraria_net::equip_sync::EquipSync,
    ) -> Result<(), ClientError> {
        self.sender.send_equip(sync)
    }

    /// Requests a wire toggle at a tile.
    pub fn send_wire_toggle(
        &mut self,
        toggle: &terraria_net::wire_toggle::WireToggle,
    ) -> Result<(), ClientError> {
        self.sender.send_wire_toggle(toggle)
    }

    /// Sends the local inventory with the next sequence number.
    ///
    /// Returns the sequence the server will echo.
    pub fn send_inventory(&mut self, inventory: &Inventory) -> Result<u32, ClientError> {
        self.inventory_sequence = self.inventory_sequence.wrapping_add(1);
        let sync = inventory_sync(self.sender.slot(), self.inventory_sequence, inventory);
        self.sender.send_inventory(&sync)?;
        Ok(self.inventory_sequence)
    }

    /// Whether a server inventory copy is at least as new as everything sent.
    #[must_use]
    pub fn accepts_inventory(&self, sync: &InventorySync) -> bool {
        sync.slot == self.sender.slot() && inventory_is_current(sync, self.inventory_sequence)
    }

    /// Adopts the server's sequence after applying its copy.
    pub fn adopt_inventory_sequence(&mut self, sequence: u32) {
        self.inventory_sequence = self.inventory_sequence.max(sequence);
    }

    /// Number of unacknowledged inputs.
    #[must_use]
    pub fn pending_inputs(&self) -> usize {
        self.prediction.pending().len()
    }

    /// Drains pending server messages without blocking.
    pub fn poll(&mut self) -> Vec<ServerMessage> {
        let mut messages = Vec::new();
        while let Ok(message) = self.receiver.try_recv() {
            messages.push(message);
        }
        messages
    }

    /// Closes the connection.
    pub fn shutdown(self) {
        let _ = self.sender.shutdown();
    }
}

/// Merges one authoritative NPC snapshot into `npcs`.
///
/// NPCs are identified by their unique network identity, so repeated
/// snapshots update the same entity instead of spawning duplicates. Unknown
/// NPC types become generic NPCs and the list is capped.
pub fn apply_npc_sync(npcs: &mut Vec<Npc>, sync: &NpcSync) {
    let identity = u16::try_from(sync.npc_id).unwrap_or(0);
    if sync.life == Some(0) {
        npcs.retain(|npc| npc.net_id() != identity);
        return;
    }
    if let Some(npc) = npcs.iter_mut().find(|npc| npc.net_id() == identity) {
        apply_npc_state(npc, sync);
        return;
    }
    if npcs.len() >= MAX_REMOTE_NPCS {
        return;
    }
    let kind = u16::try_from(sync.net_id).unwrap_or(0);
    let mut npc = npc_for_type(kind);
    npc.set_net_id(identity);
    apply_npc_state(&mut npc, sync);
    npcs.push(npc);
}

/// Copies position, velocity and boss phase from a snapshot.
fn apply_npc_state(npc: &mut Npc, sync: &NpcSync) {
    npc.set_position(sync.x, sync.y);
    npc.set_velocity(sync.vx, sync.vy);
    if let Some(life) = sync.life {
        let max_life = npc.max_life();
        npc.sync_health(life, max_life);
    }
    if let Some(phase) = sync.ai.first() {
        npc.set_boss_phase(phase.clamp(1.0, 2.0) as u8);
    }
}

fn npc_for_type(kind: u16) -> Npc {
    match NpcType::from_id(kind) {
        Some(npc_type) => npc_type.spawn(0.0, 0.0),
        None => Npc::new(kind, 0.0, 0.0, 20.0, 20.0, 30, 8),
    }
}

/// Merges one authoritative item drop into `drops`.
///
/// Drops are identified by the server's item id; an existing drop is moved
/// instead of replaced so its pickup delay keeps running.
pub fn apply_item_sync(drops: &mut Vec<ItemDrop>, sync: &ItemSync) {
    let (Ok(item), Ok(stack)) = (u16::try_from(sync.net_id), u16::try_from(sync.stack)) else {
        return;
    };
    if item == 0 || stack == 0 {
        drops.retain(|drop| drop.net_id() != Some(sync.item_id));
        return;
    }
    if let Some(drop) = drops
        .iter_mut()
        .find(|drop| drop.net_id() == Some(sync.item_id))
    {
        drop.set_position(sync.x, sync.y);
        drop.set_velocity(sync.vx, sync.vy);
        return;
    }
    let mut drop =
        ItemDrop::new(ItemStack { item, stack }, sync.x, sync.y).with_net_id(sync.item_id);
    drop.set_velocity(sync.vx, sync.vy);
    drops.push(drop);
}

/// Applies server health to the local player when `hp` is for `slot`.
pub fn apply_player_hp(player: &mut Player, slot: u8, hp: &PlayerHp) {
    if hp.slot == slot {
        player.sync_health(i32::from(hp.hp), i32::from(hp.max_hp));
    }
}

/// Replaces the local player's buffs with the server's authoritative list.
///
/// Other player slots are ignored until remote buff visuals exist.
pub fn apply_buff_sync(player: &mut Player, slot: u8, sync: &BuffSync) {
    if sync.slot != slot {
        return;
    }
    let buffs = player.buffs_mut();
    buffs.clear();
    for entry in &sync.buffs {
        if let Some(kind) = BuffKind::from_id(entry.kind) {
            buffs.apply(kind, entry.remaining);
        }
    }
}

/// Filled part of a remote player's health bar.
#[must_use]
// HP values are small, so the ratio loses nothing in practice.
#[allow(clippy::cast_precision_loss)]
pub fn health_fill(bounds: terraria_core::Rect, hp: i32, max_hp: i32) -> terraria_core::Rect {
    let fraction = if max_hp <= 0 {
        0.0
    } else {
        (hp as f32 / max_hp as f32).clamp(0.0, 1.0)
    };
    terraria_core::Rect::new(bounds.x, bounds.y, bounds.width * fraction, bounds.height)
}

/// Marker color for a remote player, by their strongest buff.
///
/// Debuffs win over buffs so danger is visible first.
#[must_use]
pub fn buff_tint(kinds: &[u8]) -> [f32; 4] {
    let has = |kind: BuffKind| kinds.iter().any(|id| BuffKind::from_id(*id) == Some(kind));
    if has(BuffKind::OnFire) {
        [1.0, 0.4, 0.1, 1.0]
    } else if has(BuffKind::Poisoned) {
        [0.4, 0.9, 0.2, 1.0]
    } else if has(BuffKind::Regeneration) {
        [0.3, 0.8, 1.0, 1.0]
    } else {
        [0.3, 0.7, 1.0, 1.0]
    }
}

/// Short buff names for a remote player, or `None` without known buffs.
#[must_use]
pub fn buff_label(kinds: &[u8]) -> Option<String> {
    let names: Vec<&str> = kinds
        .iter()
        .filter_map(|id| BuffKind::from_id(*id))
        .map(|kind| match kind {
            BuffKind::OnFire => "On Fire",
            BuffKind::Poisoned => "Poisoned",
            BuffKind::Regeneration => "Regeneration",
            BuffKind::Stoned => "Stoned",
            BuffKind::Slow => "Slow",
            BuffKind::Cursed => "Cursed",
            BuffKind::Frostburn => "Frostburn",
            BuffKind::CursedInferno => "Cursed Inferno",
            BuffKind::Ichor => "Ichor",
            BuffKind::Confused => "Confused",
            BuffKind::Silenced => "Silenced",
            BuffKind::Darkness => "Darkness",
            BuffKind::Chilled => "Chilled",
            BuffKind::Frozen => "Frozen",
            BuffKind::AcidVenom => "Acid Venom",
            BuffKind::Blackout => "Blackout",
            BuffKind::Bleeding => "Bleeding",
            BuffKind::BrokenArmor => "Broken Armor",
            BuffKind::Weak => "Weak",
            BuffKind::Electrified => "Electrified",
            BuffKind::Obstructed => "Obstructed",
        })
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// Applies one projectile snapshot.
///
/// Updates the remote projectile with the same id or spawns it. Returns
/// whether a new projectile was created.
pub fn apply_projectile_sync(projectiles: &mut Vec<Projectile>, spawn: &ProjectileSpawn) -> bool {
    if let Some(existing) = projectiles
        .iter_mut()
        .find(|projectile| projectile.net_id() == Some(spawn.id))
    {
        existing.set_position(spawn.x, spawn.y);
        existing.set_velocity(spawn.vx, spawn.vy);
        return false;
    }
    projectiles.push(
        Projectile::new(spawn.x, spawn.y, spawn.vx, spawn.vy, spawn.damage)
            .with_kind(ProjectileType::from_id(spawn.kind).unwrap_or_default())
            .with_net_id(spawn.id)
            .with_owner(spawn.owner),
    );
    true
}

/// Removes a remote projectile by network id.
///
/// Returns whether one was removed.
pub fn apply_projectile_remove(projectiles: &mut Vec<Projectile>, id: i16) -> bool {
    let before = projectiles.len();
    projectiles.retain(|projectile| projectile.net_id() != Some(id));
    projectiles.len() != before
}

/// Whether a projectile is simulated by the server and only mirrored locally.
///
/// Remote projectiles are moved by server snapshots, so the client must not
/// run its own physics (and tile collision) on them.
#[must_use]
pub fn is_server_owned(projectile: &Projectile) -> bool {
    projectile.net_id().is_some()
}

/// Applies one tile edit from another client.
///
/// Returns `false` outside the world or for negative coordinates.
pub fn apply_tile_edit(world: &mut World, edit: &TileEdit) -> bool {
    let (Ok(x), Ok(y)) = (usize::try_from(edit.x), usize::try_from(edit.y)) else {
        return false;
    };
    let mut tile = terraria_core::Tile {
        active: edit.active,
        block: edit.block,
        wall: edit.wall,
        liquid: edit.liquid,
        liquid_kind: edit.liquid_kind,
        frame_x: edit.frame_x,
        frame_y: edit.frame_y,
        ..terraria_core::Tile::default()
    };
    tile.set_wire_bits(edit.wire);
    world.set_tile(x, y, tile)
}

/// Builds the network form of `inventory` for player `slot` at `sequence`.
#[must_use]
pub fn inventory_sync(slot: u8, sequence: u32, inventory: &Inventory) -> InventorySync {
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

/// Whether a server inventory copy is at least as new as the local sends.
///
/// `local_sequence` is the last sequence number this client sent.
#[must_use]
pub fn inventory_is_current(sync: &InventorySync, local_sequence: u32) -> bool {
    sync.sequence >= local_sequence
}

/// Replaces a local inventory with an authoritative server copy.
///
/// Returns `false` when the message has no usable slots.
#[must_use]
pub fn apply_inventory_sync(inventory: &mut Inventory, sync: &InventorySync) -> bool {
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
    inventory.replace(slots, usize::from(sync.selected))
}

/// Copies one received tile section into the local world.
///
/// Returns the number of tiles written. Tiles outside the local world are
/// skipped, so a section from a larger world is clipped safely. Chest records
/// create empty chests when none exists at that position.
pub fn apply_tile_section(world: &mut World, section: &TileSection) -> usize {
    let (Ok(width), Ok(start_x), Ok(start_y)) = (
        usize::try_from(section.width),
        usize::try_from(section.start_x),
        usize::try_from(section.start_y),
    ) else {
        return 0;
    };
    if width == 0 {
        return 0;
    }
    let mut written = 0;
    for (index, tile) in section.tiles.iter().enumerate() {
        if world.set_tile(
            start_x + index % width,
            start_y + index / width,
            tile.as_tile(),
        ) {
            written += 1;
        }
    }
    for chest in &section.chests {
        let (Ok(x), Ok(y)) = (usize::try_from(chest.x), usize::try_from(chest.y)) else {
            continue;
        };
        if world.chest(x, y).is_none() {
            world.set_chest(x, y, Chest::new());
        }
    }
    written
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::{Duration, Instant};

    use terraria_net::player_sync::sequence;
    use terraria_net::server::{ServerConfig, SessionServer};
    use terraria_net::session::SessionRegistry;

    use super::*;

    fn npc_sync(x: f32) -> NpcSync {
        NpcSync::new(0, 2, x, 100.0)
    }

    fn item_sync(x: f32) -> ItemSync {
        ItemSync {
            item_id: 1,
            x,
            y: 50.0,
            vx: 2.0,
            vy: 0.0,
            stack: 3,
            prefix: 0,
            no_delay: 0,
            net_id: 3,
        }
    }

    #[test]
    fn npc_snapshot_updates_the_same_entity() {
        let mut npcs = Vec::new();
        apply_npc_sync(&mut npcs, &npc_sync(10.0));
        assert_eq!(npcs.len(), 1);
        assert_eq!((npcs[0].x(), npcs[0].y()), (10.0, 100.0));
        apply_npc_sync(&mut npcs, &npc_sync(30.0));
        assert_eq!(npcs.len(), 1);
        assert_eq!(npcs[0].x(), 30.0);
    }

    #[test]
    fn remote_health_fill_clamps() {
        let bounds = terraria_core::Rect::new(10.0, 20.0, 40.0, 4.0);
        assert_eq!(health_fill(bounds, 50, 100).width, 20.0);
        assert_eq!(health_fill(bounds, -5, 100).width, 0.0);
        assert_eq!(health_fill(bounds, 500, 100).width, 40.0);
        assert_eq!(health_fill(bounds, 50, 0).width, 0.0);
        assert_eq!(health_fill(bounds, 50, 100).x, 10.0);
    }

    #[test]
    fn remote_buff_tints_prioritize_danger() {
        assert_eq!(buff_tint(&[]), [0.3, 0.7, 1.0, 1.0]);
        assert_eq!(
            buff_tint(&[BuffKind::Regeneration.id()]),
            [0.3, 0.8, 1.0, 1.0]
        );
        // A debuff wins over a buff.
        assert_eq!(
            buff_tint(&[
                BuffKind::Regeneration.id(),
                BuffKind::OnFire.id(),
                BuffKind::Poisoned.id()
            ]),
            [1.0, 0.4, 0.1, 1.0]
        );
    }

    #[test]
    fn remote_buff_labels_name_known_buffs() {
        assert_eq!(buff_label(&[]), None);
        assert_eq!(buff_label(&[99]), None);
        assert_eq!(
            buff_label(&[BuffKind::Poisoned.id(), BuffKind::Regeneration.id()]),
            Some("Poisoned, Regeneration".to_string())
        );
    }

    #[test]
    fn npc_snapshot_applies_life() {
        let mut npcs = Vec::new();
        apply_npc_sync(&mut npcs, &NpcSync::new(0, 4, 0.0, 0.0).with_life(120));
        assert_eq!(npcs[0].life(), 120);
        apply_npc_sync(&mut npcs, &NpcSync::new(0, 4, 0.0, 0.0).with_life(20));
        assert_eq!(npcs[0].life(), 20);
    }

    #[test]
    fn unknown_npc_type_becomes_generic() {
        let mut npcs = Vec::new();
        apply_npc_sync(&mut npcs, &NpcSync::new(4, 999, 1.0, 2.0));
        assert_eq!(npcs.len(), 1);
        assert_eq!(npcs[0].net_id(), 4);
        assert_eq!(npcs[0].id(), 999);
    }

    #[test]
    fn npc_removal_snapshot_removes_the_entity() {
        let mut npcs = Vec::new();
        apply_npc_sync(&mut npcs, &npc_sync(10.0));
        assert_eq!(npcs.len(), 1);
        apply_npc_sync(&mut npcs, &NpcSync::new(0, 2, 0.0, 0.0).with_life(0));
        assert!(npcs.is_empty());
    }

    #[test]
    fn npc_removal_only_removes_the_matching_identity() {
        let mut npcs = Vec::new();
        apply_npc_sync(&mut npcs, &NpcSync::new(1, 2, 0.0, 0.0));
        apply_npc_sync(&mut npcs, &NpcSync::new(2, 2, 40.0, 0.0));
        assert_eq!(npcs.len(), 2);
        apply_npc_sync(&mut npcs, &NpcSync::new(1, 2, 0.0, 0.0).with_life(0));
        assert_eq!(npcs.len(), 1);
        assert_eq!(npcs[0].net_id(), 2);
    }

    #[test]
    fn item_snapshot_moves_the_existing_drop() {
        let mut drops = Vec::new();
        apply_item_sync(&mut drops, &item_sync(10.0));
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].net_id(), Some(1));
        apply_item_sync(&mut drops, &item_sync(40.0));
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].x(), 40.0);
        apply_item_sync(
            &mut drops,
            &ItemSync {
                stack: 0,
                ..item_sync(40.0)
            },
        );
        assert!(drops.is_empty());
    }

    #[test]
    fn health_applies_only_to_our_slot() {
        let mut player = Player::new(0.0, 0.0);
        apply_player_hp(
            &mut player,
            1,
            &PlayerHp {
                slot: 2,
                hp: 10,
                max_hp: 120,
            },
        );
        assert_eq!(player.life(), 100);
        apply_player_hp(
            &mut player,
            1,
            &PlayerHp {
                slot: 1,
                hp: 10,
                max_hp: 120,
            },
        );
        assert_eq!(player.life(), 10);
        assert_eq!(player.max_life(), 120);
    }

    #[test]
    fn buff_sync_applies_only_to_our_slot() {
        let mut player = Player::new(0.0, 0.0);
        player.buffs_mut().apply(BuffKind::Poisoned, 10.0);
        apply_buff_sync(
            &mut player,
            0,
            &BuffSync {
                slot: 1,
                buffs: vec![terraria_net::buff_sync::BuffEntry {
                    kind: BuffKind::OnFire.id(),
                    remaining: 3.0,
                }],
            },
        );
        assert!(player.buffs().is_active(BuffKind::Poisoned));
        assert!(!player.buffs().is_active(BuffKind::OnFire));
    }

    #[test]
    fn buff_sync_replaces_local_buffs() {
        let mut player = Player::new(0.0, 0.0);
        player.buffs_mut().apply(BuffKind::Poisoned, 10.0);
        apply_buff_sync(
            &mut player,
            0,
            &BuffSync {
                slot: 0,
                buffs: vec![
                    terraria_net::buff_sync::BuffEntry {
                        kind: BuffKind::OnFire.id(),
                        remaining: 3.0,
                    },
                    // Unknown ids from a newer server are ignored.
                    terraria_net::buff_sync::BuffEntry {
                        kind: 99,
                        remaining: 2.0,
                    },
                ],
            },
        );
        assert!(!player.buffs().is_active(BuffKind::Poisoned));
        assert!((player.buffs().remaining(BuffKind::OnFire) - 3.0).abs() < 0.001);
        assert_eq!(player.buffs().entries().len(), 1);
    }

    #[test]
    fn session_receives_server_state_over_tcp() {
        let mut server = SessionServer::bind(
            "127.0.0.1:0",
            ServerConfig {
                connection_rate: 100.0,
                connection_burst: 100.0,
                packet_rate: 100.0,
                packet_burst: 100.0,
            },
            SessionRegistry::new(4, 5.0),
            RELEASE,
        )
        .unwrap();
        server
            .broadcast_npc(&NpcSync::new(0, 2, 100.0, 200.0))
            .unwrap();
        let address = server.local_addr().unwrap().to_string();
        let client = thread::spawn(move || Multiplayer::connect(&address, RELEASE).unwrap());
        let handle = server.spawn_one(0.0).unwrap().unwrap();
        let mut client = client.join().unwrap();
        assert_eq!(client.slot(), 0);

        let mut npcs = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(2);
        while npcs.is_empty() {
            for message in client.poll() {
                if let ServerMessage::Npc(sync) = message {
                    apply_npc_sync(&mut npcs, &sync);
                }
            }
            assert!(Instant::now() < deadline, "no NPC snapshot received");
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(npcs.len(), 1);
        assert_eq!((npcs[0].x(), npcs[0].y()), (100.0, 200.0));

        client.shutdown();
        handle.join().unwrap().unwrap();
    }

    #[test]
    fn session_receives_the_world_snapshot() {
        use terraria_net::tile_section::{SectionTile, TileSection};
        use terraria_net::world_info::WorldInfo;

        let mut server = SessionServer::bind(
            "127.0.0.1:0",
            ServerConfig {
                connection_rate: 100.0,
                connection_burst: 100.0,
                packet_rate: 100.0,
                packet_burst: 100.0,
            },
            SessionRegistry::new(4, 5.0),
            RELEASE,
        )
        .unwrap();
        let info = WorldInfo::new(0, 0, 0, 8, 8, (4, 4), 3, 5, 0, "Test", 0);
        let section = TileSection::new(
            0,
            0,
            2,
            1,
            vec![
                SectionTile {
                    active: true,
                    block: 5,
                    ..SectionTile::default()
                },
                SectionTile::default(),
            ],
            &[],
        )
        .unwrap();
        server.set_initial_frames(vec![info.to_frame().unwrap(), section.to_frame().unwrap()]);

        let address = server.local_addr().unwrap().to_string();
        let client = thread::spawn(move || Multiplayer::connect(&address, RELEASE).unwrap());
        let handle = server.spawn_one(0.0).unwrap().unwrap();
        let mut client = client.join().unwrap();

        let mut world_info = None;
        let mut world = World::new(8, 8).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while world_info.is_none() || world.tile(0, 0).unwrap().block != 5 {
            for message in client.poll() {
                match message {
                    ServerMessage::WorldInfo(info) => world_info = Some(info),
                    ServerMessage::TileSection(section) => {
                        apply_tile_section(&mut world, &section);
                    }
                    _ => {}
                }
            }
            assert!(Instant::now() < deadline, "no world snapshot received");
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(world_info.unwrap().world_name, "Test");
        assert_eq!(world.tile(0, 0).unwrap().block, 5);

        client.shutdown();
        handle.join().unwrap().unwrap();
    }

    #[test]
    fn tile_section_overwrites_the_local_world() {
        use terraria_core::LiquidKind;
        use terraria_net::tile_section::{SectionTile, TileSection};

        let tiles = vec![
            SectionTile {
                active: true,
                block: 5,
                ..SectionTile::default()
            },
            SectionTile::default(),
            SectionTile {
                wall: 2,
                liquid: 50,
                liquid_kind: LiquidKind::Water,
                ..SectionTile::default()
            },
            SectionTile {
                active: true,
                block: 300,
                ..SectionTile::default()
            },
        ];
        let section = TileSection::new(1, 1, 2, 2, tiles, &[]).unwrap();
        let mut world = World::new(4, 4).unwrap();
        assert_eq!(apply_tile_section(&mut world, &section), 4);
        assert_eq!(world.tile(1, 1).unwrap().block, 5);
        assert_eq!(world.tile(1, 2).unwrap().wall, 2);
        assert_eq!(world.tile(1, 2).unwrap().liquid, 50);
        assert_eq!(world.tile(2, 2).unwrap().block, 300);
    }

    #[test]
    fn tile_section_is_clipped_to_the_local_world() {
        use terraria_net::tile_section::{SectionTile, TileSection};

        let section = TileSection::new(3, 3, 2, 2, vec![SectionTile::default(); 4], &[]).unwrap();
        let mut world = World::new(4, 4).unwrap();
        assert_eq!(apply_tile_section(&mut world, &section), 1);
    }

    fn flat_world() -> World {
        let mut world = World::new(80, 20).unwrap();
        for x in 0..80 {
            world.set_tile(
                x,
                10,
                terraria_core::Tile {
                    active: true,
                    block: 1,
                    ..terraria_core::Tile::default()
                },
            );
        }
        world
    }

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn prediction_replays_unacknowledged_inputs() {
        use terraria_entities::collision::TileRegistry;

        let world = flat_world();
        let registry = TileRegistry::new(true);
        let input = Input {
            right: true,
            ..Input::default()
        };
        let mut player = Player::new(100.0, 10.0 * 16.0 - 42.0);
        let mut prediction = Prediction::default();
        let mut states = Vec::new();
        for _ in 0..5 {
            player.update(DT, input, &world, &registry);
            states.push((player.x(), player.y(), player.vx(), player.vy()));
            prediction.record(input);
        }

        // The server acknowledges the second frame: reconcile from there.
        let pending = prediction.acknowledge(1).unwrap();
        assert_eq!(pending.len(), 3);
        let (x, y, vx, vy) = states[1];
        player.set_position(x, y);
        player.set_velocity(vx, vy);
        for input in pending {
            player.update(DT, input, &world, &registry);
        }
        assert!((player.x() - states[4].0).abs() < 0.01);
        assert!((player.y() - states[4].1).abs() < 0.01);
    }

    #[test]
    fn stale_acknowledgements_are_ignored() {
        let mut prediction = Prediction::default();
        prediction.record(Input::default());
        prediction.record(Input::default());
        assert!(prediction.acknowledge(0).is_some());
        assert!(prediction.acknowledge(0).is_none());
        assert_eq!(prediction.pending().len(), 1);
    }

    #[test]
    fn interpolated_position_eases_toward_the_target() {
        let mut position = Interpolated::new((0.0, 0.0));
        position.set_target((100.0, 50.0));
        position.update(DT, 12.0);
        let (x, y) = position.position();
        assert!(x > 0.0 && x < 100.0, "no overshoot: {x}");
        assert!(y > 0.0 && y < 50.0, "no overshoot: {y}");
        for _ in 0..240 {
            position.update(DT, 12.0);
        }
        let (x, y) = position.position();
        assert!((x - 100.0).abs() < 1.0);
        assert!((y - 50.0).abs() < 1.0);
    }

    #[test]
    fn sequences_roundtrip_through_player_sync() {
        let sync = with_sequence(PlayerSync::new(3, 10.0, 20.0), 42);
        assert_eq!(sequence(&sync), Some(42));
        assert_eq!(sequence(&PlayerSync::new(0, 0.0, 0.0)), None);
    }

    #[test]
    fn tile_edit_writes_the_final_state() {
        let edit = TileEdit {
            x: 2,
            y: 3,
            active: true,
            block: 5,
            wall: 1,
            liquid: 60,
            liquid_kind: terraria_core::LiquidKind::Water,
            wire: 0b0101,
            frame_x: 18,
            frame_y: 36,
        };
        let mut world = World::new(4, 4).unwrap();
        assert!(apply_tile_edit(&mut world, &edit));
        let tile = world.tile(2, 3).unwrap();
        assert!(tile.is_active());
        assert_eq!(tile.block, 5);
        assert_eq!(tile.wall, 1);
        assert_eq!(tile.liquid, 60);
        assert_eq!(tile.wire_bits(), 0b0101);
        assert_eq!((tile.frame_x, tile.frame_y), (18, 36));
        assert!(!apply_tile_edit(&mut world, &TileEdit { x: 9, ..edit }));
        assert!(!apply_tile_edit(&mut world, &TileEdit { x: -1, ..edit }));
    }

    #[test]
    fn inventory_sync_carries_every_slot() {
        use terraria_entities::item::{ItemDefinition, ItemRegistry};

        const TORCH: u16 = 2;
        let registry = ItemRegistry::from_definitions(vec![ItemDefinition {
            id: TORCH,
            name: "Torch",
            max_stack: 99,
            icon: None,
            weapon: None,
        }]);
        let mut inventory = Inventory::try_new(3).unwrap();
        inventory.add(TORCH, 5, &registry);
        inventory.select(2);
        let sync = inventory_sync(4, 7, &inventory);
        assert_eq!(sync.slot, 4);
        assert_eq!(sync.sequence, 7);
        assert_eq!(sync.selected, 2);
        assert_eq!(
            sync.items[0],
            InventoryItem {
                item: TORCH,
                stack: 5
            }
        );
        assert_eq!(sync.items[1], InventoryItem::EMPTY);
        assert_eq!(sync.items.len(), 3);
        let parsed = InventorySync::parse(&sync.to_frame().unwrap()).unwrap();
        assert_eq!(parsed, sync);
    }

    #[test]
    fn server_inventory_replaces_the_local_copy() {
        let mut inventory = Inventory::try_new(2).unwrap();
        let sync = InventorySync {
            slot: 0,
            sequence: 3,
            selected: 1,
            items: vec![
                InventoryItem { item: 2, stack: 5 },
                InventoryItem { item: 7, stack: 10 },
            ],
        };
        assert!(apply_inventory_sync(&mut inventory, &sync));
        assert_eq!(inventory.slots()[0], Some(ItemStack { item: 2, stack: 5 }));
        assert_eq!(inventory.slots()[1], Some(ItemStack { item: 7, stack: 10 }));
        assert_eq!(inventory.selected_index(), 1);
    }

    #[test]
    fn stale_inventory_copies_are_rejected() {
        let mut sync = InventorySync {
            slot: 0,
            sequence: 4,
            selected: 0,
            items: vec![InventoryItem::EMPTY],
        };
        assert!(inventory_is_current(&sync, 4));
        assert!(!inventory_is_current(&sync, 5));
        sync.sequence = 6;
        assert!(inventory_is_current(&sync, 5));
    }

    #[test]
    fn projectile_snapshots_update_in_place() {
        let mut projectiles = Vec::new();
        let spawn = ProjectileSpawn {
            id: 7,
            owner: 1,
            x: 10.0,
            y: 20.0,
            vx: 100.0,
            vy: 0.0,
            damage: 25,
            kind: 0,
        };
        assert!(apply_projectile_sync(&mut projectiles, &spawn));
        assert_eq!(projectiles.len(), 1);
        assert!(!apply_projectile_sync(
            &mut projectiles,
            &ProjectileSpawn { x: 40.0, ..spawn }
        ));
        assert_eq!(projectiles.len(), 1);
        assert_eq!(projectiles[0].x(), 40.0);
        assert_eq!(projectiles[0].net_id(), Some(7));
        assert_eq!(projectiles[0].owner(), Some(1));

        assert!(apply_projectile_remove(&mut projectiles, 7));
        assert!(projectiles.is_empty());
        assert!(!apply_projectile_remove(&mut projectiles, 7));
    }

    #[test]
    fn only_local_projectiles_are_simulated_locally() {
        let local = Projectile::new(0.0, 0.0, 1.0, 0.0, 1);
        assert!(!is_server_owned(&local));
        let remote = Projectile::new(0.0, 0.0, 1.0, 0.0, 1).with_net_id(5);
        assert!(is_server_owned(&remote));
    }

    #[test]
    fn boss_phase_from_the_network_is_applied() {
        let mut npcs = Vec::new();
        let mut sync = NpcSync::new(1, 4, 0.0, 0.0);
        sync.ai = vec![2.0];
        apply_npc_sync(&mut npcs, &sync);
        assert_eq!(npcs[0].boss_phase(), Some(2));
    }

    #[test]
    fn prediction_converges_after_a_server_correction() {
        use terraria_entities::collision::TileRegistry;
        use terraria_net::server::ServerConfig;
        use terraria_net::session::SessionRegistry;
        use terraria_server::{GameServer, GameState};

        let world = flat_world();
        let mut server = GameServer::bind(
            "127.0.0.1:0",
            ServerConfig {
                connection_rate: 100.0,
                connection_burst: 100.0,
                packet_rate: 100.0,
                packet_burst: 100.0,
            },
            SessionRegistry::new(4, 5.0),
            RELEASE,
            GameState::new(world.clone(), TileRegistry::new(true)),
        )
        .unwrap();
        let address = server.local_addr().unwrap().to_string();
        let client = thread::spawn(move || Multiplayer::connect(&address, RELEASE).unwrap());
        let handle = server.spawn_one(0.0).unwrap().unwrap();
        let mut client = client.join().unwrap();

        let registry = TileRegistry::new(true);
        let input = Input {
            right: true,
            ..Input::default()
        };
        let mut player = Player::new(100.0, 10.0 * 16.0 - 42.0);
        player.update(DT, input, &world, &registry);
        client.send_player_input(input, &player).unwrap();

        // Wait until the session holds the input, then run one server tick.
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if server
                .sessions()
                .lock()
                .unwrap()
                .player(0)
                .is_some_and(|state| state.sequence == 0)
            {
                break;
            }
            assert!(Instant::now() < deadline, "input not received");
            thread::sleep(Duration::from_millis(5));
        }
        server.tick(DT).unwrap();

        // The authoritative frame carries the server position for our slot.
        let mut echoes = wait_for_echoes(&mut client, 1);
        let correction = echoes.remove(0);
        assert_eq!(sequence(&correction), Some(0));
        assert!(correction.x > player.x(), "server moves the player right");
        let pending = client.acknowledge(0).unwrap();
        assert_eq!(pending.len(), 0);
        player.set_position(correction.x, correction.y);
        if let Some((vx, vy)) = correction.velocity {
            player.set_velocity(vx, vy);
        }
        for input in pending {
            player.update(DT, input, &world, &registry);
        }
        assert!((player.x() - correction.x).abs() < 0.01);

        client.shutdown();
        handle.join().unwrap().unwrap();
    }

    fn wait_for_echoes(client: &mut Multiplayer, count: usize) -> Vec<PlayerSync> {
        let mut echoes = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(2);
        while echoes.len() < count {
            for message in client.poll() {
                if let ServerMessage::Player(sync) = message
                    && sequence(&sync).is_some()
                {
                    echoes.push(sync);
                }
            }
            assert!(
                Instant::now() < deadline,
                "only {} of {count} echoes",
                echoes.len()
            );
            thread::sleep(Duration::from_millis(5));
        }
        echoes
    }
}
