//! TCP integration: `GameState` tick published through `SessionServer`.

use std::net::TcpStream;
use std::time::Duration;

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::Npc;
use terraria_entities::player::Player;
use terraria_net::frame::{read_frame, write_frame};
use terraria_net::npc_sync::NpcSync;
use terraria_net::server::ServerConfig;
use terraria_net::session::{SessionRegistry, SessionRequest, SessionResponse};
use terraria_net::tcp::client_handshake;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const TILE: f32 = 16.0;

#[test]
fn server_tick_broadcasts_authoritative_npc_state() {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            5,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::slime(2, 100.0, 5.0 * TILE - 18.0));

    let mut server = GameServer::bind(
        "127.0.0.1:0",
        ServerConfig {
            connection_rate: 100.0,
            connection_burst: 100.0,
            packet_rate: 100.0,
            packet_burst: 100.0,
        },
        SessionRegistry::new(4, 5.0),
        329,
        game,
    )
    .unwrap();
    let address = server.local_addr().unwrap();

    let mut client = TcpStream::connect(address).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    client_handshake(&mut client, 329).unwrap();
    write_frame(&mut client, &SessionRequest { token: None }.to_frame()).unwrap();
    let response = read_frame(&mut client).unwrap().unwrap();
    let _response = SessionResponse::parse(&response).unwrap();

    for _ in 0..120 {
        server.game_mut().tick(1.0 / 60.0);
    }
    assert_eq!(server.tick(0.0).unwrap(), 1);
    let frame = read_frame(&mut client).unwrap().unwrap();
    let npc = NpcSync::parse(&frame).unwrap();
    assert_eq!(npc.npc_id, 2);
    assert!(npc.x > 100.0);

    drop(client);
    handle.join().unwrap().unwrap();
}
