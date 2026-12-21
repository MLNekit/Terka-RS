//! TCP: a tile edit from one client is applied and forwarded to the others.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::{LiquidKind, Tile};
use terraria_entities::collision::TileRegistry;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_net::tile_edit::TileEdit;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const RELEASE: i32 = 329;
const DT: f32 = 1.0 / 60.0;

fn server() -> GameServer {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            5,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    GameServer::bind(
        "127.0.0.1:0",
        ServerConfig {
            connection_rate: 100.0,
            connection_burst: 100.0,
            packet_rate: 100.0,
            packet_burst: 100.0,
        },
        SessionRegistry::new(4, 5.0),
        RELEASE,
        GameState::new(world, TileRegistry::new(true)),
    )
    .unwrap()
}

#[test]
fn a_tile_edit_is_applied_and_forwarded() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();

    let client_a = thread::spawn({
        let address = address.clone();
        move || NetClient::connect(&address, RELEASE).unwrap()
    });
    let handle_a = server.spawn_one(0.0).unwrap().unwrap();
    let client_a = client_a.join().unwrap();

    let client_b = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle_b = server.spawn_one(0.0).unwrap().unwrap();
    let client_b = client_b.join().unwrap();

    let (mut sender_a, _receiver_a) = client_a.into_split().unwrap();
    let (sender_b, receiver_b) = client_b.into_split().unwrap();

    let edit = TileEdit {
        x: 4,
        y: 5,
        active: true,
        block: 2,
        wall: 0,
        liquid: 0,
        liquid_kind: LiquidKind::None,
        wire: 1,
        frame_x: 0,
        frame_y: 0,
    };
    sender_a.send_tile_edit(&edit).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let received = loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::TileEdit(received)) =
            receiver_b.recv_timeout(Duration::from_millis(50))
        {
            break received;
        }
        assert!(Instant::now() < deadline, "no tile edit forwarded");
    };
    assert_eq!(received, edit);

    let tile = server.game().world().tile(4, 5).unwrap();
    assert!(tile.is_active());
    assert_eq!(tile.block, 2);
    assert_eq!(tile.wire_bits(), 1);

    // A chest record disappears with its tile and spills its contents.
    let mut chest = terraria_world::chest::Chest::new();
    chest.add(terraria_world::chest::ChestItem::new(2, 5));
    server.game_mut().world_mut().set_chest(6, 5, chest);
    sender_a
        .send_tile_edit(&TileEdit {
            x: 6,
            y: 5,
            active: false,
            block: 0,
            wall: 0,
            liquid: 0,
            liquid_kind: LiquidKind::None,
            wire: 0,
            frame_x: 0,
            frame_y: 0,
        })
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Chest(chest)) = receiver_b.recv_timeout(Duration::from_millis(50))
        {
            assert_eq!(chest.kind, terraria_net::chest_sync::CHEST_REMOVE);
            break;
        }
        assert!(Instant::now() < deadline, "no chest removal");
    }
    assert!(server.game().world().chest(6, 5).is_none());

    // Its contents are spilled as networked drops.
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Item(item)) = receiver_b.recv_timeout(Duration::from_millis(50)) {
            assert_eq!(item.net_id, 2);
            assert_eq!(item.stack, 5);
            break;
        }
        assert!(Instant::now() < deadline, "no spilled item");
    }

    sender_a.shutdown().unwrap();
    sender_b.shutdown().unwrap();
    handle_a.join().unwrap().unwrap();
    handle_b.join().unwrap().unwrap();
}
