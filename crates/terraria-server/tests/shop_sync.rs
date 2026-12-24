//! TCP: a town NPC's shop rows are requested and a purchase is applied.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::NpcType;
use terraria_entities::npc::town::items;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::inventory_sync::{InventoryItem, InventorySync};
use terraria_net::player_sync::PlayerSync;
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_net::shop_sync::{SHOP_BUY, SHOP_CONTENTS, SHOP_OPEN, ShopRow, ShopSync};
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

fn wait_for_shop(
    server: &mut GameServer,
    receiver: &std::sync::mpsc::Receiver<ServerMessage>,
) -> ShopSync {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Shop(shop)) = receiver.recv_timeout(Duration::from_millis(50)) {
            return shop;
        }
        assert!(Instant::now() < deadline, "no shop reply");
    }
}

fn wait_for_bought_inventory(
    server: &mut GameServer,
    receiver: &std::sync::mpsc::Receiver<ServerMessage>,
) -> InventorySync {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Inventory(inventory)) =
            receiver.recv_timeout(Duration::from_millis(50))
            && inventory
                .items
                .iter()
                .any(|item| item.item == items::MUSHROOM_CAP && item.stack > 0)
        {
            return inventory;
        }
        assert!(Instant::now() < deadline, "no bought inventory");
    }
}

#[test]
fn shop_rows_are_requested_and_bought() {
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

    sender
        .send_inventory(&InventorySync {
            slot: 0,
            sequence: 1,
            selected: 0,
            items: vec![InventoryItem {
                item: items::GOLD_COIN,
                stack: 2,
            }],
        })
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while server
        .game()
        .inventory(0)
        .is_none_or(|inventory| inventory.count(items::GOLD_COIN) != 2)
    {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "server inventory was not stored");
        thread::sleep(Duration::from_millis(2));
    }

    let index = server
        .spawn_npc(NpcType::Truffle.spawn(50.0, 50.0))
        .unwrap();
    let net_id = server.game().npcs()[index].net_id();

    sender
        .send_shop(&ShopSync {
            npc_id: i16::try_from(net_id).unwrap(),
            kind: SHOP_OPEN,
            row: 0,
            rows: Vec::new(),
        })
        .unwrap();
    let contents = wait_for_shop(&mut server, &receiver);
    assert_eq!(contents.kind, SHOP_CONTENTS);
    assert_eq!(
        contents.rows[0],
        ShopRow {
            item: items::MUSHROOM_CAP,
            price: 2 * terraria_entities::npc::town::GOLD,
        }
    );

    sender
        .send_shop(&ShopSync {
            npc_id: i16::try_from(net_id).unwrap(),
            kind: SHOP_BUY,
            row: 0,
            rows: Vec::new(),
        })
        .unwrap();
    let updated = wait_for_bought_inventory(&mut server, &receiver);
    assert_eq!(updated.slot, 0);
    let inventory = server.game().inventory(0).unwrap();
    assert_eq!(inventory.count(items::MUSHROOM_CAP), 1);
    assert_eq!(inventory.count(items::GOLD_COIN), 0);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
