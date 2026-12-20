//! Hosting: the loader's frame-important bitset reaches a synced client.
//!
//! Requires `TERRARIA_WORLD` for a real bitset. The transferred world is small
//! so the test stays fast; it reuses the loaded bitset and a frame-important
//! chest tile.

use std::path::Path;
use std::thread;

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_net::tile_frames::TileFrames;
use terraria_net::world_info::WorldInfo;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const RELEASE: i32 = 329;
const WIDTH: usize = 60;
const HEIGHT: usize = 40;

#[test]
fn hosted_world_syncs_block_frames() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!("skipping hosted_world_syncs_block_frames: TERRARIA_WORLD not set");
        return;
    };
    let loaded = terraria_client::loader::load(Path::new(&path)).unwrap();
    let bitset = loaded.frame_important.clone();
    assert!(
        TileFrames {
            tiles: bitset.clone()
        }
        .is_frame_important(21),
        "chests are frame-important in a real world"
    );

    // A small world keeps the transfer fast; it reuses the loaded bitset.
    let mut world = World::new(WIDTH, HEIGHT).unwrap();
    world.set_tile(
        10,
        20,
        Tile {
            active: true,
            block: 21,
            frame_x: 36,
            frame_y: 18,
            ..Tile::default()
        },
    );
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.set_frame_important(bitset);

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
        game,
    )
    .unwrap();
    let info = WorldInfo::new(
        0,
        0,
        0,
        WIDTH as i16,
        HEIGHT as i16,
        (30, 10),
        12,
        20,
        0,
        "Hosted",
        0,
    );
    let sections = 1;
    // Frame bitset + World Info + one section.
    assert_eq!(server.publish_world(&info).unwrap(), 2 + sections);

    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let mut client = client.join().unwrap();

    let mut synced = World::new(WIDTH, HEIGHT).unwrap();
    let mut info_received = false;
    let mut sections_received = 0;
    while sections_received < sections {
        match client.recv().unwrap() {
            Some(ServerMessage::WorldInfo(info)) => {
                assert_eq!(info.world_name, "Hosted");
                info_received = true;
            }
            Some(ServerMessage::TileSection(section)) => {
                let width = section.width as usize;
                let start_x = section.start_x as usize;
                let start_y = section.start_y as usize;
                for (index, tile) in section.tiles.iter().enumerate() {
                    synced.set_tile(
                        start_x + index % width,
                        start_y + index / width,
                        tile.as_tile(),
                    );
                }
                sections_received += 1;
            }
            Some(_) => {}
            None => panic!("connection closed before the world snapshot"),
        }
    }
    assert!(info_received);
    let tile = synced.tile(10, 20).unwrap();
    assert!(tile.is_active());
    assert_eq!(tile.block, 21);
    assert_eq!((tile.frame_x, tile.frame_y), (36, 18));

    drop(client);
    handle.join().unwrap().unwrap();
}
