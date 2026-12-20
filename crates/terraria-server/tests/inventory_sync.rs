//! TCP: a client's inventory replaces the server-side player inventory.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_net::client::NetClient;
use terraria_net::inventory_sync::{InventoryItem, InventorySync};
use terraria_net::player_sync::PlayerSync;
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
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
fn inventory_reaches_the_server_player() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();

    // The server needs a player slot before it can store an inventory.
    sender
        .send_player(&PlayerSync::new(0, 100.0, 100.0))
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().player(0).is_none() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "server player was not created");
        thread::sleep(Duration::from_millis(2));
    }

    let inventory = InventorySync {
        slot: 0,
        sequence: 1,
        selected: 1,
        items: vec![
            InventoryItem { item: 2, stack: 5 },
            InventoryItem { item: 7, stack: 10 },
        ],
    };
    sender.send_inventory(&inventory).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        server.tick(DT).unwrap();
        let stored = server.game().inventory(0).unwrap();
        if stored.slots().len() == 2 && stored.selected_index() == 1 {
            break;
        }
        assert!(Instant::now() < deadline, "inventory was not applied");
        thread::sleep(Duration::from_millis(2));
    }
    let stored = server.game().inventory(0).unwrap();
    assert_eq!(stored.slots()[0].unwrap().item, 2);
    assert_eq!(stored.slots()[0].unwrap().stack, 5);
    assert_eq!(stored.slots()[1].unwrap().item, 7);

    // The server publishes PlayerSync on every tick; drain it before closing
    // so the socket ends with a clean EOF instead of a reset.
    while receiver.recv_timeout(Duration::from_millis(100)).is_ok() {}
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
