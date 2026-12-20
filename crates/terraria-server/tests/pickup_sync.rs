//! TCP: a pickup request removes the server drop and its removal is broadcast.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_entities::drop::ItemDrop;
use terraria_entities::item::ItemStack;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::item_sync::ItemPickup;
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const RELEASE: i32 = 329;
const DT: f32 = 1.0 / 60.0;

fn game() -> GameState {
    let mut world = World::new(20, 10).unwrap();
    for x in 0..20 {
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
    GameState::new(world, TileRegistry::new(true))
}

#[test]
fn a_pickup_request_removes_the_drop_and_is_broadcast() {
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
        game(),
    )
    .unwrap();
    server
        .game_mut()
        .add_drop(ItemDrop::new(ItemStack { item: 3, stack: 1 }, 100.0, 100.0));
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();

    // One tick publishes the drop.
    server.tick(DT).unwrap();
    let item = loop {
        match receiver.recv_timeout(Duration::from_secs(2)).unwrap() {
            ServerMessage::Item(item) if item.stack > 0 => break item,
            ServerMessage::Item(_)
            | ServerMessage::Npc(_)
            | ServerMessage::PlayerHp(_)
            | ServerMessage::Player(_) => {}
            other => panic!("unexpected {other:?}"),
        }
    };
    let net_id = item.item_id;

    sender.send_pickup(&ItemPickup { item_id: net_id }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while !server.game().drops().is_empty() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "drop was not removed");
        thread::sleep(Duration::from_millis(2));
    }

    let removal = loop {
        match receiver.recv_timeout(Duration::from_secs(2)).unwrap() {
            ServerMessage::Item(item) if item.item_id == net_id && item.stack == 0 => break item,
            _ => {}
        }
    };
    assert_eq!(removal.item_id, net_id);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
