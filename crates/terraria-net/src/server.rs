//! Minimal server loop primitives with connection and packet rate limits.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use thiserror::Error;

use crate::boss_summon::{BOSS_SUMMON, BossSummon, BossSummonError};
use crate::buff_sync::BuffSync;
use crate::chest_sync::{CHEST_SYNC, ChestSync, ChestSyncError};
use crate::consumable_use::{CONSUMABLE_USE, ConsumableUse, ConsumableUseError};
use crate::equip_sync::{EQUIP_SYNC, EquipSync, EquipSyncError};
use crate::event_status::{EVENT_NONE, EventStatus};
use crate::fishing_sync::{FISHING_SYNC, FishingSync, FishingSyncError};
use crate::frame::{Frame, FrameError, read_frame, write_frame};
use crate::handshake::{HandshakeError, ServerHandshake};
use crate::inventory_sync::{INVENTORY_SYNC, InventorySync, InventorySyncError};
use crate::item_sync::{ITEM_DROP, ITEM_PICKUP, ItemPickup, ItemSync, ItemSyncError};
use crate::npc_sync::{NPC_UPDATE, NpcSync, NpcSyncError};
use crate::player_hp::PlayerHp;
use crate::player_sync::{PlayerSync, PlayerSyncError, UPDATE_PLAYER};
use crate::projectile_sync::{PROJECTILE_SPAWN, ProjectileSpawn, ProjectileSyncError};
use crate::rate_limit::{RateLimitError, TokenBucket};
use crate::remote_equip::RemoteEquip;
use crate::session::{
    PlayerState, SessionMessageError, SessionRegistry, SessionRequest, SessionResponse,
};
use crate::shop_sync::{SHOP_SYNC, ShopSync, ShopSyncError};
use crate::tile_edit::{TILE_EDIT, TileEdit, TileEditError};
use crate::wire_toggle::{WIRE_TOGGLE, WireToggle, WireToggleError};

/// Upper bound on queued projectile spawns from clients.
const MAX_PENDING_PROJECTILES: usize = 1024;
/// Upper bound on queued pickup requests from clients.
const MAX_PENDING_PICKUPS: usize = 1024;
/// Upper bound on queued chest messages from clients.
const MAX_PENDING_CHESTS: usize = 1024;
/// Upper bound on queued shop messages from clients.
const MAX_PENDING_SHOPS: usize = 1024;
/// Upper bound on queued fishing messages from clients.
const MAX_PENDING_FISHING: usize = 1024;
/// Upper bound on queued tile edits from clients.
const MAX_PENDING_TILE_EDITS: usize = 4096;
/// Upper bound on queued inventory messages from clients.
const MAX_PENDING_INVENTORIES: usize = 256;
/// Upper bound on queued boss summons from clients.
const MAX_PENDING_SUMMONS: usize = 64;
/// Upper bound on queued consumable uses from clients.
const MAX_PENDING_CONSUMABLES: usize = 256;
/// Upper bound on queued equipment syncs from clients.
const MAX_PENDING_EQUIPS: usize = 256;
/// Upper bound on queued wire toggles from clients.
const MAX_PENDING_WIRE_TOGGLES: usize = 1024;

/// Limits for one server instance.
#[derive(Debug, Clone, Copy)]
pub struct ServerConfig {
    /// Sustained connection attempts per second.
    pub connection_rate: f64,
    /// Connection burst.
    pub connection_burst: f64,
    /// Packets per second per connection.
    pub packet_rate: f64,
    /// Packet burst per connection.
    pub packet_burst: f64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            connection_rate: 10.0,
            connection_burst: 20.0,
            packet_rate: 60.0,
            packet_burst: 120.0,
        }
    }
}

/// Parameters for the authoritative entity tick.
#[derive(Debug, Clone, Copy)]
pub struct SimulationConfig {
    /// NPC chase speed in world pixels per second.
    pub npc_speed: f32,
    /// Item gravity in pixels per second squared.
    pub item_gravity: f32,
    /// World width in pixels.
    pub world_width: f32,
    /// World height in pixels.
    pub world_height: f32,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            npc_speed: 60.0,
            item_gravity: 800.0,
            world_width: 4200.0 * 16.0,
            world_height: 1200.0 * 16.0,
        }
    }
}

/// Server loop failures.
#[derive(Debug, Error)]
pub enum ServerError {
    /// Socket I/O failed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// Rate-limit configuration is invalid.
    #[error(transparent)]
    RateLimit(#[from] RateLimitError),
    /// Frame decoding failed.
    #[error(transparent)]
    Frame(#[from] FrameError),
    /// Handshake messages were invalid.
    #[error(transparent)]
    Handshake(#[from] HandshakeError),
    /// The packet bucket is empty.
    #[error("packet rate limit exceeded")]
    RateLimited,
    /// The peer closed the connection.
    #[error("connection closed")]
    Closed,
    /// Session messages were invalid.
    #[error(transparent)]
    SessionMessage(#[from] SessionMessageError),
    /// Player sync was invalid.
    #[error(transparent)]
    PlayerSync(#[from] PlayerSyncError),
    /// NPC sync was invalid.
    #[error(transparent)]
    NpcSync(#[from] NpcSyncError),
    /// Item sync was invalid.
    #[error(transparent)]
    ItemSync(#[from] ItemSyncError),
    /// Projectile sync was invalid.
    #[error(transparent)]
    ProjectileSync(#[from] ProjectileSyncError),
    /// Chest sync was invalid.
    #[error(transparent)]
    ChestSync(#[from] ChestSyncError),
    /// Shop sync was invalid.
    #[error(transparent)]
    ShopSync(#[from] ShopSyncError),
    /// Fishing sync was invalid.
    #[error(transparent)]
    FishingSync(#[from] FishingSyncError),
    /// Tile edit was invalid.
    #[error(transparent)]
    TileEdit(#[from] TileEditError),
    /// Inventory sync was invalid.
    #[error(transparent)]
    InventorySync(#[from] InventorySyncError),
    /// Boss summon was invalid.
    #[error(transparent)]
    BossSummon(#[from] BossSummonError),
    /// Consumable use was invalid.
    #[error(transparent)]
    ConsumableUse(#[from] ConsumableUseError),
    /// Equipment sync was invalid.
    #[error(transparent)]
    EquipSync(#[from] EquipSyncError),
    /// Wire toggle was invalid.
    #[error(transparent)]
    WireToggle(#[from] WireToggleError),
    /// The shared session registry was poisoned.
    #[error("session registry lock poisoned")]
    SessionLock,
    /// No slot was free and no token matched.
    #[error("no session slot available")]
    SessionUnavailable,
}

/// Listening socket with a connection bucket and per-connection packet buckets.
pub struct Server {
    listener: TcpListener,
    connections: TokenBucket,
    config: ServerConfig,
}

impl Server {
    /// Binds `address` and creates the limiter.
    pub fn bind(address: &str, config: ServerConfig) -> Result<Self, ServerError> {
        let listener = TcpListener::bind(address)?;
        let connections = TokenBucket::new(config.connection_rate, config.connection_burst)?;
        Ok(Self {
            listener,
            connections,
            config,
        })
    }

    /// Actual listening address (useful with port 0).
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Advances the connection bucket by elapsed seconds.
    pub fn advance(&mut self, seconds: f32) {
        self.connections.advance(seconds);
    }

    /// Accepts one connection if the connection bucket allows it.
    ///
    /// A rejected connection is closed immediately and `Ok(None)` returned.
    pub fn accept(&mut self) -> Result<Option<(TcpStream, TokenBucket)>, ServerError> {
        let (stream, _) = self.listener.accept()?;
        if !self.connections.try_acquire(1.0) {
            drop(stream);
            return Ok(None);
        }
        stream.set_nodelay(true)?;
        let packets = TokenBucket::new(self.config.packet_rate, self.config.packet_burst)?;
        Ok(Some((stream, packets)))
    }

    /// Serves the version handshake for one accepted connection.
    ///
    /// Each read and write consumes one packet token.
    pub fn serve_handshake(
        stream: &mut TcpStream,
        packets: &mut TokenBucket,
        slot: u8,
        release: i32,
    ) -> Result<u8, ServerError> {
        if !packets.try_acquire(1.0) {
            return Err(ServerError::RateLimited);
        }
        let request = read_frame(stream)?.ok_or(ServerError::Closed)?;
        let mut handshake = ServerHandshake::new(slot, release);
        let response = handshake.handle(&request)?.ok_or(ServerError::Closed)?;
        if !packets.try_acquire(1.0) {
            return Err(ServerError::RateLimited);
        }
        write_frame(stream, &response)?;
        Ok(slot)
    }
}

/// Accept loop that assigns identity-token sessions to clients.
#[derive(Debug, Default)]
struct ServerEntities {
    npcs: BTreeMap<i16, NpcSync>,
    items: BTreeMap<i16, ItemSync>,
    player_hp: BTreeMap<u8, PlayerHp>,
    player_buffs: BTreeMap<u8, BuffSync>,
    players: BTreeMap<u8, Frame>,
    equipment: BTreeMap<u8, RemoteEquip>,
    event: Option<EventStatus>,
}

impl ServerEntities {
    fn apply_npc(&mut self, npc: NpcSync) {
        self.npcs.insert(npc.npc_id, npc);
    }

    fn apply_item(&mut self, item: ItemSync) {
        self.items.insert(item.item_id, item);
    }

    fn apply_player_hp(&mut self, hp: PlayerHp) {
        self.player_hp.insert(hp.slot, hp);
    }

    fn apply_buffs(&mut self, buffs: BuffSync) {
        self.player_buffs.insert(buffs.slot, buffs);
    }

    fn apply_event(&mut self, event: EventStatus) {
        self.event = (event.kind != EVENT_NONE).then_some(event);
    }

    fn apply_equipment(&mut self, equip: RemoteEquip) {
        if equip.is_empty() {
            self.equipment.remove(&equip.slot);
        } else {
            self.equipment.insert(equip.slot, equip);
        }
    }

    fn apply_player(&mut self, slot: u8, frame: Frame) {
        self.players.insert(slot, frame);
    }

    fn snapshot(&self) -> Vec<Frame> {
        self.npcs
            .values()
            .map(NpcSync::to_frame)
            .chain(self.items.values().map(ItemSync::to_frame))
            .chain(self.player_hp.values().map(PlayerHp::to_frame))
            .chain(self.player_buffs.values().map(BuffSync::to_frame))
            .chain(self.players.values().cloned())
            .chain(self.equipment.values().map(RemoteEquip::to_frame))
            .chain(self.event.map(|event| event.to_frame()))
            .collect()
    }

    fn tick(&mut self, dt: f32, targets: &[(f32, f32)], config: SimulationConfig) -> Vec<Frame> {
        let dt = dt.clamp(0.0, 0.25);
        let mut updates = Vec::with_capacity(self.npcs.len() + self.items.len());
        for npc in self.npcs.values_mut() {
            if let Some((target_x, target_y)) = nearest_target(npc.x, npc.y, targets) {
                let dx = target_x - npc.x;
                let dy = target_y - npc.y;
                let length = (dx * dx + dy * dy).sqrt().max(1.0);
                npc.vx = dx / length * config.npc_speed;
                npc.vy = dy / length * config.npc_speed;
                npc.x += npc.vx * dt;
                npc.y += npc.vy * dt;
            }
            updates.push(npc.to_frame());
        }
        for item in self.items.values_mut() {
            item.vy += config.item_gravity * dt;
            item.x += item.vx * dt;
            item.y += item.vy * dt;
            if item.y + 8.0 > config.world_height {
                item.y = config.world_height - 8.0;
                item.vy = 0.0;
                item.vx *= 0.8;
            }
            if item.x < 0.0 {
                item.x = 0.0;
                item.vx = -item.vx * 0.5;
            } else if item.x + 8.0 > config.world_width {
                item.x = config.world_width - 8.0;
                item.vx = -item.vx * 0.5;
            }
            updates.push(item.to_frame());
        }
        updates
    }
}

fn nearest_target(x: f32, y: f32, targets: &[(f32, f32)]) -> Option<(f32, f32)> {
    targets.iter().copied().min_by(|a, b| {
        let da = (a.0 - x).powi(2) + (a.1 - y).powi(2);
        let db = (b.0 - x).powi(2) + (b.1 - y).powi(2);
        da.total_cmp(&db)
    })
}

/// Accept loop that assigns identity-token sessions to clients.
pub struct SessionServer {
    server: Server,
    sessions: Arc<Mutex<SessionRegistry>>,
    broadcasts: Arc<Mutex<HashMap<u8, Sender<Frame>>>>,
    entities: Arc<Mutex<ServerEntities>>,
    initial_frames: Arc<Vec<Frame>>,
    pending_projectiles: Arc<Mutex<Vec<(u8, ProjectileSpawn)>>>,
    pending_pickups: Arc<Mutex<Vec<i16>>>,
    pending_chests: Arc<Mutex<Vec<(u8, ChestSync)>>>,
    pending_shops: Arc<Mutex<Vec<(u8, ShopSync)>>>,
    pending_fishing: Arc<Mutex<Vec<(u8, FishingSync)>>>,
    pending_tile_edits: Arc<Mutex<Vec<(u8, TileEdit)>>>,
    pending_inventories: Arc<Mutex<Vec<(u8, InventorySync)>>>,
    pending_summons: Arc<Mutex<Vec<(u8, BossSummon)>>>,
    pending_consumables: Arc<Mutex<Vec<(u8, ConsumableUse)>>>,
    pending_equips: Arc<Mutex<Vec<(u8, EquipSync)>>>,
    pending_wire_toggles: Arc<Mutex<Vec<(u8, WireToggle)>>>,
    simulation: SimulationConfig,
    release: i32,
}

impl SessionServer {
    /// Binds `address` and shares `sessions` across connection handlers.
    pub fn bind(
        address: &str,
        config: ServerConfig,
        sessions: SessionRegistry,
        release: i32,
    ) -> Result<Self, ServerError> {
        Ok(Self {
            server: Server::bind(address, config)?,
            sessions: Arc::new(Mutex::new(sessions)),
            broadcasts: Arc::new(Mutex::new(HashMap::new())),
            entities: Arc::new(Mutex::new(ServerEntities::default())),
            initial_frames: Arc::new(Vec::new()),
            pending_projectiles: Arc::new(Mutex::new(Vec::new())),
            pending_pickups: Arc::new(Mutex::new(Vec::new())),
            pending_chests: Arc::new(Mutex::new(Vec::new())),
            pending_shops: Arc::new(Mutex::new(Vec::new())),
            pending_fishing: Arc::new(Mutex::new(Vec::new())),
            pending_tile_edits: Arc::new(Mutex::new(Vec::new())),
            pending_inventories: Arc::new(Mutex::new(Vec::new())),
            pending_summons: Arc::new(Mutex::new(Vec::new())),
            pending_consumables: Arc::new(Mutex::new(Vec::new())),
            pending_equips: Arc::new(Mutex::new(Vec::new())),
            pending_wire_toggles: Arc::new(Mutex::new(Vec::new())),
            simulation: SimulationConfig::default(),
            release,
        })
    }

    /// Listening address.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.server.local_addr()
    }

    /// Shared session registry.
    #[must_use]
    pub fn sessions(&self) -> &Arc<Mutex<SessionRegistry>> {
        &self.sessions
    }

    /// Frames sent to every client right after its session is accepted.
    ///
    /// Used for the world snapshot (World Info and Tile Sections) so a client
    /// starts from the server's world before entity updates.
    pub fn set_initial_frames(&mut self, frames: Vec<Frame>) {
        self.initial_frames = Arc::new(frames);
    }

    /// Drains projectile spawns queued by connected clients, tagged with slot.
    ///
    /// The owning server applies them to its simulation.
    pub fn take_pending_projectiles(&mut self) -> Vec<(u8, ProjectileSpawn)> {
        self.pending_projectiles
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains pickup requests queued by connected clients.
    pub fn take_pending_pickups(&mut self) -> Vec<i16> {
        self.pending_pickups
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains chest messages queued by connected clients, tagged with slot.
    pub fn take_pending_chests(&mut self) -> Vec<(u8, ChestSync)> {
        self.pending_chests
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains shop messages queued by connected clients, tagged with slot.
    pub fn take_pending_shops(&mut self) -> Vec<(u8, ShopSync)> {
        self.pending_shops
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains fishing messages queued by connected clients, tagged with slot.
    pub fn take_pending_fishing(&mut self) -> Vec<(u8, FishingSync)> {
        self.pending_fishing
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains tile edits queued by connected clients, tagged with slot.
    pub fn take_pending_tile_edits(&mut self) -> Vec<(u8, TileEdit)> {
        self.pending_tile_edits
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains inventory messages queued by connected clients, tagged with slot.
    pub fn take_pending_inventories(&mut self) -> Vec<(u8, InventorySync)> {
        self.pending_inventories
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains boss summon requests queued by connected clients, tagged with slot.
    pub fn take_pending_summons(&mut self) -> Vec<(u8, BossSummon)> {
        self.pending_summons
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains consumable use requests queued by connected clients, tagged with slot.
    pub fn take_pending_consumables(&mut self) -> Vec<(u8, ConsumableUse)> {
        self.pending_consumables
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains equipment syncs queued by connected clients, tagged with slot.
    pub fn take_pending_equips(&mut self) -> Vec<(u8, EquipSync)> {
        self.pending_equips
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Drains wire toggles queued by connected clients, tagged with slot.
    pub fn take_pending_wire_toggles(&mut self) -> Vec<(u8, WireToggle)> {
        self.pending_wire_toggles
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }

    /// Sends one frame to every connected client except `slot`.
    pub fn broadcast_frame_except(&mut self, slot: u8, frame: &Frame) -> Result<(), ServerError> {
        let hub = self
            .broadcasts
            .lock()
            .map_err(|_| ServerError::SessionLock)?;
        for (&target, sender) in hub.iter() {
            if target != slot {
                let _ = sender.send(frame.clone());
            }
        }
        Ok(())
    }

    /// Sends one frame to one connected client.
    ///
    /// Returns `false` when the slot has no live writer.
    pub fn send_to(&mut self, slot: u8, frame: Frame) -> Result<bool, ServerError> {
        let hub = self
            .broadcasts
            .lock()
            .map_err(|_| ServerError::SessionLock)?;
        Ok(hub
            .get(&slot)
            .is_some_and(|sender| sender.send(frame).is_ok()))
    }

    /// Sends one frame to every connected client.
    pub fn broadcast_frame(&mut self, frame: &Frame) -> Result<(), ServerError> {
        broadcast_all(&self.broadcasts, frame)
    }

    /// Accepts one client and starts a handler thread.
    ///
    /// The handler performs the handshake, assigns or restores a session,
    /// then keeps consuming player-sync frames until the client disconnects.
    pub fn spawn_one(
        &mut self,
        now: f64,
    ) -> Result<Option<JoinHandle<Result<SessionResponse, ServerError>>>, ServerError> {
        let Some((stream, packets)) = self.server.accept()? else {
            return Ok(None);
        };
        let sessions = Arc::clone(&self.sessions);
        let broadcasts = Arc::clone(&self.broadcasts);
        let entities = Arc::clone(&self.entities);
        let initial_frames = Arc::clone(&self.initial_frames);
        let pending_projectiles = Arc::clone(&self.pending_projectiles);
        let pending_pickups = Arc::clone(&self.pending_pickups);
        let pending_chests = Arc::clone(&self.pending_chests);
        let pending_shops = Arc::clone(&self.pending_shops);
        let pending_fishing = Arc::clone(&self.pending_fishing);
        let pending_tile_edits = Arc::clone(&self.pending_tile_edits);
        let pending_inventories = Arc::clone(&self.pending_inventories);
        let pending_summons = Arc::clone(&self.pending_summons);
        let pending_consumables = Arc::clone(&self.pending_consumables);
        let pending_equips = Arc::clone(&self.pending_equips);
        let pending_wire_toggles = Arc::clone(&self.pending_wire_toggles);
        let release = self.release;
        Ok(Some(std::thread::spawn(move || {
            serve_session(
                stream,
                packets,
                SessionContext {
                    release,
                    sessions: &sessions,
                    broadcasts: &broadcasts,
                    entities: &entities,
                    initial_frames: &initial_frames,
                    pending_projectiles: &pending_projectiles,
                    pending_pickups: &pending_pickups,
                    pending_chests: &pending_chests,
                    pending_shops: &pending_shops,
                    pending_fishing: &pending_fishing,
                    pending_tile_edits: &pending_tile_edits,
                    pending_inventories: &pending_inventories,
                    pending_summons: &pending_summons,
                    pending_consumables: &pending_consumables,
                    pending_equips: &pending_equips,
                    pending_wire_toggles: &pending_wire_toggles,
                    now,
                },
            )
        })))
    }

    /// Stores and broadcasts one authoritative NPC snapshot.
    pub fn broadcast_npc(&mut self, npc: &NpcSync) -> Result<(), ServerError> {
        {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.apply_npc(npc.clone());
        }
        broadcast_all(&self.broadcasts, &npc.to_frame())
    }

    /// Stores and broadcasts one authoritative item snapshot.
    pub fn broadcast_item(&mut self, item: &ItemSync) -> Result<(), ServerError> {
        {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.apply_item(*item);
        }
        broadcast_all(&self.broadcasts, &item.to_frame())
    }

    /// Stores and broadcasts one authoritative player HP update.
    pub fn broadcast_player_hp(&mut self, hp: &PlayerHp) -> Result<(), ServerError> {
        {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.apply_player_hp(*hp);
        }
        broadcast_all(&self.broadcasts, &hp.to_frame())
    }

    /// Stores and broadcasts one authoritative player buff list.
    pub fn broadcast_buffs(&mut self, buffs: &BuffSync) -> Result<(), ServerError> {
        {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.apply_buffs(buffs.clone());
        }
        broadcast_all(&self.broadcasts, &buffs.to_frame())
    }

    /// Stores and broadcasts one player's equipment to everyone.
    pub fn broadcast_remote_equip(&mut self, equip: &RemoteEquip) -> Result<(), ServerError> {
        {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.apply_equipment(*equip);
        }
        broadcast_all(&self.broadcasts, &equip.to_frame())
    }

    /// Stores and broadcasts the current world event.
    pub fn broadcast_event(&mut self, event: &EventStatus) -> Result<(), ServerError> {
        {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.apply_event(*event);
        }
        broadcast_all(&self.broadcasts, &event.to_frame())
    }

    /// Stores and broadcasts one authoritative player snapshot.
    pub fn broadcast_player(&mut self, player: &PlayerSync) -> Result<(), ServerError> {
        let frame = player.to_frame()?;
        {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.apply_player(player.slot, frame.clone());
        }
        broadcast_all(&self.broadcasts, &frame)
    }

    /// Advances the authoritative NPC/item simulation and broadcasts changes.
    ///
    /// Returns the number of frames sent.
    pub fn tick(&mut self, dt: f32) -> Result<usize, ServerError> {
        let targets = {
            let sessions = self.sessions.lock().map_err(|_| ServerError::SessionLock)?;
            sessions.player_positions()
        };
        let updates = {
            let mut entities = self.entities.lock().map_err(|_| ServerError::SessionLock)?;
            entities.tick(dt, &targets, self.simulation)
        };
        let count = updates.len();
        for frame in updates {
            broadcast_all(&self.broadcasts, &frame)?;
        }
        Ok(count)
    }
}

#[derive(Clone, Copy)]
struct SessionContext<'a> {
    release: i32,
    sessions: &'a Arc<Mutex<SessionRegistry>>,
    broadcasts: &'a Arc<Mutex<HashMap<u8, Sender<Frame>>>>,
    entities: &'a Arc<Mutex<ServerEntities>>,
    initial_frames: &'a Arc<Vec<Frame>>,
    pending_projectiles: &'a Arc<Mutex<Vec<(u8, ProjectileSpawn)>>>,
    pending_pickups: &'a Arc<Mutex<Vec<i16>>>,
    pending_chests: &'a Arc<Mutex<Vec<(u8, ChestSync)>>>,
    pending_shops: &'a Arc<Mutex<Vec<(u8, ShopSync)>>>,
    pending_fishing: &'a Arc<Mutex<Vec<(u8, FishingSync)>>>,
    pending_tile_edits: &'a Arc<Mutex<Vec<(u8, TileEdit)>>>,
    pending_inventories: &'a Arc<Mutex<Vec<(u8, InventorySync)>>>,
    pending_summons: &'a Arc<Mutex<Vec<(u8, BossSummon)>>>,
    pending_consumables: &'a Arc<Mutex<Vec<(u8, ConsumableUse)>>>,
    pending_equips: &'a Arc<Mutex<Vec<(u8, EquipSync)>>>,
    pending_wire_toggles: &'a Arc<Mutex<Vec<(u8, WireToggle)>>>,
    now: f64,
}

fn serve_session(
    mut stream: TcpStream,
    mut packets: TokenBucket,
    context: SessionContext<'_>,
) -> Result<SessionResponse, ServerError> {
    let SessionContext {
        release,
        sessions,
        broadcasts,
        entities,
        initial_frames,
        pending_projectiles,
        pending_pickups,
        pending_chests,
        pending_shops,
        pending_fishing,
        pending_tile_edits,
        pending_inventories,
        pending_summons,
        pending_consumables,
        pending_equips,
        pending_wire_toggles,
        now,
    } = context;
    let (slot, response) = accept_session(&mut stream, &mut packets, sessions, release, now)?;

    let snapshot = {
        let entities = entities.lock().map_err(|_| ServerError::SessionLock)?;
        entities.snapshot()
    };
    let (sender, receiver) = mpsc::channel();
    {
        let mut hub = broadcasts.lock().map_err(|_| ServerError::SessionLock)?;
        hub.insert(slot, sender.clone());
    }
    if let Err(err) = write_frame(&mut stream, &response.to_frame()) {
        let mut hub = broadcasts.lock().map_err(|_| ServerError::SessionLock)?;
        hub.remove(&slot);
        let mut registry = sessions.lock().map_err(|_| ServerError::SessionLock)?;
        registry.disconnect(slot, now);
        return Err(err.into());
    }
    let write_stream = match stream.try_clone() {
        Ok(stream) => stream,
        Err(err) => {
            let mut hub = broadcasts.lock().map_err(|_| ServerError::SessionLock)?;
            hub.remove(&slot);
            let mut registry = sessions.lock().map_err(|_| ServerError::SessionLock)?;
            registry.disconnect(slot, now);
            return Err(err.into());
        }
    };
    let writer = std::thread::spawn(move || {
        let mut write_stream = write_stream;
        while let Ok(frame) = receiver.recv() {
            if write_frame(&mut write_stream, &frame).is_err() {
                break;
            }
        }
    });
    for frame in initial_frames.iter() {
        let _ = sender.send(frame.clone());
    }
    for frame in snapshot {
        let _ = sender.send(frame);
    }
    drop(sender);

    let loop_result = session_loop(
        &mut stream,
        sessions,
        broadcasts,
        entities,
        ClientQueues {
            projectiles: pending_projectiles,
            pickups: pending_pickups,
            chests: pending_chests,
            shops: pending_shops,
            fishing: pending_fishing,
            tile_edits: pending_tile_edits,
            inventories: pending_inventories,
            summons: pending_summons,
            consumables: pending_consumables,
            equips: pending_equips,
            wire_toggles: pending_wire_toggles,
        },
        slot,
    );
    {
        let mut hub = broadcasts.lock().map_err(|_| ServerError::SessionLock)?;
        hub.remove(&slot);
    }
    let _ = writer.join();
    let mut registry = sessions.lock().map_err(|_| ServerError::SessionLock)?;
    registry.disconnect(slot, now);
    drop(registry);
    loop_result?;
    Ok(response)
}

/// Handshakes one connection and assigns or restores its session.
fn accept_session(
    stream: &mut TcpStream,
    packets: &mut TokenBucket,
    sessions: &Arc<Mutex<SessionRegistry>>,
    release: i32,
    now: f64,
) -> Result<(u8, SessionResponse), ServerError> {
    Server::serve_handshake(stream, packets, 0, release)?;
    let request = read_frame(stream)?.ok_or(ServerError::Closed)?;
    let request = SessionRequest::parse(&request)?;
    let connected = {
        let mut registry = sessions.lock().map_err(|_| ServerError::SessionLock)?;
        match request.token {
            Some(token) => registry.reconnect(token, now),
            None => registry.connect(now),
        }
        .ok_or(ServerError::SessionUnavailable)?
    };
    Ok((
        connected.slot,
        SessionResponse {
            slot: connected.slot,
            token: connected.token,
            reconnected: connected.reconnected,
        },
    ))
}

/// Queues filled by session threads and drained by the owning server.
#[derive(Clone, Copy)]
struct ClientQueues<'a> {
    projectiles: &'a Arc<Mutex<Vec<(u8, ProjectileSpawn)>>>,
    pickups: &'a Arc<Mutex<Vec<i16>>>,
    chests: &'a Arc<Mutex<Vec<(u8, ChestSync)>>>,
    shops: &'a Arc<Mutex<Vec<(u8, ShopSync)>>>,
    fishing: &'a Arc<Mutex<Vec<(u8, FishingSync)>>>,
    tile_edits: &'a Arc<Mutex<Vec<(u8, TileEdit)>>>,
    inventories: &'a Arc<Mutex<Vec<(u8, InventorySync)>>>,
    summons: &'a Arc<Mutex<Vec<(u8, BossSummon)>>>,
    consumables: &'a Arc<Mutex<Vec<(u8, ConsumableUse)>>>,
    equips: &'a Arc<Mutex<Vec<(u8, EquipSync)>>>,
    wire_toggles: &'a Arc<Mutex<Vec<(u8, WireToggle)>>>,
}

fn session_loop(
    stream: &mut TcpStream,
    sessions: &Arc<Mutex<SessionRegistry>>,
    broadcasts: &Arc<Mutex<HashMap<u8, Sender<Frame>>>>,
    entities: &Arc<Mutex<ServerEntities>>,
    queues: ClientQueues<'_>,
    slot: u8,
) -> Result<(), ServerError> {
    loop {
        let frame = match read_frame(stream) {
            Ok(Some(frame)) => frame,
            Ok(None) => return Ok(()),
            Err(FrameError::Io(err)) if is_disconnect(&err) => return Ok(()),
            Err(err) => return Err(err.into()),
        };
        match frame.id {
            UPDATE_PLAYER => {
                let sync = PlayerSync::parse(&frame)?;
                let mut registry = sessions.lock().map_err(|_| ServerError::SessionLock)?;
                let life = registry.player(slot).map_or(100, |player| player.life);
                registry.set_player(
                    slot,
                    PlayerState {
                        name: format!("Player{slot}"),
                        x: sync.x,
                        y: sync.y,
                        life,
                        sequence: crate::player_sync::sequence(&sync).unwrap_or(0),
                        control: sync.control,
                    },
                );
            }
            NPC_UPDATE => {
                let npc = NpcSync::parse(&frame)?;
                {
                    let mut entities = entities.lock().map_err(|_| ServerError::SessionLock)?;
                    entities.apply_npc(npc);
                }
                broadcast(broadcasts, slot, &frame)?;
            }
            ITEM_DROP => {
                let item = ItemSync::parse(&frame)?;
                {
                    let mut entities = entities.lock().map_err(|_| ServerError::SessionLock)?;
                    entities.apply_item(item);
                }
                broadcast(broadcasts, slot, &frame)?;
            }
            PROJECTILE_SPAWN => {
                let spawn = ProjectileSpawn::parse(&frame)?;
                enqueue(queues.projectiles, MAX_PENDING_PROJECTILES, slot, spawn)?;
            }
            ITEM_PICKUP => {
                let pickup = ItemPickup::parse(&frame)?;
                let mut queue = queues
                    .pickups
                    .lock()
                    .map_err(|_| ServerError::SessionLock)?;
                if queue.len() < MAX_PENDING_PICKUPS {
                    queue.push(pickup.item_id);
                }
            }
            CHEST_SYNC => {
                let sync = ChestSync::parse(&frame)?;
                enqueue(queues.chests, MAX_PENDING_CHESTS, slot, sync)?;
            }
            SHOP_SYNC => {
                let sync = ShopSync::parse(&frame)?;
                enqueue(queues.shops, MAX_PENDING_SHOPS, slot, sync)?;
            }
            FISHING_SYNC => {
                let sync = FishingSync::parse(&frame)?;
                enqueue(queues.fishing, MAX_PENDING_FISHING, slot, sync)?;
            }
            TILE_EDIT => {
                let edit = TileEdit::parse(&frame)?;
                enqueue(queues.tile_edits, MAX_PENDING_TILE_EDITS, slot, edit)?;
            }
            INVENTORY_SYNC => {
                let sync = InventorySync::parse(&frame)?;
                enqueue(queues.inventories, MAX_PENDING_INVENTORIES, slot, sync)?;
            }
            BOSS_SUMMON => {
                let summon = BossSummon::parse(&frame)?;
                enqueue(queues.summons, MAX_PENDING_SUMMONS, slot, summon)?;
            }
            CONSUMABLE_USE => {
                let request = ConsumableUse::parse(&frame)?;
                enqueue(queues.consumables, MAX_PENDING_CONSUMABLES, slot, request)?;
            }
            EQUIP_SYNC => {
                let sync = EquipSync::parse(&frame)?;
                enqueue(queues.equips, MAX_PENDING_EQUIPS, slot, sync)?;
            }
            WIRE_TOGGLE => {
                let toggle = WireToggle::parse(&frame)?;
                enqueue(queues.wire_toggles, MAX_PENDING_WIRE_TOGGLES, slot, toggle)?;
            }
            _ => {}
        }
    }
}

/// Pushes a client request onto a bounded queue.
fn enqueue<T>(
    queue: &Arc<Mutex<Vec<(u8, T)>>>,
    limit: usize,
    slot: u8,
    value: T,
) -> Result<(), ServerError> {
    let mut queue = queue.lock().map_err(|_| ServerError::SessionLock)?;
    if queue.len() < limit {
        queue.push((slot, value));
    }
    Ok(())
}

/// Whether an I/O error just means the peer went away.
fn is_disconnect(err: &std::io::Error) -> bool {
    matches!(
        err.kind(),
        std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::BrokenPipe
            | std::io::ErrorKind::NotConnected
    )
}

fn broadcast(
    broadcasts: &Arc<Mutex<HashMap<u8, Sender<Frame>>>>,
    from: u8,
    frame: &Frame,
) -> Result<(), ServerError> {
    let mut hub = broadcasts.lock().map_err(|_| ServerError::SessionLock)?;
    hub.retain(|slot, sender| *slot == from || sender.send(frame.clone()).is_ok());
    Ok(())
}

fn broadcast_all(
    broadcasts: &Arc<Mutex<HashMap<u8, Sender<Frame>>>>,
    frame: &Frame,
) -> Result<(), ServerError> {
    let mut hub = broadcasts.lock().map_err(|_| ServerError::SessionLock)?;
    hub.retain(|_, sender| sender.send(frame.clone()).is_ok());
    Ok(())
}
