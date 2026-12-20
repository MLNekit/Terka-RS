//! TCP: chest contents are requested from and written back to the server.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_net::chest_sync::{CHEST_CONTENTS, CHEST_REQUEST, ChestSlot, ChestSync};
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_server::{GameServer, GameState};
use terraria_world::chest::{Chest, ChestItem};
use terraria_world::world::World;

const RELEASE: i32 = 329;
const DT: f32 = 1.0 / 60.0;
const CHEST: (usize, usize) = (3, 4);

fn game() -> GameState {
    let mut world = World::new(20, 10).unwrap();
    world.set_tile(
        CHEST.0,
        CHEST.1,
        Tile {
            active: true,
            block: 21,
            ..Tile::default()
        },
    );
    let mut chest = Chest::new();
    chest.add(ChestItem::new(2, 5));
    chest.add(ChestItem::new(9, 12));
    world.set_chest(CHEST.0, CHEST.1, chest);
    GameState::new(world, TileRegistry::new(true))
}

fn wait_for_chest(
    server: &mut GameServer,
    receiver: &std::sync::mpsc::Receiver<ServerMessage>,
) -> ChestSync {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Chest(chest)) = receiver.recv_timeout(Duration::from_millis(50)) {
            return chest;
        }
        assert!(Instant::now() < deadline, "no chest reply");
    }
}

#[test]
fn chest_contents_are_requested_and_written_back() {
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
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();

    sender
        .send_chest(&ChestSync {
            x: CHEST.0 as i16,
            y: CHEST.1 as i16,
            kind: CHEST_REQUEST,
            slots: Vec::new(),
        })
        .unwrap();
    let contents = wait_for_chest(&mut server, &receiver);
    assert_eq!(contents.kind, CHEST_CONTENTS);
    assert_eq!(contents.slots[0], ChestSlot { item: 2, stack: 5 });
    assert_eq!(contents.slots[1], ChestSlot { item: 9, stack: 12 });

    let updated = ChestSync {
        x: CHEST.0 as i16,
        y: CHEST.1 as i16,
        kind: CHEST_CONTENTS,
        slots: vec![ChestSlot::EMPTY, ChestSlot { item: 9, stack: 7 }],
    };
    sender.send_chest(&updated).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        server.tick(DT).unwrap();
        let chest = server.game().world().chest(CHEST.0, CHEST.1).unwrap();
        if chest.item(0).is_none() && chest.item(1) == Some(ChestItem::new(9, 7)) {
            break;
        }
        assert!(Instant::now() < deadline, "server chest was not updated");
        thread::sleep(Duration::from_millis(2));
    }

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
