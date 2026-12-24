//! Client-side TCP connection to a [`crate::server::SessionServer`].
//!
//! The connection performs the version handshake, requests a session slot and
//! then exchanges game messages. [`NetClient::into_split`] moves reading to a
//! background thread so a game loop can poll messages without blocking.

use std::io;
use std::net::{Shutdown, TcpStream};
use std::sync::mpsc::{self, Receiver};

use thiserror::Error;

use crate::boss_summon::BossSummon;
use crate::buff_sync::{BUFF_SYNC, BuffSync, BuffSyncError};
use crate::chest_sync::{CHEST_SYNC, ChestSync, ChestSyncError};
use crate::consumable_use::ConsumableUse;
use crate::equip_sync::EquipSync;
use crate::event_status::{EVENT_STATUS, EventStatus, EventStatusError};
use crate::fishing_sync::{FISHING_SYNC, FishingSync, FishingSyncError};
use crate::frame::{Frame, FrameError, read_frame, write_frame};
use crate::handshake::HandshakeError;
use crate::inventory_sync::{INVENTORY_SYNC, InventorySync, InventorySyncError};
use crate::item_sync::{ITEM_DROP, ItemPickup, ItemSync, ItemSyncError};
use crate::npc_sync::{NPC_UPDATE, NpcSync, NpcSyncError};
use crate::player_hp::{PLAYER_HP, PlayerHp, PlayerHpError};
use crate::player_sync::{PlayerSync, PlayerSyncError, UPDATE_PLAYER};
use crate::projectile_sync::{
    PROJECTILE_REMOVE, PROJECTILE_SPAWN, ProjectileRemove, ProjectileSpawn, ProjectileSyncError,
};
use crate::remote_equip::{REMOTE_EQUIP, RemoteEquip, RemoteEquipError};
use crate::session::{SessionMessageError, SessionRequest, SessionResponse};
use crate::shop_sync::{SHOP_SYNC, ShopSync, ShopSyncError};
use crate::tcp::{TcpError, client_handshake};
use crate::tile_edit::{TILE_EDIT, TileEdit, TileEditError};
use crate::tile_frames::{TILE_FRAMES, TileFrames, TileFramesError};
use crate::tile_section::{TILE_SECTION, TileSection, TileSectionError};
use crate::time_sync::{TIME_SYNC, TimeSync, TimeSyncError};
use crate::wire_toggle::WireToggle;
use crate::world_info::{WORLD_INFO, WorldInfo, WorldInfoError};

/// Client connection failures.
#[derive(Debug, Error)]
pub enum ClientError {
    /// Socket I/O failed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// Frame decoding failed.
    #[error(transparent)]
    Frame(#[from] FrameError),
    /// The handshake was invalid.
    #[error(transparent)]
    Handshake(#[from] HandshakeError),
    /// The transport handshake failed.
    #[error(transparent)]
    Tcp(#[from] TcpError),
    /// Session messages were invalid.
    #[error(transparent)]
    Session(#[from] SessionMessageError),
    /// Player sync was invalid.
    #[error(transparent)]
    PlayerSync(#[from] PlayerSyncError),
    /// NPC sync was invalid.
    #[error(transparent)]
    NpcSync(#[from] NpcSyncError),
    /// Item sync was invalid.
    #[error(transparent)]
    ItemSync(#[from] ItemSyncError),
    /// Player health was invalid.
    #[error(transparent)]
    PlayerHp(#[from] PlayerHpError),
    /// Buff sync was invalid.
    #[error(transparent)]
    BuffSync(#[from] BuffSyncError),
    /// Event status was invalid.
    #[error(transparent)]
    EventStatus(#[from] EventStatusError),
    /// Remote equipment was invalid.
    #[error(transparent)]
    RemoteEquip(#[from] RemoteEquipError),
    /// World info was invalid.
    #[error(transparent)]
    WorldInfo(#[from] WorldInfoError),
    /// A tile section was invalid.
    #[error(transparent)]
    TileSection(#[from] TileSectionError),
    /// The frame-important bitset was invalid.
    #[error(transparent)]
    TileFrames(#[from] TileFramesError),
    /// World time was invalid.
    #[error(transparent)]
    TimeSync(#[from] TimeSyncError),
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
    /// Projectile sync was invalid.
    #[error(transparent)]
    ProjectileSync(#[from] ProjectileSyncError),
    /// Inventory sync was invalid.
    #[error(transparent)]
    InventorySync(#[from] InventorySyncError),
    /// The peer closed the connection.
    #[error("connection closed")]
    Closed,
}

/// One message received from the server.
#[derive(Debug, Clone, PartialEq)]
pub enum ServerMessage {
    /// World metadata.
    WorldInfo(WorldInfo),
    /// A region of world tiles.
    TileSection(TileSection),
    /// Chest contents or request reply.
    Chest(ChestSync),
    /// Shop rows or a shop reply.
    Shop(ShopSync),
    /// Fishing cast, reel or bobber event.
    Fishing(FishingSync),
    /// A tile edited by another client.
    TileEdit(TileEdit),
    /// A projectile spawned by another client.
    Projectile(ProjectileSpawn),
    /// A projectile removed by the server.
    ProjectileRemove(ProjectileRemove),
    /// Authoritative inventory of one player.
    Inventory(InventorySync),
    /// World time.
    Time(TimeSync),
    /// Authoritative NPC state.
    Npc(NpcSync),
    /// Authoritative item drop.
    Item(ItemSync),
    /// Player health.
    PlayerHp(PlayerHp),
    /// Authoritative player buffs.
    Buffs(BuffSync),
    /// Current world event.
    Event(EventStatus),
    /// Another player's equipment.
    RemoteEquip(RemoteEquip),
    /// Player position/state.
    Player(PlayerSync),
    /// A message this client does not model yet.
    Other(Frame),
}

impl ServerMessage {
    /// Decodes a frame into a message.
    ///
    /// Tile sections are parsed with an empty frame-important bitset matching
    /// servers that send frames without block framing data. Use
    /// [`ServerMessage::parse_with_frame_important`] when the bitset is known.
    pub fn parse(frame: Frame) -> Result<Self, ClientError> {
        Self::parse_with_frame_important(frame, &[])
    }

    /// Decodes a frame using the world's frame-important bitset.
    pub fn parse_with_frame_important(
        frame: Frame,
        frame_important: &[u8],
    ) -> Result<Self, ClientError> {
        Ok(match frame.id {
            WORLD_INFO => Self::WorldInfo(WorldInfo::parse(&frame)?),
            TILE_SECTION => Self::TileSection(TileSection::parse(&frame, frame_important)?),
            CHEST_SYNC => Self::Chest(ChestSync::parse(&frame)?),
            SHOP_SYNC => Self::Shop(ShopSync::parse(&frame)?),
            FISHING_SYNC => Self::Fishing(FishingSync::parse(&frame)?),
            TILE_EDIT => Self::TileEdit(TileEdit::parse(&frame)?),
            PROJECTILE_SPAWN => Self::Projectile(ProjectileSpawn::parse(&frame)?),
            PROJECTILE_REMOVE => Self::ProjectileRemove(ProjectileRemove::parse(&frame)?),
            INVENTORY_SYNC => Self::Inventory(InventorySync::parse(&frame)?),
            TIME_SYNC => Self::Time(TimeSync::parse(&frame)?),
            NPC_UPDATE => Self::Npc(NpcSync::parse(&frame)?),
            ITEM_DROP => Self::Item(ItemSync::parse(&frame)?),
            PLAYER_HP => Self::PlayerHp(PlayerHp::parse(&frame)?),
            BUFF_SYNC => Self::Buffs(BuffSync::parse(&frame)?),
            EVENT_STATUS => Self::Event(EventStatus::parse(&frame)?),
            REMOTE_EQUIP => Self::RemoteEquip(RemoteEquip::parse(&frame)?),
            UPDATE_PLAYER => Self::Player(PlayerSync::parse(&frame)?),
            _ => Self::Other(frame),
        })
    }
}

/// Handshake plus session negotiation over one TCP stream.
#[derive(Debug)]
pub struct NetClient {
    stream: TcpStream,
    session: SessionResponse,
    frame_important: Vec<u8>,
}

impl NetClient {
    /// Connects to `address` and requests a fresh session.
    pub fn connect(address: &str, release: i32) -> Result<Self, ClientError> {
        Self::connect_with_token(address, release, None)
    }

    /// Connects to `address`, asking to restore `token` when given.
    pub fn connect_with_token(
        address: &str,
        release: i32,
        token: Option<u64>,
    ) -> Result<Self, ClientError> {
        let mut stream = TcpStream::connect(address)?;
        stream.set_nodelay(true)?;
        client_handshake(&mut stream, release)?;
        write_frame(&mut stream, &SessionRequest { token }.to_frame())?;
        let response = read_frame(&mut stream)?.ok_or(ClientError::Closed)?;
        let session = SessionResponse::parse(&response)?;
        Ok(Self {
            stream,
            session,
            frame_important: Vec::new(),
        })
    }

    /// Negotiated session.
    #[must_use]
    pub fn session(&self) -> SessionResponse {
        self.session
    }

    /// Assigned player slot.
    #[must_use]
    pub fn slot(&self) -> u8 {
        self.session.slot
    }

    /// Reconnect token for this session.
    #[must_use]
    pub fn token(&self) -> u64 {
        self.session.token
    }

    /// Blocks until the next server message, or `None` at end of stream.
    ///
    /// Frame-important bitsets are consumed internally and applied to later
    /// tile sections.
    pub fn recv(&mut self) -> Result<Option<ServerMessage>, ClientError> {
        loop {
            let Some(frame) = read_frame(&mut self.stream)? else {
                return Ok(None);
            };
            if frame.id == TILE_FRAMES {
                self.frame_important = TileFrames::parse(&frame)?.tiles;
                continue;
            }
            return Ok(Some(ServerMessage::parse_with_frame_important(
                frame,
                &self.frame_important,
            )?));
        }
    }

    /// Sends the local player's state.
    pub fn send_player(&mut self, sync: &PlayerSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame()?)?;
        Ok(())
    }

    /// Sends an NPC update.
    pub fn send_npc(&mut self, sync: &NpcSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame())?;
        Ok(())
    }

    /// Sends an item drop.
    pub fn send_item(&mut self, sync: &ItemSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame())?;
        Ok(())
    }

    /// Sends a projectile spawn.
    pub fn send_projectile(&mut self, spawn: &ProjectileSpawn) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &spawn.to_frame())?;
        Ok(())
    }

    /// Sends a chest request or contents update.
    pub fn send_chest(&mut self, chest: &ChestSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &chest.to_frame()?)?;
        Ok(())
    }

    /// Sends a shop request, purchase or close.
    pub fn send_shop(&mut self, shop: &ShopSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &shop.to_frame()?)?;
        Ok(())
    }

    /// Sends a fishing cast, reel or event.
    pub fn send_fishing(&mut self, fishing: &FishingSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &fishing.to_frame()?)?;
        Ok(())
    }

    /// Sends one tile edit.
    pub fn send_tile_edit(&mut self, edit: &TileEdit) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &edit.to_frame())?;
        Ok(())
    }

    /// Sends the local inventory.
    pub fn send_inventory(&mut self, inventory: &InventorySync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &inventory.to_frame()?)?;
        Ok(())
    }

    /// Requests a boss summon.
    pub fn send_summon(&mut self, summon: &BossSummon) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &summon.to_frame())?;
        Ok(())
    }

    /// Requests use of one consumable item.
    pub fn send_consumable(&mut self, request: &ConsumableUse) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &request.to_frame())?;
        Ok(())
    }

    /// Sends the currently equipped armor.
    pub fn send_equip(&mut self, sync: &EquipSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame())?;
        Ok(())
    }

    /// Requests a wire toggle at a tile.
    pub fn send_wire_toggle(&mut self, toggle: &WireToggle) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &toggle.to_frame())?;
        Ok(())
    }

    /// Splits into a writer and a background reader channel.
    ///
    /// The reader thread ends when the server closes the connection or the
    /// receiver is dropped.
    pub fn into_split(self) -> Result<(NetSender, Receiver<ServerMessage>), ClientError> {
        let mut read_stream = self.stream.try_clone()?;
        let mut frame_important = self.frame_important;
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok(Some(frame)) = read_frame(&mut read_stream) {
                if frame.id == TILE_FRAMES {
                    match TileFrames::parse(&frame) {
                        Ok(frames) => {
                            frame_important = frames.tiles;
                            continue;
                        }
                        Err(_) => break,
                    }
                }
                let Ok(message) =
                    ServerMessage::parse_with_frame_important(frame, &frame_important)
                else {
                    break;
                };
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        Ok((
            NetSender {
                stream: self.stream,
                session: self.session,
            },
            receiver,
        ))
    }
}

/// Write half of a split client connection.
#[derive(Debug)]
pub struct NetSender {
    stream: TcpStream,
    session: SessionResponse,
}

impl NetSender {
    /// Negotiated session.
    #[must_use]
    pub fn session(&self) -> SessionResponse {
        self.session
    }

    /// Assigned player slot.
    #[must_use]
    pub fn slot(&self) -> u8 {
        self.session.slot
    }

    /// Reconnect token for this session.
    #[must_use]
    pub fn token(&self) -> u64 {
        self.session.token
    }

    /// Sends the local player's state.
    pub fn send_player(&mut self, sync: &PlayerSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame()?)?;
        Ok(())
    }

    /// Sends an NPC update.
    pub fn send_npc(&mut self, sync: &NpcSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame())?;
        Ok(())
    }

    /// Sends an item drop.
    pub fn send_item(&mut self, sync: &ItemSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame())?;
        Ok(())
    }

    /// Sends a projectile spawn.
    pub fn send_projectile(&mut self, spawn: &ProjectileSpawn) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &spawn.to_frame())?;
        Ok(())
    }

    /// Sends a pickup request.
    pub fn send_pickup(&mut self, pickup: &ItemPickup) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &pickup.to_frame())?;
        Ok(())
    }

    /// Sends a chest request or contents update.
    pub fn send_chest(&mut self, chest: &ChestSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &chest.to_frame()?)?;
        Ok(())
    }

    /// Sends a shop request, purchase or close.
    pub fn send_shop(&mut self, shop: &ShopSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &shop.to_frame()?)?;
        Ok(())
    }

    /// Sends a fishing cast, reel or event.
    pub fn send_fishing(&mut self, fishing: &FishingSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &fishing.to_frame()?)?;
        Ok(())
    }

    /// Sends one tile edit.
    pub fn send_tile_edit(&mut self, edit: &TileEdit) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &edit.to_frame())?;
        Ok(())
    }

    /// Sends the local inventory.
    pub fn send_inventory(&mut self, inventory: &InventorySync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &inventory.to_frame()?)?;
        Ok(())
    }

    /// Requests a boss summon.
    pub fn send_summon(&mut self, summon: &BossSummon) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &summon.to_frame())?;
        Ok(())
    }

    /// Requests use of one consumable item.
    pub fn send_consumable(&mut self, request: &ConsumableUse) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &request.to_frame())?;
        Ok(())
    }

    /// Sends the currently equipped armor.
    pub fn send_equip(&mut self, sync: &EquipSync) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &sync.to_frame())?;
        Ok(())
    }

    /// Requests a wire toggle at a tile.
    pub fn send_wire_toggle(&mut self, toggle: &WireToggle) -> Result<(), ClientError> {
        write_frame(&mut self.stream, &toggle.to_frame())?;
        Ok(())
    }

    /// Closes the write half.
    ///
    /// The server closes the connection in response to the EOF, and the
    /// background reader drains the remaining frames until it does.
    pub fn shutdown(self) -> io::Result<()> {
        self.stream.shutdown(Shutdown::Write)
    }
}
