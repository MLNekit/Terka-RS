//! TCP: a projectile from one client is forwarded to the other clients.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::projectile_sync::ProjectileSpawn;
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
fn a_projectile_is_forwarded_to_other_clients() {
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

    let spawn = ProjectileSpawn {
        id: 0,
        owner: 0,
        x: 10.0,
        y: 20.0,
        vx: 100.0,
        vy: -50.0,
        damage: 25,
        kind: 0,
    };
    sender_a.send_projectile(&spawn).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let received = loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Projectile(received)) =
            receiver_b.recv_timeout(Duration::from_millis(50))
        {
            break received;
        }
        assert!(Instant::now() < deadline, "no projectile forwarded");
    };
    assert_eq!(received.owner, 0);
    assert!(received.id > 0, "server assigns a projectile id");
    assert_eq!(
        (
            received.x,
            received.y,
            received.vx,
            received.vy,
            received.damage
        ),
        (10.0, 20.0, 100.0, -50.0, 25)
    );
    assert_eq!(server.game().projectiles().len(), 1);

    // Periodic snapshots keep the same id and carry the simulated position.
    let deadline = Instant::now() + Duration::from_secs(2);
    let snapshot = loop {
        server.tick(DT).unwrap();
        if let Ok(ServerMessage::Projectile(snapshot)) =
            receiver_b.recv_timeout(Duration::from_millis(50))
        {
            break snapshot;
        }
        assert!(Instant::now() < deadline, "no projectile snapshot");
    };
    assert_eq!(snapshot.id, received.id);
    assert!(snapshot.x > received.x, "{} <= {}", snapshot.x, received.x);

    // The projectile expires after its lifetime; the server announces removal.
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        for _ in 0..6 {
            server.tick(DT).unwrap();
        }
        if let Ok(ServerMessage::ProjectileRemove(removal)) =
            receiver_b.recv_timeout(Duration::from_millis(200))
        {
            assert_eq!(removal.id, received.id);
            break;
        }
        assert!(Instant::now() < deadline, "no projectile removal");
    }

    sender_a.shutdown().unwrap();
    sender_b.shutdown().unwrap();
    handle_a.join().unwrap().unwrap();
    handle_b.join().unwrap().unwrap();
}
