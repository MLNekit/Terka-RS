//! TCP integration: `GameState` tick published through `SessionServer`.

use std::net::TcpStream;
use std::thread;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::buffs::BuffKind;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::Npc;
use terraria_entities::player::Player;
use terraria_entities::projectile::Projectile;
use terraria_net::buff_sync::{BUFF_SYNC, BuffSync};
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::equip_sync::EquipSync;
use terraria_net::event_status::{
    EVENT_BLOOD_MOON, EVENT_FROST_MOON, EVENT_GOBLIN_INVASION, EVENT_MARTIAN_MADNESS,
    EVENT_PIRATE_INVASION, EVENT_PUMPKIN_MOON, EVENT_SOLAR_ECLIPSE, EVENT_STATUS, EventStatus,
};
use terraria_net::frame::{read_frame, write_frame};
use terraria_net::item_sync::ItemSync;
use terraria_net::npc_sync::NpcSync;
use terraria_net::player_hp::PlayerHp;
use terraria_net::projectile_sync::ProjectileSpawn;

use terraria_net::server::{ServerConfig, ServerError};
use terraria_net::session::{SessionRegistry, SessionRequest, SessionResponse};
use terraria_net::tcp::client_handshake;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

const TILE: f32 = 16.0;
const DT: f32 = 1.0 / 60.0;
const RELEASE: i32 = 329;

type ClientHandle = JoinHandle<Result<SessionResponse, ServerError>>;

fn game() -> GameState {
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
    GameState::new(world, TileRegistry::new(true))
}

fn server() -> GameServer {
    GameServer::bind(
        "127.0.0.1:0",
        ServerConfig {
            connection_rate: 100.0,
            connection_burst: 100.0,
            packet_rate: 100.0,
            packet_burst: 100.0,
        },
        SessionRegistry::new(4, 5.0),
        329,
        game(),
    )
    .unwrap()
}

fn connect(server: &mut GameServer) -> (TcpStream, ClientHandle) {
    let mut client = TcpStream::connect(server.local_addr().unwrap()).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    client_handshake(&mut client, 329).unwrap();
    write_frame(&mut client, &SessionRequest { token: None }.to_frame()).unwrap();
    let response = read_frame(&mut client).unwrap().unwrap();
    let _response = SessionResponse::parse(&response).unwrap();
    (client, handle)
}

#[test]
fn server_tick_broadcasts_authoritative_npc_state() {
    let mut server = server();
    server
        .game_mut()
        .add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    server
        .game_mut()
        .add_npc(Npc::slime(2, 100.0, 5.0 * TILE - 18.0));
    let (mut client, handle) = connect(&mut server);

    for _ in 0..120 {
        server.game_mut().tick(1.0 / 60.0);
    }
    assert_eq!(server.tick(0.0).unwrap(), 1);
    // Time may be published first; wait for the NPC frame.
    let npc = loop {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if let Ok(npc) = NpcSync::parse(&frame) {
            break npc;
        }
    };
    assert_eq!(npc.net_id, 2);
    assert!(npc.x > 100.0);

    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn server_publishes_loot_items() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.game_mut().add_npc(Npc::slime(2, 100.0, 100.0));
    server
        .game_mut()
        .add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 50));
    server.tick(1.0 / 60.0).unwrap();
    let frame = read_frame(&mut client).unwrap().unwrap();
    let item = ItemSync::parse(&frame).unwrap();
    assert_eq!(item.net_id, 3);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn king_slime_phase_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.spawn_npc(Npc::king_slime(5, 100.0, 0.0)).unwrap();
    let frame = read_frame(&mut client).unwrap().unwrap();
    let npc = NpcSync::parse(&frame).unwrap();
    assert_eq!(npc.net_id, 5);
    assert_eq!(npc.ai, vec![1.0]);

    server
        .game_mut()
        .add_projectile(Projectile::new(100.0, 20.0, 0.0, 0.0, 1001));
    server.tick(1.0 / 60.0).unwrap();
    let _ = read_frame(&mut client).unwrap().unwrap();
    server.tick(1.0 / 60.0).unwrap();
    let frame = read_frame(&mut client).unwrap().unwrap();
    let npc = NpcSync::parse(&frame).unwrap();
    assert_eq!(npc.ai, vec![2.0]);

    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn boss_loot_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server
        .spawn_npc(Npc::eye_of_cthulhu(4, 100.0, 0.0))
        .unwrap();
    let _spawn = read_frame(&mut client).unwrap().unwrap();
    server
        .game_mut()
        .add_projectile(Projectile::new(100.0, 20.0, 0.0, 0.0, 500));
    server.tick(1.0 / 60.0).unwrap();
    let mut ids = Vec::new();
    while ids.len() < 2 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if let Ok(item) = ItemSync::parse(&frame) {
            ids.push(item.net_id);
        }
    }
    assert!(ids.contains(&3));
    assert!(ids.contains(&4));
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn player_hp_is_published_after_damage() {
    let mut server = server();
    server.game_mut().add_player(0, Player::new(100.0, 0.0));
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // establish the baseline without sending
    server.game_mut().player_mut(0).unwrap().take_damage(10);
    server.tick(0.0).unwrap();
    let frame = read_frame(&mut client).unwrap().unwrap();
    let hp = PlayerHp::parse(&frame).unwrap();
    assert_eq!(
        hp,
        PlayerHp {
            slot: 0,
            hp: 90,
            max_hp: 100
        }
    );
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn player_buffs_are_published() {
    let mut server = server();
    server.game_mut().add_player(0, Player::new(100.0, 0.0));
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // establish the baseline without sending
    server
        .game_mut()
        .player_mut(0)
        .unwrap()
        .buffs_mut()
        .apply(BuffKind::OnFire, 5.0);
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == BUFF_SYNC {
            let sync = BuffSync::parse(&frame).unwrap();
            assert_eq!(sync.slot, 0);
            assert_eq!(sync.buffs.len(), 1);
            assert_eq!(sync.buffs[0].kind, BuffKind::OnFire.id());
            assert!(sync.buffs[0].remaining > 4.9);
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn equipment_is_relayed_to_other_clients() {
    let mut server = server();
    server
        .game_mut()
        .add_player(0, Player::new(100.0, 5.0 * TILE - 42.0));
    let address = server.local_addr().unwrap().to_string();
    let client_a = {
        let address = address.clone();
        thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap())
    };
    let handle_a = server.spawn_one(0.0).unwrap().unwrap();
    let client_b = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle_b = server.spawn_one(0.0).unwrap().unwrap();
    let client_a = client_a.join().unwrap();
    let client_b = client_b.join().unwrap();
    // Background readers hand over whole frames, so a slow tick can never
    // leave a half-read frame on the stream.
    let (mut sender_a, _receiver_a) = client_a.into_split().unwrap();
    let (sender_b, receiver_b) = client_b.into_split().unwrap();

    let sync = EquipSync {
        head: 26,
        chest: 27,
        legs: 28,
        accessory1: 36,
        ..EquipSync::default()
    };
    sender_a.send_equip(&sync).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut found = false;
    while !found {
        server.tick(DT).unwrap();
        while let Ok(message) = receiver_b.recv_timeout(Duration::from_millis(20)) {
            if let ServerMessage::RemoteEquip(equip) = message {
                assert_eq!(equip.slot, 0);
                assert_eq!(equip.head, 26);
                assert_eq!(equip.accessory1, 36);
                found = true;
                break;
            }
        }
        assert!(Instant::now() < deadline, "equipment was not relayed");
    }
    sender_a.shutdown().unwrap();
    sender_b.shutdown().unwrap();
    handle_a.join().unwrap().unwrap();
    handle_b.join().unwrap().unwrap();
}

#[test]
fn invasion_status_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline: no event
    server.game_mut().start_invasion();
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == EVENT_STATUS {
            let status = EventStatus::parse(&frame).unwrap();
            assert_eq!(status.kind, EVENT_GOBLIN_INVASION);
            assert_eq!((status.wave, status.kills), (1, 0));
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn blood_moon_status_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline: no event
    server.game_mut().set_time(90.0);
    server.game_mut().start_blood_moon();
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == EVENT_STATUS {
            let status = EventStatus::parse(&frame).unwrap();
            assert_eq!(status.kind, EVENT_BLOOD_MOON);
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn solar_eclipse_status_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline: no event
    server.game_mut().set_time(10.0);
    server.game_mut().start_solar_eclipse();
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == EVENT_STATUS {
            let status = EventStatus::parse(&frame).unwrap();
            assert_eq!(status.kind, EVENT_SOLAR_ECLIPSE);
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn pumpkin_moon_status_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline: no event
    server.game_mut().start_pumpkin_moon();
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == EVENT_STATUS {
            let status = EventStatus::parse(&frame).unwrap();
            assert_eq!(status.kind, EVENT_PUMPKIN_MOON);
            assert_eq!((status.wave, status.kills), (1, 0));
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn frost_moon_status_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline: no event
    server.game_mut().start_frost_moon();
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == EVENT_STATUS {
            let status = EventStatus::parse(&frame).unwrap();
            assert_eq!(status.kind, EVENT_FROST_MOON);
            assert_eq!((status.wave, status.kills), (1, 0));
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn pirate_invasion_status_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline: no event
    server.game_mut().start_pirate_invasion();
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == EVENT_STATUS {
            let status = EventStatus::parse(&frame).unwrap();
            assert_eq!(status.kind, EVENT_PIRATE_INVASION);
            assert_eq!((status.wave, status.kills), (1, 0));
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn equipped_armor_is_applied_by_the_server() {
    let mut server = server();
    server
        .game_mut()
        .add_player(0, Player::new(100.0, 5.0 * TILE - 42.0));
    let (mut client, handle) = connect(&mut server);
    let sync = EquipSync {
        head: 26,
        chest: 27,
        legs: 28,
        accessory1: 36,
        ..EquipSync::default()
    };
    write_frame(&mut client, &sync.to_frame()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    // 7 from the pieces plus the 2-point full-set bonus.
    while server.game().player(0).unwrap().defense() != 9 {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "armor was not applied");
    }
    // A piece in the wrong slot is ignored.
    let invalid = EquipSync {
        head: 28,
        ..EquipSync::default()
    };
    write_frame(&mut client, &invalid.to_frame()).unwrap();
    // The frame arrives over TCP asynchronously, so wait for the server to
    // apply it instead of ticking a fixed number of times.
    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().player(0).unwrap().armor()[1].is_some() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "invalid sync was not processed");
    }
    let player = server.game().player(0).unwrap();
    assert_eq!(player.armor()[0].map(|item| item.item), Some(26));
    assert_eq!(player.armor()[1], None);
    assert_eq!(player.accessories()[0], None);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn martian_madness_status_is_published() {
    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline: no event
    server.game_mut().start_martian_madness();
    server.tick(0.0).unwrap();
    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == EVENT_STATUS {
            let status = EventStatus::parse(&frame).unwrap();
            assert_eq!(status.kind, EVENT_MARTIAN_MADNESS);
            assert_eq!((status.wave, status.kills), (1, 0));
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn boss_hazard_publishes_player_hp() {
    let mut server = server();
    server
        .game_mut()
        .add_player(0, Player::new(500.0, 5.0 * TILE - 42.0));
    let (mut client, handle) = connect(&mut server);
    server.tick(0.0).unwrap(); // baseline HP

    server
        .game_mut()
        .add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    server
        .game_mut()
        .add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 150));
    server.game_mut().tick(1.0 / 60.0);
    server.game_mut().tick(1.0 / 60.0);
    for _ in 0..181 {
        server.game_mut().tick(1.0 / 60.0);
    }
    let hazard = *server.game().hazards().first().unwrap();
    server
        .game_mut()
        .player_mut(0)
        .unwrap()
        .set_position(hazard.x, hazard.y);
    server.tick(1.0 / 60.0).unwrap();

    let mut found = false;
    for _ in 0..20 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.id == 16 {
            let hp = PlayerHp::parse(&frame).unwrap();
            assert!(hp.hp < hp.max_hp);
            found = true;
            break;
        }
    }
    assert!(found);
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn boss_hazard_is_published_as_a_server_projectile() {
    let mut server = server();
    server
        .game_mut()
        .add_player(0, Player::new(500.0, 5.0 * TILE - 42.0));
    let (mut client, handle) = connect(&mut server);
    server
        .game_mut()
        .add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    server
        .game_mut()
        .add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 150));
    server.game_mut().tick(1.0 / 60.0);
    server.game_mut().tick(1.0 / 60.0);
    for _ in 0..181 {
        server.game_mut().tick(1.0 / 60.0);
    }
    server.tick(1.0 / 60.0).unwrap();

    let mut found = false;
    for _ in 0..40 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if let Ok(spawn) = ProjectileSpawn::parse(&frame) {
            assert_eq!(spawn.owner, 255, "hazards are server-owned");
            assert!(spawn.id < 0, "hazard ids stay negative");
            found = true;
            break;
        }
    }
    assert!(found, "hazard was not published");
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn two_clients_receive_a_server_side_spawn() {
    let mut server = server();
    let (mut first, first_handle) = connect(&mut server);
    let (mut second, second_handle) = connect(&mut server);

    server
        .spawn_npc(Npc::slime(2, 100.0, 5.0 * TILE - 18.0))
        .unwrap();
    for client in [&mut first, &mut second] {
        let frame = read_frame(client).unwrap().unwrap();
        let npc = NpcSync::parse(&frame).unwrap();
        assert_eq!(npc.net_id, 2);
    }

    server.tick(0.1).unwrap();
    for client in [&mut first, &mut second] {
        let frame = read_frame(client).unwrap().unwrap();
        assert_eq!(NpcSync::parse(&frame).unwrap().net_id, 2);
    }

    drop(first);
    drop(second);
    first_handle.join().unwrap().unwrap();
    second_handle.join().unwrap().unwrap();
}

#[test]
fn world_time_is_published() {
    use terraria_net::time_sync::TimeSync;

    let mut server = server();
    let (mut client, handle) = connect(&mut server);
    // GameState clamps dt to 0.25, so accumulate past one second.
    for _ in 0..5 {
        server.tick(0.25).unwrap();
    }
    let mut found = false;
    for _ in 0..10 {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if let Ok(time) = TimeSync::parse(&frame) {
            assert!(time.time >= 1.0);
            found = true;
            break;
        }
    }
    assert!(found, "time was not published");
    drop(client);
    handle.join().unwrap().unwrap();
}
