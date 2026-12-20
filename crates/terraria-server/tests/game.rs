//! Authoritative simulation tests.

use terraria_core::Tile;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::Npc;
use terraria_entities::player::Player;
use terraria_entities::projectile::Projectile;
use terraria_net::npc_sync::NpcSync;
use terraria_server::GameState;
use terraria_world::world::World;

const DT: f32 = 1.0 / 60.0;
const TILE: f32 = 16.0;

fn world_with_floor() -> World {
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
    world
}

fn state() -> GameState {
    GameState::new(world_with_floor(), TileRegistry::new(true))
}

#[test]
fn slime_moves_toward_the_player() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    let slime = game.add_npc(Npc::slime(2, 50.0, 5.0 * TILE - 18.0));
    let start = game.npcs()[slime].x();
    for _ in 0..120 {
        game.tick(DT);
    }
    assert!(game.npcs()[slime].x() > start + 20.0);
}

#[test]
fn contact_damages_the_player() {
    let mut game = state();
    game.add_player(0, Player::new(100.0, 100.0));
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    game.tick(DT);
    assert!(game.player(0).unwrap().life() < 100);
}

#[test]
fn projectile_kills_an_npc() {
    let mut game = state();
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 50));
    game.tick(DT);
    assert!(game.npcs().is_empty());
}

#[test]
fn player_settles_on_the_floor() {
    let mut game = state();
    game.add_player(0, Player::new(100.0, 0.0));
    for _ in 0..180 {
        game.tick(DT);
    }
    let player = game.player(0).unwrap();
    assert!(player.on_ground());
    assert!(player.y() + player.height() <= 5.0 * TILE + 0.01);
}

#[test]
fn npc_snapshot_roundtrips() {
    let mut game = state();
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    let snapshots = game.npc_snapshots();
    assert_eq!(snapshots.len(), 1);
    let parsed = NpcSync::parse(&snapshots[0].to_frame()).unwrap();
    assert_eq!(parsed.npc_id, 2);
    assert_eq!(parsed.x, 100.0);
}

#[test]
fn npc_death_spawns_loot() {
    let mut game = state();
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 50));
    game.tick(DT);
    assert!(game.npcs().is_empty());
    assert_eq!(game.drops().len(), 1);
    assert_eq!(game.drops()[0].item().item, 3);
    let snapshots = game.item_snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].net_id, 3);
}

#[test]
fn boss_reaches_phase_two_after_damage() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 150));
    game.tick(DT);
    game.tick(DT);
    assert!(game.npcs().iter().any(|npc| npc.boss_phase() == Some(2)));
}

#[test]
fn players_can_leave() {
    let mut game = state();
    game.add_player(3, Player::new(10.0, 10.0));
    assert_eq!(game.player_count(), 1);
    assert!(game.remove_player(3).is_some());
    assert_eq!(game.player_count(), 0);
}
