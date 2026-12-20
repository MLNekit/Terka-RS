//! Multiplayer session for the client.
//!
//! Wraps [`NetClient`] into a pollable session and provides the pure helpers
//! that merge authoritative server state into local entities.

use std::sync::mpsc::Receiver;

use terraria_entities::drop::ItemDrop;
use terraria_entities::item::ItemStack;
use terraria_entities::npc::Npc;
use terraria_entities::player::Player;
use terraria_net::client::{ClientError, NetClient, NetSender, ServerMessage};
use terraria_net::item_sync::ItemSync;
use terraria_net::npc_sync::NpcSync;
use terraria_net::player_hp::PlayerHp;
use terraria_net::player_sync::PlayerSync;
use terraria_net::tile_section::TileSection;
use terraria_world::chest::Chest;
use terraria_world::world::World;

/// Upper bound on NPCs spawned from the network.
const MAX_REMOTE_NPCS: usize = 200;

/// Release number used in the network handshake.
pub const RELEASE: i32 = 329;

/// A live connection to a server.
#[derive(Debug)]
pub struct Multiplayer {
    sender: NetSender,
    receiver: Receiver<ServerMessage>,
}

impl Multiplayer {
    /// Connects to `address` and starts the background reader.
    pub fn connect(address: &str, release: i32) -> Result<Self, ClientError> {
        let client = NetClient::connect(address, release)?;
        let (sender, receiver) = client.into_split()?;
        Ok(Self { sender, receiver })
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
/// NPCs are identified by the server's slot id, so repeated snapshots update
/// the same entity instead of spawning duplicates. Unknown NPC types become
/// generic NPCs and the list is capped.
pub fn apply_npc_sync(npcs: &mut Vec<Npc>, sync: &NpcSync) {
    let identity = u16::try_from(sync.npc_id).unwrap_or(0);
    if let Some(npc) = npcs.iter_mut().find(|npc| npc.id() == identity) {
        npc.set_position(sync.x, sync.y);
        npc.set_velocity(sync.vx, sync.vy);
        return;
    }
    if npcs.len() >= MAX_REMOTE_NPCS {
        return;
    }
    let mut npc = npc_for_type(sync.net_id, identity);
    npc.set_position(sync.x, sync.y);
    npc.set_velocity(sync.vx, sync.vy);
    npcs.push(npc);
}

fn npc_for_type(net_id: i16, identity: u16) -> Npc {
    match net_id {
        2 => Npc::slime(identity, 0.0, 0.0),
        3 => Npc::demon_eye(identity, 0.0, 0.0),
        4 => Npc::eye_of_cthulhu(identity, 0.0, 0.0),
        5 => Npc::king_slime(identity, 0.0, 0.0),
        6 => Npc::queen_bee(identity, 0.0, 0.0),
        7 => Npc::cave_bat(identity, 0.0, 0.0),
        9 => Npc::zombie(identity, 0.0, 0.0),
        _ => Npc::new(identity, 0.0, 0.0, 20.0, 20.0, 30, 8),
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
    fn unknown_npc_type_becomes_generic() {
        let mut npcs = Vec::new();
        apply_npc_sync(&mut npcs, &NpcSync::new(4, 999, 1.0, 2.0));
        assert_eq!(npcs.len(), 1);
        assert_eq!(npcs[0].id(), 4);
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
}
