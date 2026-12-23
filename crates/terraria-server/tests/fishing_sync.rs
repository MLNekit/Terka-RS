//! TCP: a cast bites and a reel lands a catch.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::{LiquidKind, Tile};
use terraria_entities::collision::TileRegistry;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::fishing_sync::{FISHING_BITE, FISHING_CAUGHT, FishingSync};
use terraria_net::inventory_sync::{InventoryItem, InventorySync};
use terraria_net::player_sync::PlayerSync;
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const RELEASE: i32 = 329;
const DT: f32 = 1.0 / 60.0;
const ROD: u16 = 130;
const BAIT: u16 = 131;
const HIGH_TEST_LINE: u16 = 154;

fn server() -> GameServer {
    let mut world = World::new(40, 30).unwrap();
    // A 20x15 pool, enough for the optimal fishing size.
    for x in 5..25 {
        for y in 5..20 {
            world.set_tile(
                x,
                y,
                Tile {
                    liquid: 255,
                    liquid_kind: LiquidKind::Water,
                    ..Tile::default()
                },
            );
        }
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

fn wait_for_fishing(
    server: &mut GameServer,
    receiver: &std::sync::mpsc::Receiver<ServerMessage>,
) -> Option<FishingSync> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        server.tick(DT).unwrap();
        while let Ok(message) = receiver.try_recv() {
            if let ServerMessage::Fishing(fishing) = message {
                return Some(fishing);
            }
        }
        if Instant::now() > deadline {
            return None;
        }
        // Tick at roughly the real 60 Hz so the TCP round trip fits inside
        // the bite window.
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_cast_bites_and_reels_a_catch() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();

    sender
        .send_player(&PlayerSync::new(0, 100.0, 100.0))
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().player(0).is_none() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "server player was not created");
        thread::sleep(Duration::from_millis(2));
    }

    sender
        .send_inventory(&InventorySync {
            slot: 0,
            sequence: 1,
            selected: 0,
            items: vec![
                InventoryItem {
                    item: ROD,
                    stack: 1,
                },
                InventoryItem {
                    item: BAIT,
                    stack: 10,
                },
                InventoryItem {
                    item: HIGH_TEST_LINE,
                    stack: 1,
                },
            ],
        })
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while server
        .game()
        .inventory(0)
        .is_none_or(|inventory| inventory.count(BAIT) != 10)
    {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "server inventory was not stored");
        thread::sleep(Duration::from_millis(2));
    }

    let position = (10.5 * 16.0, 10.5 * 16.0);
    sender
        .send_fishing(&FishingSync::cast(ROD, BAIT, position))
        .unwrap();
    let bite = wait_for_fishing(&mut server, &receiver).expect("no bite");
    assert_eq!(bite.kind, FISHING_BITE);
    sender.send_fishing(&FishingSync::reel()).unwrap();
    let event = wait_for_fishing(&mut server, &receiver).expect("no reel reply");
    assert_eq!(event.kind, FISHING_CAUGHT);
    assert!(event.item >= 132);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
