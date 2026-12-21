//! TCP: a client's shot is simulated by `GameServer` and its loot is published.

use std::thread;
use std::time::Duration;

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::Npc;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::projectile_sync::ProjectileSpawn;
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const RELEASE: i32 = 329;
const TILE: f32 = 16.0;

fn game() -> GameState {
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
    GameState::new(world, TileRegistry::new(true))
}

#[test]
fn a_client_shot_kills_an_npc_and_publishes_loot() {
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
        .spawn_npc(Npc::slime(2, 100.0, 5.0 * TILE - 18.0))
        .unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let mut client = client.join().unwrap();

    // Initial snapshot: the slime.
    let snapshot = client.recv().unwrap().expect("NPC snapshot");
    assert!(matches!(snapshot, ServerMessage::Npc(_)));
    let (mut sender, receiver) = client.into_split().unwrap();

    sender
        .send_projectile(&ProjectileSpawn {
            id: 0,
            owner: 0,
            x: 100.0,
            y: 5.0 * TILE - 10.0,
            vx: 0.0,
            vy: 0.0,
            damage: 100,
            kind: 0,
        })
        .unwrap();

    let mut got_item = None;
    for _ in 0..20 {
        server.tick(1.0 / 60.0).unwrap();
        thread::sleep(Duration::from_millis(2));
        loop {
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(ServerMessage::Item(item)) => {
                    got_item = Some(item);
                    break;
                }
                Ok(ServerMessage::Npc(_)) => {}
                Ok(other) => panic!("unexpected {other:?}"),
                Err(_) => break,
            }
        }
        if got_item.is_some() {
            break;
        }
    }
    let item = got_item.expect("loot broadcast after the kill");
    assert_eq!(item.net_id, 3, "slime drops gel");
    assert!(item.stack > 0);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
