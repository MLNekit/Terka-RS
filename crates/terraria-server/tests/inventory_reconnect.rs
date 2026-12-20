//! TCP: the server returns its stored inventory when a client reconnects.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_net::client::{NetClient, ServerMessage};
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

fn wait_until(server: &mut GameServer, check: impl Fn(&GameServer) -> bool, what: &str) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while !check(server) {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "{what}");
        thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_reconnecting_client_receives_the_stored_inventory() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();

    let client = thread::spawn({
        let address = address.clone();
        move || NetClient::connect(&address, RELEASE).unwrap()
    });
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();
    let token = sender.token();

    sender
        .send_player(&PlayerSync::new(0, 100.0, 100.0))
        .unwrap();
    wait_until(
        &mut server,
        |server| server.game().player(0).is_some(),
        "server player was not created",
    );
    sender
        .send_inventory(&InventorySync {
            slot: 0,
            sequence: 1,
            selected: 1,
            items: vec![
                InventoryItem { item: 2, stack: 5 },
                InventoryItem { item: 7, stack: 10 },
            ],
        })
        .unwrap();
    wait_until(
        &mut server,
        |server| {
            server
                .game()
                .inventory(0)
                .is_some_and(|inventory| inventory.slots().len() == 2)
        },
        "inventory was not applied",
    );

    // Let the writer flush, drain published frames so the socket closes
    // cleanly, then disconnect.
    thread::sleep(Duration::from_millis(100));
    while receiver.recv_timeout(Duration::from_millis(100)).is_ok() {}
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();

    // One tick while disconnected clears the "already published" mark.
    server.tick(DT).unwrap();

    // Reconnect within the grace period with the identity token.
    let client = thread::spawn(move || {
        NetClient::connect_with_token(&address, RELEASE, Some(token)).unwrap()
    });
    let handle = server.spawn_one(1.0).unwrap().unwrap();
    let client = client.join().unwrap();
    assert!(client.session().reconnected);
    let (sender, receiver) = client.into_split().unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let inventory = loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Inventory(sync)) = receiver.recv_timeout(Duration::from_millis(50))
        {
            break sync;
        }
        assert!(Instant::now() < deadline, "no inventory received");
    };
    assert_eq!(inventory.slot, 0);
    assert_eq!(inventory.sequence, 1);
    assert_eq!(inventory.selected, 1);
    assert_eq!(inventory.items[0], InventoryItem { item: 2, stack: 5 });
    assert_eq!(inventory.items[1], InventoryItem { item: 7, stack: 10 });

    while receiver.recv_timeout(Duration::from_millis(100)).is_ok() {}
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
