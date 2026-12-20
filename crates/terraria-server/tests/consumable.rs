//! TCP: a consumable use heals the server player and publishes HP/buffs.

use std::thread;
use std::time::{Duration, Instant};

use terraria_core::Tile;
use terraria_entities::buffs::BuffKind;
use terraria_entities::collision::TileRegistry;
use terraria_entities::item::ItemStack;
use terraria_entities::player::Player;
use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::consumable_use::ConsumableUse;
use terraria_net::server::ServerConfig;
use terraria_net::session::SessionRegistry;
use terraria_server::game::InvasionKind;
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
    let mut game = GameState::new(world, TileRegistry::new(true));
    let mut player = Player::new(100.0, 5.0 * 16.0 - 42.0);
    player.take_damage(60);
    game.add_player(0, player);
    game.inventory_mut(0).unwrap().replace(
        vec![
            Some(ItemStack { item: 16, stack: 2 }),
            Some(ItemStack { item: 18, stack: 1 }),
            Some(ItemStack { item: 23, stack: 1 }),
            Some(ItemStack { item: 24, stack: 1 }),
            Some(ItemStack { item: 25, stack: 1 }),
            Some(ItemStack { item: 44, stack: 1 }),
        ],
        0,
    );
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
        game,
    )
    .unwrap()
}

#[test]
fn a_consumable_use_heals_the_server_player() {
    let mut server = server();
    // Baseline HP (40) and the empty buff list before the potion.
    server.tick(0.0).unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();

    sender.send_consumable(&ConsumableUse { item: 16 }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut healed = false;
    let mut buffed = false;
    while !healed || !buffed {
        server.tick(DT).unwrap();
        loop {
            match receiver.recv_timeout(Duration::from_millis(20)) {
                Ok(ServerMessage::PlayerHp(hp)) if hp.hp == 90 => healed = true,
                Ok(ServerMessage::Buffs(sync)) => {
                    buffed = sync
                        .buffs
                        .iter()
                        .any(|buff| buff.kind == BuffKind::Regeneration.id());
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        assert!(Instant::now() < deadline, "potion effect was not published");
    }
    assert_eq!(server.game().player(0).unwrap().life(), 90);
    assert_eq!(
        server.game().inventory(0).unwrap().count(16),
        1,
        "one potion consumed"
    );

    while receiver.recv_timeout(Duration::from_millis(100)).is_ok() {}
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}

#[test]
fn a_pumpkin_moon_medallion_starts_the_event() {
    let mut server = server();
    server.tick(0.0).unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    sender.send_consumable(&ConsumableUse { item: 23 }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().invasion().is_none() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "Pumpkin Moon did not start");
    }
    let invasion = server.game().invasion().unwrap();
    assert_eq!(invasion.kind, InvasionKind::PumpkinMoon);
    assert_eq!(invasion.wave, 1);
    assert_eq!(server.game().inventory(0).unwrap().count(23), 0);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}

#[test]
fn a_naughty_present_starts_the_frost_moon() {
    let mut server = server();
    server.tick(0.0).unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    sender.send_consumable(&ConsumableUse { item: 24 }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().invasion().is_none() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "Frost Moon did not start");
    }
    let invasion = server.game().invasion().unwrap();
    assert_eq!(invasion.kind, InvasionKind::FrostMoon);
    assert_eq!(invasion.wave, 1);
    assert_eq!(server.game().inventory(0).unwrap().count(24), 0);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}

#[test]
fn a_pirate_map_starts_the_pirate_invasion() {
    let mut server = server();
    server.tick(0.0).unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    sender.send_consumable(&ConsumableUse { item: 25 }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().invasion().is_none() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "Pirate Invasion did not start");
    }
    let invasion = server.game().invasion().unwrap();
    assert_eq!(invasion.kind, InvasionKind::Pirate);
    assert_eq!(invasion.wave, 1);
    assert_eq!(server.game().inventory(0).unwrap().count(25), 0);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}

#[test]
fn a_martian_beacon_starts_martian_madness() {
    let mut server = server();
    server.tick(0.0).unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    sender.send_consumable(&ConsumableUse { item: 44 }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().invasion().is_none() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "Martian Madness did not start");
    }
    let invasion = server.game().invasion().unwrap();
    assert_eq!(invasion.kind, InvasionKind::MartianMadness);
    assert_eq!(invasion.wave, 1);
    assert_eq!(server.game().inventory(0).unwrap().count(44), 0);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}

#[test]
fn a_goblin_standard_starts_an_invasion() {
    let mut server = server();
    server.tick(0.0).unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, _receiver) = client.into_split().unwrap();

    sender.send_consumable(&ConsumableUse { item: 18 }).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    while server.game().invasion().is_none() {
        server.tick(DT).unwrap();
        assert!(Instant::now() < deadline, "invasion did not start");
    }
    assert_eq!(server.game().invasion().unwrap().wave, 1);
    assert_eq!(server.game().inventory(0).unwrap().count(18), 0);

    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
