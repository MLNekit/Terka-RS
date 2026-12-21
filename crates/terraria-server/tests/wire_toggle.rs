//! TCP: a wire toggle from a client flips a lever and fires the trap.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::{LiquidKind, Tile};
use terraria_entities::collision::TileRegistry;
use terraria_net::client::NetClient;
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_net::tile_edit::TileEdit;
use terraria_net::wire_toggle::WireToggle;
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
    let wire = Tile {
        flags: 1 << 17,
        ..Tile::default()
    };
    // Lever at (3, 4) wired to a dart trap at (8, 4).
    world.set_tile(
        3,
        4,
        Tile {
            active: true,
            block: 132,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    for x in 4..8 {
        world.set_tile(x, 4, wire);
    }
    world.set_tile(
        8,
        4,
        Tile {
            active: true,
            block: 137,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    GameServer::bind(
        "127.0.0.1:0",
        ServerConfig {
            connection_rate: 100.0,
            connection_burst: 100.0,
            packet_rate: 100.0,
            packet_burst: 100.0,
        },
        SessionRegistry::new(2, 5.0),
        RELEASE,
        GameState::new(world, TileRegistry::new(true)),
    )
    .unwrap()
}

#[test]
fn a_wire_toggle_fires_the_trap() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    sender.send_wire_toggle(&WireToggle { x: 3, y: 4 }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().hazards().is_empty() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "trap did not fire");
    }
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}

#[test]
fn a_placed_timer_starts_pulsing() {
    let mut server = server();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    // Replace the lever with a wired 1 second timer.
    let edit = TileEdit {
        x: 3,
        y: 4,
        active: true,
        block: 144,
        wall: 0,
        liquid: 0,
        liquid_kind: LiquidKind::None,
        wire: 1,
        frame_x: 0,
        frame_y: 0,
    };
    sender.send_tile_edit(&edit).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().world().tile(3, 4).unwrap().block != 144 {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "timer was not placed");
    }
    // The trap at the end of the wire fires within one timer period.
    while server.game().hazards().is_empty() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "placed timer did not pulse");
    }
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
