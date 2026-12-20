//! World snapshot: `GameServer` publishes World Info and Tile Sections over TCP.

use std::thread;

use terraria_core::{LiquidKind, Tile};
use terraria_entities::collision::TileRegistry;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_net::tile_section::TileSection;
use terraria_net::world_info::WorldInfo;
use terraria_server::{GameServer, GameState, world_sync};
use terraria_world::chest::Chest;
use terraria_world::world::World;

const RELEASE: i32 = 329;

fn game() -> GameState {
    // Spans two section columns and two rows (sections are 200x150).
    let mut world = World::new(260, 160).unwrap();
    for x in 0..260 {
        world.set_tile(
            x,
            80,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    world.set_tile(
        205,
        155,
        Tile {
            active: true,
            block: 300,
            wall: 7,
            liquid: 40,
            liquid_kind: LiquidKind::Water,
            ..Tile::default()
        },
    );
    world.set_chest(10, 10, Chest::new());
    GameState::new(world, TileRegistry::new(true))
}

fn apply(world: &mut World, section: &TileSection) {
    let width = section.width as usize;
    let start_x = section.start_x as usize;
    let start_y = section.start_y as usize;
    for (index, tile) in section.tiles.iter().enumerate() {
        world.set_tile(
            start_x + index % width,
            start_y + index / width,
            tile.as_tile(),
        );
    }
    for chest in &section.chests {
        world.set_chest(chest.x as usize, chest.y as usize, Chest::new());
    }
}

#[test]
fn a_connecting_client_receives_the_world() {
    let mut server = GameServer::bind(
        "127.0.0.1:0",
        ServerConfig {
            connection_rate: 100.0,
            connection_burst: 100.0,
            packet_rate: 100.0,
            packet_burst: 100.0,
        },
        SessionRegistry::new(2, 5.0),
        RELEASE,
        game(),
    )
    .unwrap();
    let info = WorldInfo::new(0, 0, 0, 260, 160, (130, 50), 60, 90, 7, "SyncTest", 0);
    let sections = world_sync::section_count(server.game().world());
    assert_eq!(sections, 4);
    let frames = server.publish_world(&info).unwrap();
    assert_eq!(frames, 1 + sections);

    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let mut client = client.join().unwrap();

    let mut world = World::new(260, 160).unwrap();
    let mut info_received = false;
    let mut sections_received = 0;
    while sections_received < sections {
        match client.recv().unwrap() {
            Some(ServerMessage::WorldInfo(got)) => {
                assert_eq!(got.world_name, "SyncTest");
                assert_eq!((got.max_tiles_x, got.max_tiles_y), (260, 160));
                info_received = true;
            }
            Some(ServerMessage::TileSection(section)) => {
                apply(&mut world, &section);
                sections_received += 1;
            }
            Some(_) => {}
            None => panic!("connection closed before the world snapshot"),
        }
    }
    assert!(info_received);

    let source = server.game().world();
    for (x, y) in [
        (0, 80),
        (199, 80),
        (200, 80),
        (259, 80),
        (205, 155),
        (10, 10),
    ] {
        let expected = source.tile(x, y).unwrap();
        let got = world.tile(x, y).unwrap();
        assert_eq!(got.block, expected.block, "block at ({x}, {y})");
        assert_eq!(got.wall, expected.wall, "wall at ({x}, {y})");
        assert_eq!(got.liquid, expected.liquid, "liquid at ({x}, {y})");
    }
    assert!(world.chest(10, 10).is_some());

    drop(client);
    handle.join().unwrap().unwrap();
}
