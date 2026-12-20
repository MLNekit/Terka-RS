//! TCP: a dead server NPC is removed on the client.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::Npc;
use terraria_entities::projectile::Projectile;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const RELEASE: i32 = 329;
const DT: f32 = 1.0 / 60.0;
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
fn a_dead_npc_is_removed_on_the_client() {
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
    let client = client.join().unwrap();
    let (sender, receiver) = client.into_split().unwrap();

    // The slime is in the initial state, then killed on the server.
    server
        .game_mut()
        .add_projectile(Projectile::new(100.0, 5.0 * TILE - 10.0, 0.0, 0.0, 500));

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut removal = None;
    let mut seen_id = None;
    while removal.is_none() {
        server.tick(DT).unwrap();
        loop {
            match receiver.recv_timeout(Duration::from_millis(20)) {
                Ok(ServerMessage::Npc(npc)) if npc.life == Some(0) => {
                    removal = Some(npc);
                    break;
                }
                Ok(ServerMessage::Npc(npc)) => {
                    seen_id.get_or_insert(npc.npc_id);
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        assert!(Instant::now() < deadline, "no NPC removal published");
    }
    assert_eq!(removal.unwrap().npc_id, seen_id.unwrap());

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
