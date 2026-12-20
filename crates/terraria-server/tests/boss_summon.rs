//! TCP: a summon request spawns the boss on the server and publishes it.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::NpcType;
use terraria_net::boss_summon::BossSummon;
use terraria_net::client::{NetClient, ServerMessage};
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
fn a_summon_request_spawns_the_boss() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();
    let boss_type = i16::try_from(NpcType::KingSlime.id()).unwrap();

    sender
        .send_summon(&BossSummon {
            item: 15,
            x: 100.0,
            y: 100.0,
        })
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut spawned = false;
    while !spawned {
        server.tick(DT).unwrap();
        loop {
            match receiver.recv_timeout(Duration::from_millis(20)) {
                Ok(ServerMessage::Npc(npc)) if npc.net_id == boss_type => {
                    spawned = true;
                    break;
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        assert!(Instant::now() < deadline, "boss was not published");
    }
    assert!(
        server
            .game()
            .npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::KingSlime.id())
    );

    while receiver.recv_timeout(Duration::from_millis(100)).is_ok() {}
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}

#[test]
fn summoning_skeletron_prime_spawns_its_arms() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    sender
        .send_summon(&BossSummon {
            item: 21,
            x: 100.0,
            y: 100.0,
        })
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while !server
        .game()
        .npcs()
        .iter()
        .any(|npc| npc.id() == NpcType::SkeletronPrime.id())
    {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "boss was not spawned");
    }
    assert_eq!(
        server
            .game()
            .npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::PrimeArm.id())
            .count(),
        4
    );

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
