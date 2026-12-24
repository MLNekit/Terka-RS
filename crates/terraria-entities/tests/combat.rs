//! NPC, projectile and damage tests.

use terraria_core::{LiquidKind, Tile};
use terraria_entities::buffs::BuffKind;
use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::{Npc, NpcType};
use terraria_entities::player::{Input, Player};
use terraria_entities::projectile::{Projectile, ProjectileType};
use terraria_world::edits::place_wall;
use terraria_world::world::World;

const DT: f32 = 1.0 / 60.0;
const TILE: f32 = 16.0;

fn registry() -> TileRegistry {
    TileRegistry::new(true)
}

fn floor(world: &mut World, y: usize) {
    for x in 0..world.width() {
        world.set_tile(
            x,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
}

#[test]
fn npc_falls_and_lands() {
    let mut world = World::new(10, 10).unwrap();
    floor(&mut world, 5);
    let mut npc = Npc::new(1, TILE * 2.0, 0.0, 18.0, 18.0, 50, 10);
    for _ in 0..180 {
        npc.update(DT, &world, &registry());
    }
    assert!(npc.on_ground());
    assert!(npc.y() + npc.height() <= 5.0 * TILE + 0.01);
}

#[test]
fn npc_stops_at_a_wall() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    for y in 0..world.height() {
        world.set_tile(
            6,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut npc = Npc::new(1, TILE * 4.0, 4.0 * TILE, 18.0, 18.0, 50, 10);
    for _ in 0..300 {
        npc.update(DT, &world, &registry());
    }
    assert!(npc.x() + npc.width() <= 6.0 * TILE + 0.01);
}

#[test]
fn contact_damage_respects_i_frames() {
    let mut player = Player::new(100.0, 100.0);
    let npc = Npc::new(1, 100.0, 100.0, 18.0, 18.0, 50, 12);
    assert!(npc.damage_player(&mut player));
    assert_eq!(player.life(), 88);
    assert!(!npc.damage_player(&mut player));
    assert_eq!(player.life(), 88);
}

#[test]
fn projectile_damages_and_consumes_itself() {
    let mut npc = Npc::new(1, 100.0, 100.0, 18.0, 18.0, 50, 10);
    let mut projectile = Projectile::new(100.0, 100.0, 0.0, 0.0, 30);
    assert!(projectile.hit_npc(&mut npc));
    assert_eq!(npc.life(), 20);
    assert!(!projectile.active());
}

#[test]
fn projectile_stops_on_a_wall() {
    let mut world = World::new(10, 10).unwrap();
    world.set_tile(
        1,
        0,
        Tile {
            block: 1,
            ..Tile::default()
        },
    );
    let mut projectile = Projectile::new(0.0, 0.0, 500.0, 0.0, 10);
    projectile.update(0.1, &world, &registry());
    assert!(!projectile.active());
}

#[test]
fn projectile_expires_after_its_lifetime() {
    let world = World::new(100, 100).unwrap();
    let mut projectile = Projectile::new(50.0, 50.0, 0.0, 0.0, 10);
    for _ in 0..13 {
        projectile.update(0.25, &world, &registry());
    }
    assert!(!projectile.active());
}

#[test]
fn slime_hops_toward_the_player() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let mut slime = Npc::slime(2, 5.0 * TILE, 5.0 * TILE - 18.0);
    let start = slime.x();
    for _ in 0..240 {
        slime.update_toward(DT, &world, &registry(), Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(slime.x() > start + TILE);
}

#[test]
fn slime_does_not_cross_a_wall() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    for y in 0..world.height() {
        world.set_tile(
            7,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut slime = Npc::slime(2, 5.0 * TILE, 5.0 * TILE - 18.0);
    for _ in 0..240 {
        slime.update_toward(DT, &world, &registry(), Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(slime.x() + slime.width() <= 7.0 * TILE + 0.01);
}

#[test]
fn slime_carries_loot() {
    let slime = Npc::slime(2, 0.0, 0.0);
    assert_ne!(slime.loot(), []);
}

#[test]
fn flying_npc_chases_without_gravity() {
    let world = World::new(20, 20).unwrap();
    let mut eye = Npc::demon_eye(3, 10.0, 10.0);
    for _ in 0..30 {
        eye.update_toward(DT, &world, &registry(), Some((200.0, 20.0)));
    }
    assert!(eye.x() > 30.0);
    assert!((eye.y() - 10.0).abs() < 0.01);
}

#[test]
fn boss_hovers_above_the_player() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::eye_of_cthulhu(4, 100.0, 300.0);
    for _ in 0..60 {
        boss.update_toward(DT, &world, &registry(), Some((300.0, 500.0)));
    }
    let center_x = boss.x() + boss.width() / 2.0;
    let center_y = boss.y() + boss.height() / 2.0;
    assert!(center_y < 500.0);
    assert!((center_x - 300.0).abs() < 80.0);
    assert!((center_y - 340.0).abs() < 60.0);
}

#[test]
fn boss_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::eye_of_cthulhu(4, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(141);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn boss_charges_faster_than_it_hovers() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::eye_of_cthulhu(4, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((300.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 200.0);
}

#[test]
fn king_slime_hops_toward_the_player() {
    let mut world = World::new(40, 10).unwrap();
    floor(&mut world, 5);
    let mut boss = Npc::king_slime(5, 100.0, 5.0 * TILE - 98.0);
    for _ in 0..240 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 5.0 * TILE)));
    }
    assert!(boss.x() > 120.0);
}

#[test]
fn king_slime_enters_phase_two() {
    let world = World::new(40, 10).unwrap();
    let mut boss = Npc::king_slime(5, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(1001);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 100.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn king_slime_teleports_when_far() {
    let mut world = World::new(200, 20).unwrap();
    floor(&mut world, 10);
    let mut boss = Npc::king_slime(5, 100.0, 10.0 * TILE - 98.0);
    for _ in 0..180 {
        boss.update_toward(DT, &world, &registry(), Some((1500.0, 10.0 * TILE)));
    }
    assert!((boss.x() - 1500.0).abs() < 800.0);
}

#[test]
fn npc_dies_at_zero_life() {
    let mut npc = Npc::new(1, 0.0, 0.0, 18.0, 18.0, 20, 5);
    assert!(npc.take_damage(20));
    assert!(!npc.active());
    assert_eq!(npc.life(), 0);
}

#[test]
fn zombie_chases_the_player() {
    let mut world = World::new(60, 10).unwrap();
    floor(&mut world, 5);
    let mut zombie = Npc::zombie(9, 100.0, 5.0 * TILE - 40.0);
    for _ in 0..240 {
        zombie.update_toward(DT, &world, &registry(), Some((500.0, 5.0 * TILE)));
    }
    assert!(zombie.x() > 120.0);
}

#[test]
fn skeleton_chases_and_jumps_over_a_wall() {
    let mut world = World::new(60, 12).unwrap();
    floor(&mut world, 10);
    for y in 8..10 {
        world.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut skeleton = Npc::skeleton(1, 100.0, 10.0 * TILE - 40.0);
    for _ in 0..600 {
        skeleton.update_toward(DT, &world, &registry(), Some((500.0, 10.0 * TILE)));
    }
    assert!(skeleton.x() > 20.0 * TILE, "stuck at {}", skeleton.x());
}

#[test]
fn skeleton_defense_halves_damage() {
    let mut skeleton = Npc::skeleton(1, 0.0, 0.0);
    assert_eq!(skeleton.defense(), 8);
    assert!(!skeleton.take_damage(10));
    // 10 - 8/2 = 6.
    assert_eq!(skeleton.life(), 54);
}

#[test]
fn skeleton_archer_stats_match_the_original() {
    let archer = Npc::skeleton_archer(1, 0.0, 0.0);
    assert_eq!(archer.life(), 210);
    assert_eq!(archer.defense(), 14);
    assert_eq!(archer.contact_damage(), 45);
    let kind = NpcType::from_id(95).expect("archer id");
    assert_eq!(kind, NpcType::SkeletonArcher);
    assert_eq!(kind.name(), "Skeleton Archer");
}

#[test]
fn skeleton_archer_shoots_only_with_line_of_sight() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut archer = Npc::skeleton_archer(1, 100.0, 100.0);
    let target = (300.0, 100.0);
    for _ in 0..60 {
        archer.update_toward(DT, &world, &registry, Some(target));
    }
    assert!(archer.take_ranged_attack());
    // The shot consumed the cooldown.
    assert!(!archer.take_ranged_attack());

    let mut walled = World::new(60, 20).unwrap();
    for y in 0..20 {
        walled.set_tile(
            12,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut blocked = Npc::skeleton_archer(2, 100.0, 100.0);
    for _ in 0..60 {
        blocked.update_toward(DT, &walled, &registry, Some(target));
    }
    assert!(!blocked.take_ranged_attack());
}

#[test]
fn the_archer_resists_part_of_the_knockback() {
    let mut archer = Npc::skeleton_archer(1, 0.0, 0.0);
    archer.apply_knockback(100.0, 0.0, 0.2);
    // 45% resistance leaves 55% of the push.
    assert!((archer.vx() - 55.0).abs() < 0.001);
    assert!(archer.knockback_timer() > 0.0);
    // A plain skeleton takes the full push.
    let mut skeleton = Npc::skeleton(2, 0.0, 0.0);
    skeleton.apply_knockback(100.0, 0.0, 0.2);
    assert!((skeleton.vx() - 100.0).abs() < 0.001);
}

#[test]
fn hitting_the_archer_resets_its_draw() {
    let mut archer = Npc::skeleton_archer(1, 0.0, 0.0);
    archer.take_damage(1);
    assert!(!archer.take_ranged_attack());
}

#[test]
fn dark_caster_stats_match_the_original() {
    let caster = Npc::dark_caster(1, 0.0, 0.0);
    assert_eq!(caster.life(), 50);
    assert_eq!(caster.defense(), 2);
    assert_eq!(caster.contact_damage(), 20);
    let kind = NpcType::from_id(96).expect("caster id");
    assert_eq!(kind, NpcType::DarkCaster);
    assert_eq!(kind.name(), "Dark Caster");
}

#[test]
fn the_dark_caster_casts_three_times_then_blinks() {
    let mut world = World::new(120, 40).unwrap();
    let floor_y: u16 = 30;
    for x in 0..world.width() {
        world.set_tile(
            x,
            usize::from(floor_y),
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
        for y in 0..usize::from(floor_y) {
            place_wall(&mut world, x, y, 7);
        }
    }
    let registry = TileRegistry::new(true);
    let mut caster = Npc::dark_caster(1, 100.0, f32::from(floor_y) * TILE - 40.0);
    let target = (500.0, f32::from(floor_y) * TILE - 20.0);
    for cast in 0..3 {
        let mut shot = false;
        for _ in 0..200 {
            caster.update_toward(DT, &world, &registry, Some(target));
            if caster.take_ranged_attack() {
                shot = true;
                break;
            }
        }
        assert!(shot, "cast {cast} never fired");
    }
    let before = (caster.x(), caster.y());
    for _ in 0..200 {
        caster.update_toward(DT, &world, &registry, Some(target));
        if (caster.x() - before.0).abs() > 0.5 || (caster.y() - before.1).abs() > 0.5 {
            break;
        }
    }
    let (x, y) = (caster.x(), caster.y());
    assert!(
        (x - before.0).abs() > 0.5 || (y - before.1).abs() > 0.5,
        "did not blink"
    );
    let center = (x + caster.width() / 2.0, y + caster.height() / 2.0);
    // Inside the original's 41x41 tile square around the target.
    assert!(
        (center.0 - target.0).abs() <= 21.5 * TILE,
        "x outside the square: {center:?}"
    );
    assert!(
        (center.1 - target.1).abs() <= 21.5 * TILE,
        "y outside the square: {center:?}"
    );
    // At least four tiles away from the target.
    let (dx, dy) = (center.0 - target.0, center.1 - target.1);
    assert!(
        dx * dx + dy * dy >= (4.0 * TILE).powi(2) - 0.01,
        "too close: {center:?}"
    );
    // The caster must stand on solid ground.
    let column = (center.0 / TILE) as usize;
    let feet = ((y + caster.height()) / TILE) as usize;
    assert!(
        matches!(world.tile(column, feet), Some(tile) if tile.is_active()),
        "no support under {center:?}"
    );
}

#[test]
fn the_dark_caster_does_not_blink_outside_the_dungeon() {
    let mut world = World::new(120, 40).unwrap();
    floor(&mut world, 30);
    let registry = TileRegistry::new(true);
    let mut caster = Npc::dark_caster(1, 100.0, 30.0 * TILE - 40.0);
    let target = (500.0, 30.0 * TILE - 20.0);
    for _ in 0..3 {
        for _ in 0..200 {
            caster.update_toward(DT, &world, &registry, Some(target));
            if caster.take_ranged_attack() {
                break;
            }
        }
    }
    let before = (caster.x(), caster.y());
    for _ in 0..400 {
        caster.update_toward(DT, &world, &registry, Some(target));
        let _ = caster.take_ranged_attack();
    }
    assert!(
        (caster.x() - before.0).abs() < 0.5 && (caster.y() - before.1).abs() < 0.5,
        "blinked without dungeon walls"
    );
}

#[test]
fn the_dark_caster_does_not_cast_out_of_range() {
    let world = World::new(400, 30).unwrap();
    let registry = TileRegistry::new(true);
    let mut caster = Npc::dark_caster(1, 100.0, 100.0);
    for _ in 0..120 {
        caster.update_toward(DT, &world, &registry, Some((3000.0, 100.0)));
        assert!(!caster.take_ranged_attack());
    }
}

#[test]
fn the_necromancer_blinks_then_fires_five_beams() {
    let mut world = World::new(120, 40).unwrap();
    let floor_y: u16 = 30;
    for x in 0..world.width() {
        world.set_tile(
            x,
            usize::from(floor_y),
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
        for y in 0..usize::from(floor_y) {
            place_wall(&mut world, x, y, 7);
        }
    }
    let registry = TileRegistry::new(true);
    let start = (100.0, f32::from(floor_y) * TILE - 40.0);
    let mut mage = Npc::necromancer(1, start.0, start.1);
    assert_eq!(mage.life(), 300);
    assert_eq!(mage.defense(), 18);
    assert_eq!(mage.contact_damage(), 50);
    let target = (500.0, f32::from(floor_y) * TILE - 20.0);
    // The original blinks immediately on spawn.
    mage.update_toward(DT, &world, &registry, Some(target));
    assert!(
        (mage.x() - start.0).abs() > 0.5 || (mage.y() - start.1).abs() > 0.5,
        "did not blink on spawn"
    );
    let center = (
        mage.x() + mage.width() / 2.0,
        mage.y() + mage.height() / 2.0,
    );
    let (dx, dy) = (center.0 - target.0, center.1 - target.1);
    assert!(
        dx * dx + dy * dy >= (5.0 * TILE).powi(2) - 0.01,
        "too close: {center:?}"
    );
    // Five beams within six seconds, then silence until the next teleport.
    let mut shots = 0;
    for _ in 0..360 {
        mage.update_toward(DT, &world, &registry, Some(target));
        if mage.take_ranged_attack() {
            shots += 1;
        }
    }
    assert_eq!(shots, 5);
}

#[test]
fn the_hoplite_throws_a_javelin_only_in_range() {
    let mut world = World::new(80, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut hoplite = NpcType::Hoplite.spawn(100.0, 15.0 * TILE - 40.0);
    assert_eq!(hoplite.life(), 70);
    assert_eq!(hoplite.defense(), 10);
    assert_eq!(hoplite.contact_damage(), 22);
    let target = (300.0, 15.0 * TILE - 20.0);
    let mut thrown = 0;
    for _ in 0..240 {
        hoplite.update_toward(DT, &world, &registry, Some(target));
        if hoplite.take_ranged_attack() {
            thrown += 1;
        }
    }
    assert!(thrown >= 1, "never threw a javelin");
    // Far away there is no attack.
    let far = (2000.0, 15.0 * TILE - 20.0);
    let mut far_thrown = 0;
    for _ in 0..240 {
        hoplite.update_toward(DT, &world, &registry, Some(far));
        if hoplite.take_ranged_attack() {
            far_thrown += 1;
        }
    }
    assert_eq!(far_thrown, 0);
}

#[test]
fn the_granite_elemental_floats_toward_its_target() {
    let world = World::new(60, 30).unwrap();
    let registry = TileRegistry::new(true);
    let mut elemental = NpcType::GraniteElemental.spawn(100.0, 200.0);
    assert_eq!(elemental.life(), 40);
    assert_eq!(elemental.defense(), 8);
    assert_eq!(elemental.contact_damage(), 24);
    let target = (500.0, 200.0);
    for _ in 0..120 {
        elemental.update_toward(DT, &world, &registry, Some(target));
    }
    // It flies toward the target instead of falling.
    assert!(elemental.x() > 100.0, "did not approach: {}", elemental.x());
    let center_y = elemental.y() + elemental.height() / 2.0;
    assert!((center_y - target.1).abs() < 10.0, "off target: {center_y}");
}

#[test]
fn the_cursed_skull_dashes_through_blocks() {
    let mut world = World::new(60, 30).unwrap();
    for y in 0..30 {
        world.set_tile(
            20,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let registry = TileRegistry::new(true);
    let mut skull = NpcType::CursedSkull.spawn(100.0, 200.0);
    assert_eq!(skull.life(), 40);
    assert_eq!(skull.defense(), 6);
    assert_eq!(skull.contact_damage(), 35);
    let target = (400.0, 200.0);
    let mut crossed = false;
    for _ in 0..900 {
        skull.update_toward(DT, &world, &registry, Some(target));
        if skull.x() > 20.0 * TILE {
            crossed = true;
            break;
        }
    }
    assert!(crossed, "blocked at x={}", skull.x());
}

#[test]
fn cursed_blocks_item_use() {
    let mut player = Player::new(0.0, 0.0);
    assert!(player.can_use_items());
    player.buffs_mut().apply(BuffKind::Cursed, 4.0);
    assert!(!player.can_use_items());
}

#[test]
fn the_ice_elemental_hovers_and_shoots() {
    let mut world = World::new(80, 30).unwrap();
    floor(&mut world, 20);
    let registry = TileRegistry::new(true);
    let mut elemental = NpcType::IceElemental.spawn(100.0, 20.0 * TILE - 54.0);
    assert_eq!(elemental.life(), 200);
    assert_eq!(elemental.defense(), 20);
    assert_eq!(elemental.contact_damage(), 55);
    let start_y = elemental.y();
    let target = (400.0, 20.0 * TILE - 30.0);
    let mut shots = 0;
    for _ in 0..240 {
        elemental.update_toward(DT, &world, &registry, Some(target));
        if elemental.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never shot a frost blast");
    // It rises to hover above the ground instead of falling onto it.
    assert!(
        elemental.y() < start_y - 10.0,
        "did not hover: {}",
        elemental.y()
    );
}

#[test]
fn the_pigron_phases_through_blocks() {
    let mut world = World::new(60, 30).unwrap();
    for y in 0..30 {
        world.set_tile(
            20,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let registry = TileRegistry::new(true);
    let mut pigron = NpcType::PigronCorruption.spawn(100.0, 200.0);
    assert_eq!(pigron.life(), 210);
    assert_eq!(pigron.defense(), 16);
    assert_eq!(pigron.contact_damage(), 70);
    let target = (500.0, 200.0);
    let mut crossed = false;
    for _ in 0..600 {
        pigron.update_toward(DT, &world, &registry, Some(target));
        if pigron.x() > 20.0 * TILE {
            crossed = true;
            break;
        }
    }
    assert!(crossed, "did not phase: x={}", pigron.x());
}

#[test]
fn the_paladin_throws_hammers() {
    let mut world = World::new(80, 30).unwrap();
    floor(&mut world, 20);
    let registry = TileRegistry::new(true);
    let mut paladin = NpcType::Paladin.spawn(100.0, 20.0 * TILE - 62.0);
    assert_eq!(paladin.life(), 5000);
    assert_eq!(paladin.defense(), 50);
    assert_eq!(paladin.contact_damage(), 100);
    let target = (400.0, 20.0 * TILE - 20.0);
    let mut thrown = 0;
    for _ in 0..240 {
        paladin.update_toward(DT, &world, &registry, Some(target));
        if paladin.take_ranged_attack() {
            thrown += 1;
        }
    }
    assert!(thrown >= 1, "never threw a hammer");
}

#[test]
fn bone_lee_is_a_fast_fighter() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut lee = NpcType::BoneLee.spawn(100.0, 15.0 * TILE - 48.0);
    assert_eq!(lee.life(), 1000);
    assert_eq!(lee.defense(), 42);
    assert_eq!(lee.contact_damage(), 90);
    let target = (700.0, 15.0 * TILE - 20.0);
    let start = lee.x();
    for _ in 0..120 {
        lee.update_toward(DT, &world, &registry, Some(target));
    }
    assert!(lee.x() - start > 150.0, "moved only {}", lee.x() - start);
}

#[test]
fn the_giant_shelly_rolls_at_the_target() {
    let mut world = World::new(80, 30).unwrap();
    floor(&mut world, 20);
    let registry = TileRegistry::new(true);
    let mut shelly = NpcType::GiantShelly.spawn(100.0, 20.0 * TILE - 30.0);
    assert_eq!(shelly.life(), 50);
    assert_eq!(shelly.defense(), 12);
    assert_eq!(shelly.contact_damage(), 16);
    let target = (400.0, 20.0 * TILE - 20.0);
    let mut rolled = false;
    for _ in 0..600 {
        shelly.update_toward(DT, &world, &registry, Some(target));
        if shelly.defense() == 24 {
            rolled = true;
            assert_eq!(shelly.contact_damage(), 24);
            assert!(shelly.frame_override().is_some());
            break;
        }
    }
    assert!(rolled, "never rolled");
    // A hit cancels the roll.
    shelly.take_damage(1);
    shelly.update_toward(DT, &world, &registry, Some(target));
    assert_eq!(shelly.defense(), 12);
}

#[test]
fn the_diabolist_blinks_and_casts_three_bolts() {
    let mut world = World::new(120, 40).unwrap();
    let floor_y: u16 = 30;
    for x in 0..world.width() {
        world.set_tile(
            x,
            usize::from(floor_y),
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
        for y in 0..usize::from(floor_y) {
            place_wall(&mut world, x, y, 7);
        }
    }
    let registry = TileRegistry::new(true);
    let start = (100.0, f32::from(floor_y) * TILE - 40.0);
    let mut mage = Npc::diabolist(1, start.0, start.1, false);
    assert_eq!(mage.life(), 200);
    assert_eq!(mage.defense(), 12);
    assert_eq!(mage.contact_damage(), 50);
    let target = (500.0, f32::from(floor_y) * TILE - 20.0);
    mage.update_toward(DT, &world, &registry, Some(target));
    assert!(
        (mage.x() - start.0).abs() > 0.5 || (mage.y() - start.1).abs() > 0.5,
        "did not blink on spawn"
    );
    let mut shots = 0;
    for _ in 0..360 {
        mage.update_toward(DT, &world, &registry, Some(target));
        if mage.take_ranged_attack() {
            shots += 1;
        }
    }
    assert_eq!(shots, 3);
    // A hit forces the next teleport.
    let before = (mage.x(), mage.y());
    mage.take_damage(1);
    mage.update_toward(DT, &world, &registry, Some(target));
    assert!(
        (mage.x() - before.0).abs() > 0.5 || (mage.y() - before.1).abs() > 0.5,
        "did not blink after a hit"
    );
}

#[test]
fn the_angry_bones_family_matches_the_original() {
    let base = NpcType::AngryBones.spawn(0.0, 0.0);
    assert_eq!(
        (base.life(), base.contact_damage(), base.defense()),
        (80, 26, 8)
    );
    let big = NpcType::BigAngryBones.spawn(0.0, 0.0);
    assert_eq!(
        (big.life(), big.contact_damage(), big.defense()),
        (70, 34, 6)
    );
    let muscle = NpcType::BigMuscleBones.spawn(0.0, 0.0);
    assert_eq!(
        (muscle.life(), muscle.contact_damage(), muscle.defense()),
        (70, 28, 12)
    );
    let helmet = NpcType::BigHelmetBones.spawn(0.0, 0.0);
    assert_eq!(
        (helmet.life(), helmet.contact_damage(), helmet.defense()),
        (120, 24, 14)
    );
}

#[test]
fn the_desert_spirit_blinks_and_casts_curses() {
    let mut world = World::new(120, 40).unwrap();
    floor(&mut world, 30);
    let registry = TileRegistry::new(true);
    let start = (100.0, 30.0 * TILE - 40.0);
    let mut spirit = NpcType::DesertSpirit.spawn(start.0, start.1);
    assert_eq!(spirit.life(), 220);
    assert_eq!(spirit.defense(), 20);
    assert_eq!(spirit.contact_damage(), 40);
    let target = (500.0, 30.0 * TILE - 20.0);
    spirit.update_toward(DT, &world, &registry, Some(target));
    assert!(
        (spirit.x() - start.0).abs() > 0.5 || (spirit.y() - start.1).abs() > 0.5,
        "did not blink on spawn"
    );
    let mut shots = 0;
    for _ in 0..360 {
        spirit.update_toward(DT, &world, &registry, Some(target));
        if spirit.take_ranged_attack() {
            shots += 1;
        }
    }
    // The last curse shares its tick with the next teleport, so it may or may
    // not leave.
    assert!((4..=5).contains(&shots), "fired {shots}");
}

#[test]
fn the_lamia_variants_match_the_original() {
    let light = NpcType::LamiaLight.spawn(0.0, 0.0);
    assert_eq!(
        (light.life(), light.contact_damage(), light.defense()),
        (350, 52, 28)
    );
    let dark = NpcType::LamiaDark.spawn(0.0, 0.0);
    assert_eq!(
        (dark.life(), dark.contact_damage(), dark.defense()),
        (350, 52, 28)
    );
    assert_ne!(NpcType::LamiaLight.name(), NpcType::LamiaDark.name());
}

#[test]
fn the_ghoul_variants_match_the_original() {
    let base = NpcType::Ghoul.spawn(0.0, 0.0);
    assert_eq!(
        (base.life(), base.contact_damage(), base.defense()),
        (180, 50, 26)
    );
    let vile = NpcType::VileGhoul.spawn(0.0, 0.0);
    assert_eq!(
        (vile.life(), vile.contact_damage(), vile.defense()),
        (250, 60, 30)
    );
    let tainted = NpcType::TaintedGhoul.spawn(0.0, 0.0);
    assert_eq!(
        (tainted.life(), tainted.contact_damage(), tainted.defense()),
        (220, 64, 32)
    );
    let dreamer = NpcType::DreamerGhoul.spawn(0.0, 0.0);
    assert_eq!(
        (dreamer.life(), dreamer.contact_damage(), dreamer.defense()),
        (300, 54, 32)
    );
}

#[test]
fn confused_reverses_horizontal_input() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut player = Player::new(100.0, 15.0 * TILE - 42.0);
    player.buffs_mut().apply(BuffKind::Confused, 5.0);
    let input = Input {
        right: true,
        ..Input::default()
    };
    for _ in 0..30 {
        player.update(DT, input, &world, &registry);
    }
    assert!(player.vx() < 0.0, "moved {}", player.vx());
}

#[test]
fn the_meteor_head_flies_through_blocks() {
    let mut world = World::new(60, 30).unwrap();
    for y in 0..30 {
        world.set_tile(
            20,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let registry = TileRegistry::new(true);
    let mut head = NpcType::MeteorHead.spawn(100.0, 200.0);
    assert_eq!(head.life(), 26);
    assert_eq!(head.defense(), 6);
    assert_eq!(head.contact_damage(), 40);
    let target = (500.0, 200.0);
    let mut crossed = false;
    for _ in 0..300 {
        head.update_toward(DT, &world, &registry, Some(target));
        if head.x() > 20.0 * TILE {
            crossed = true;
            break;
        }
    }
    assert!(crossed, "blocked at x={}", head.x());
}

#[test]
fn the_mummy_variants_match_the_original() {
    let base = NpcType::Mummy.spawn(0.0, 0.0);
    assert_eq!(
        (base.life(), base.contact_damage(), base.defense()),
        (130, 50, 16)
    );
    let dark = NpcType::DarkMummy.spawn(0.0, 0.0);
    assert_eq!(
        (dark.life(), dark.contact_damage(), dark.defense()),
        (180, 60, 18)
    );
    let light = NpcType::LightMummy.spawn(0.0, 0.0);
    assert_eq!(
        (light.life(), light.contact_damage(), light.defense()),
        (200, 55, 18)
    );
    let blood = NpcType::BloodMummy.spawn(0.0, 0.0);
    assert_eq!(
        (blood.life(), blood.contact_damage(), blood.defense()),
        (180, 60, 18)
    );
}

#[test]
fn the_ice_golem_fires_frost_beams() {
    let mut world = World::new(80, 30).unwrap();
    floor(&mut world, 20);
    let registry = TileRegistry::new(true);
    let mut golem = NpcType::IceGolem.spawn(100.0, 20.0 * TILE - 126.0);
    assert_eq!(golem.life(), 4000);
    assert_eq!(golem.defense(), 32);
    assert_eq!(golem.contact_damage(), 60);
    let target = (500.0, 20.0 * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..240 {
        golem.update_toward(DT, &world, &registry, Some(target));
        if golem.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never fired");
}

#[test]
fn the_crawdad_claw_boosts_contact_damage() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut crawdad = NpcType::Crawdad.spawn(100.0, 15.0 * TILE - 22.0);
    assert_eq!(crawdad.life(), 50);
    assert_eq!(crawdad.defense(), 6);
    assert_eq!(crawdad.contact_damage(), 28);
    let target = (
        crawdad.x() + crawdad.width() / 2.0 + 8.0,
        crawdad.y() + crawdad.height() / 2.0,
    );
    let mut boosted = false;
    for _ in 0..30 {
        crawdad.update_toward(DT, &world, &registry, Some(target));
        if crawdad.contact_damage() >= 42 {
            boosted = true;
            break;
        }
    }
    assert!(boosted, "no claw attack");
}

#[test]
fn the_sand_poacher_poisons_on_contact() {
    let mut world = World::new(40, 20).unwrap();
    floor(&mut world, 15);
    let poacher = NpcType::SandPoacher.spawn(100.0, 15.0 * TILE - 40.0);
    assert_eq!(poacher.life(), 320);
    assert_eq!(poacher.defense(), 24);
    assert_eq!(poacher.contact_damage(), 66);
    let mut player = Player::new(100.0, 15.0 * TILE - 42.0);
    assert!(poacher.damage_player(&mut player));
    assert!(player.buffs().is_active(BuffKind::AcidVenom));
}

#[test]
fn the_sand_elemental_flies_and_summons_storms() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut elemental = NpcType::SandElemental.spawn(100.0, 200.0);
    assert_eq!(elemental.life(), 5000);
    assert_eq!(elemental.defense(), 30);
    assert_eq!(elemental.contact_damage(), 40);
    let target = (500.0, 200.0);
    let mut volleys = 0;
    for _ in 0..300 {
        elemental.update_toward(DT, &world, &registry, Some(target));
        if elemental.take_ranged_attack() {
            volleys += 1;
        }
    }
    assert!(elemental.x() > 100.0, "did not approach");
    // It flies toward the target center instead of falling.
    assert!(elemental.y() < 200.0, "fell: {}", elemental.y());
    assert!(volleys >= 1, "never summoned a storm");
}

#[test]
fn the_ragged_caster_fires_nine_lost_souls() {
    let mut world = World::new(120, 40).unwrap();
    let floor_y: u16 = 30;
    for x in 0..world.width() {
        world.set_tile(
            x,
            usize::from(floor_y),
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
        for y in 0..usize::from(floor_y) {
            place_wall(&mut world, x, y, 7);
        }
    }
    let registry = TileRegistry::new(true);
    let mut mage = NpcType::RaggedCaster.spawn(100.0, f32::from(floor_y) * TILE - 40.0);
    assert_eq!(mage.life(), 400);
    assert_eq!(mage.defense(), 20);
    assert_eq!(mage.contact_damage(), 40);
    let target = (500.0, f32::from(floor_y) * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..480 {
        mage.update_toward(DT, &world, &registry, Some(target));
        if mage.take_ranged_attack() {
            shots += 1;
        }
    }
    assert_eq!(shots, 9);
}

#[test]
fn the_skeleton_commando_fires_rockets() {
    let mut world = World::new(80, 30).unwrap();
    floor(&mut world, 20);
    let registry = TileRegistry::new(true);
    let mut commando = NpcType::SkeletonCommando.spawn(100.0, 20.0 * TILE - 40.0);
    assert_eq!(commando.life(), 400);
    assert_eq!(commando.defense(), 28);
    assert_eq!(commando.contact_damage(), 60);
    let target = (500.0, 20.0 * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..180 {
        commando.update_toward(DT, &world, &registry, Some(target));
        if commando.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never fired");
}

#[test]
fn the_skeleton_sniper_fires() {
    let mut world = World::new(80, 30).unwrap();
    floor(&mut world, 20);
    let registry = TileRegistry::new(true);
    let mut sniper = NpcType::SkeletonSniper.spawn(100.0, 20.0 * TILE - 40.0);
    assert_eq!(sniper.life(), 400);
    assert_eq!(sniper.defense(), 28);
    assert_eq!(sniper.contact_damage(), 60);
    let target = (500.0, 20.0 * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..240 {
        sniper.update_toward(DT, &world, &registry, Some(target));
        if sniper.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never fired");
}

#[test]
fn the_tactical_skeleton_fires() {
    let mut world = World::new(80, 30).unwrap();
    floor(&mut world, 20);
    let registry = TileRegistry::new(true);
    let mut tactical = NpcType::TacticalSkeleton.spawn(100.0, 20.0 * TILE - 40.0);
    assert_eq!(tactical.life(), 400);
    assert_eq!(tactical.defense(), 28);
    assert_eq!(tactical.contact_damage(), 60);
    let target = (500.0, 20.0 * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..180 {
        tactical.update_toward(DT, &world, &registry, Some(target));
        if tactical.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never fired");
}

#[test]
fn the_antlion_charger_variants_match_the_original() {
    let small = NpcType::AntlionCharger.spawn(0.0, 0.0);
    assert_eq!(
        (small.life(), small.contact_damage(), small.defense()),
        (80, 25, 10)
    );
    let giant = NpcType::GiantAntlionCharger.spawn(0.0, 0.0);
    assert_eq!(
        (giant.life(), giant.contact_damage(), giant.defense()),
        (110, 38, 16)
    );
}

#[test]
fn the_salamander_spits_at_close_targets() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut salamander = NpcType::Salamander.spawn(100.0, 15.0 * TILE - 44.0);
    assert_eq!(salamander.life(), 65);
    assert_eq!(salamander.defense(), 10);
    assert_eq!(salamander.contact_damage(), 18);
    let target = (250.0, 15.0 * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..180 {
        salamander.update_toward(DT, &world, &registry, Some(target));
        if salamander.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never spat");
}

#[test]
fn the_giant_cursed_skull_casts_shadowflames() {
    let world = World::new(60, 30).unwrap();
    let registry = TileRegistry::new(true);
    let mut skull = NpcType::GiantCursedSkull.spawn(100.0, 200.0);
    assert_eq!(skull.life(), 400);
    assert_eq!(skull.defense(), 20);
    assert_eq!(skull.contact_damage(), 60);
    let target = (400.0, 200.0);
    let mut shots = 0;
    for _ in 0..150 {
        skull.update_toward(DT, &world, &registry, Some(target));
        if skull.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never cast");
}

#[test]
fn the_basilisk_matches_the_original() {
    let basilisk = NpcType::Basilisk.spawn(0.0, 0.0);
    assert_eq!(
        (
            basilisk.life(),
            basilisk.contact_damage(),
            basilisk.defense()
        ),
        (270, 65, 34)
    );
}

#[test]
fn the_dune_splicer_segments_match_the_original() {
    let head = NpcType::DuneSplicerHead.spawn(0.0, 0.0);
    assert_eq!(
        (head.life(), head.contact_damage(), head.defense()),
        (500, 58, 18)
    );
    let body = NpcType::DuneSplicerBody.spawn(0.0, 0.0);
    assert_eq!(
        (body.life(), body.contact_damage(), body.defense()),
        (500, 54, 28)
    );
    let tail = NpcType::DuneSplicerTail.spawn(0.0, 0.0);
    assert_eq!(
        (tail.life(), tail.contact_damage(), tail.defense()),
        (500, 50, 34)
    );
}

#[test]
fn the_antlion_swarmer_variants_match_the_original() {
    let small = NpcType::AntlionSwarmer.spawn(0.0, 0.0);
    assert_eq!(
        (small.life(), small.contact_damage(), small.defense()),
        (60, 29, 8)
    );
    let giant = NpcType::GiantAntlionSwarmer.spawn(0.0, 0.0);
    assert_eq!(
        (giant.life(), giant.contact_damage(), giant.defense()),
        (90, 34, 12)
    );
}

#[test]
fn the_tomb_crawler_segments_match_the_original() {
    let head = NpcType::TombCrawlerHead.spawn(0.0, 0.0);
    assert_eq!(
        (head.life(), head.contact_damage(), head.defense()),
        (60, 18, 0)
    );
    let body = NpcType::TombCrawlerBody.spawn(0.0, 0.0);
    assert_eq!(
        (body.life(), body.contact_damage(), body.defense()),
        (60, 7, 12)
    );
    let tail = NpcType::TombCrawlerTail.spawn(0.0, 0.0);
    assert_eq!(
        (tail.life(), tail.contact_damage(), tail.defense()),
        (60, 7, 14)
    );
}

#[test]
fn the_derpling_hops_toward_its_target() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut derpling = NpcType::Derpling.spawn(100.0, 15.0 * TILE - 62.0);
    assert_eq!(derpling.life(), 300);
    assert_eq!(derpling.defense(), 26);
    assert_eq!(derpling.contact_damage(), 80);
    let target = (600.0, 15.0 * TILE - 20.0);
    let start = derpling.x();
    let mut highest = derpling.y();
    for _ in 0..120 {
        derpling.update_toward(DT, &world, &registry, Some(target));
        highest = highest.min(derpling.y());
    }
    assert!(
        derpling.x() - start > 60.0,
        "moved only {}",
        derpling.x() - start
    );
    assert!(highest < 15.0 * TILE - 80.0, "never left the ground");
}

#[test]
fn the_herpling_matches_the_original() {
    let herpling = NpcType::Herpling.spawn(0.0, 0.0);
    assert_eq!(
        (
            herpling.life(),
            herpling.contact_damage(),
            herpling.defense()
        ),
        (220, 65, 26)
    );
}

#[test]
fn the_moth_matches_the_original() {
    let moth = NpcType::Moth.spawn(0.0, 0.0);
    assert_eq!(
        (moth.life(), moth.contact_damage(), moth.defense()),
        (1000, 70, 28)
    );
}

#[test]
fn the_bee_variants_match_the_original() {
    let bee = NpcType::Bee.spawn(0.0, 0.0);
    assert_eq!(
        (bee.life(), bee.contact_damage(), bee.defense()),
        (20, 20, 5)
    );
    let small = NpcType::SmallBee.spawn(0.0, 0.0);
    assert_eq!(
        (small.life(), small.contact_damage(), small.defense()),
        (10, 15, 2)
    );
}

#[test]
fn the_black_recluse_matches_the_original() {
    let recluse = NpcType::BlackRecluse.spawn(0.0, 0.0);
    assert_eq!(
        (recluse.life(), recluse.contact_damage(), recluse.defense()),
        (350, 90, 40)
    );
}

#[test]
fn the_jungle_creeper_matches_the_original() {
    let creeper = NpcType::JungleCreeper.spawn(0.0, 0.0);
    assert_eq!(
        (creeper.life(), creeper.contact_damage(), creeper.defense()),
        (400, 100, 28)
    );
}

#[test]
fn the_moss_hornet_matches_the_original() {
    let hornet = NpcType::MossHornet.spawn(0.0, 0.0);
    assert_eq!(
        (hornet.life(), hornet.contact_damage(), hornet.defense()),
        (220, 70, 22)
    );
}

#[test]
fn the_angry_trapper_matches_the_original() {
    let trapper = NpcType::AngryTrapper.spawn(0.0, 0.0);
    assert_eq!(
        (trapper.life(), trapper.contact_damage(), trapper.defense()),
        (300, 100, 30)
    );
}

#[test]
fn the_arapaima_matches_the_original() {
    let fish = NpcType::Arapaima.spawn(0.0, 0.0);
    assert_eq!(
        (fish.life(), fish.contact_damage(), fish.defense()),
        (200, 75, 30)
    );
}

#[test]
fn the_goldfish_variants_match_the_original() {
    let fish = NpcType::Goldfish.spawn(0.0, 0.0);
    assert_eq!((fish.life(), fish.contact_damage()), (5, 0));
    let corrupt = NpcType::CorruptGoldfish.spawn(0.0, 0.0);
    assert_eq!(
        (corrupt.life(), corrupt.contact_damage(), corrupt.defense()),
        (100, 30, 6)
    );
    let vicious = NpcType::ViciousGoldfish.spawn(0.0, 0.0);
    assert_eq!(
        (vicious.life(), vicious.contact_damage(), vicious.defense()),
        (110, 31, 7)
    );
}

#[test]
fn the_rune_wizard_blinks_and_casts_six_blasts() {
    let mut world = World::new(120, 40).unwrap();
    floor(&mut world, 30);
    let registry = TileRegistry::new(true);
    let start = (100.0, 30.0 * TILE - 56.0);
    let mut mage = NpcType::RuneWizard.spawn(start.0, start.1);
    assert_eq!(mage.life(), 600);
    assert_eq!(mage.defense(), 30);
    assert_eq!(mage.contact_damage(), 200);
    let target = (500.0, 30.0 * TILE - 20.0);
    for _ in 0..180 {
        mage.update_toward(DT, &world, &registry, Some(target));
    }
    assert!(
        (mage.x() - start.0).abs() > 0.5 || (mage.y() - start.1).abs() > 0.5,
        "did not blink"
    );
    let mut shots = 0;
    for _ in 0..600 {
        mage.update_toward(DT, &world, &registry, Some(target));
        if mage.take_ranged_attack() {
            shots += 1;
        }
    }
    assert_eq!(shots, 6);
}

#[test]
fn tim_blinks_and_casts_three_chaos_balls() {
    let mut world = World::new(120, 40).unwrap();
    floor(&mut world, 30);
    let registry = TileRegistry::new(true);
    let start = (100.0, 30.0 * TILE - 56.0);
    let mut mage = NpcType::Tim.spawn(start.0, start.1);
    assert_eq!(mage.life(), 200);
    assert_eq!(mage.defense(), 4);
    assert_eq!(mage.contact_damage(), 20);
    let target = (500.0, 30.0 * TILE - 20.0);
    for _ in 0..180 {
        mage.update_toward(DT, &world, &registry, Some(target));
    }
    assert!(
        (mage.x() - start.0).abs() > 0.5 || (mage.y() - start.1).abs() > 0.5,
        "did not blink"
    );
    let mut shots = 0;
    for _ in 0..330 {
        mage.update_toward(DT, &world, &registry, Some(target));
        if mage.take_ranged_attack() {
            shots += 1;
        }
    }
    assert_eq!(shots, 3);
}

#[test]
fn the_pufferfish_matches_the_original() {
    let fish = NpcType::Pufferfish.spawn(0.0, 0.0);
    assert_eq!(
        (fish.life(), fish.contact_damage(), fish.defense()),
        (5, 0, 0)
    );
}

#[test]
fn the_angler_fish_matches_the_original() {
    let fish = NpcType::AnglerFish.spawn(0.0, 0.0);
    assert_eq!(
        (fish.life(), fish.contact_damage(), fish.defense()),
        (90, 80, 22)
    );
}

#[test]
fn bleeding_blocks_regeneration() {
    let mut world = World::new(40, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut player = Player::new(100.0, 15.0 * TILE - 42.0);
    player.take_damage(20);
    player.buffs_mut().apply(BuffKind::Regeneration, 10.0);
    player.buffs_mut().apply(BuffKind::Bleeding, 10.0);
    let before = player.life();
    for _ in 0..60 {
        player.update(DT, Input::default(), &world, &registry);
    }
    assert_eq!(player.life(), before, "regenerated while bleeding");
}

#[test]
fn the_pink_jellyfish_matches_the_original() {
    let jelly = NpcType::PinkJellyfish.spawn(0.0, 0.0);
    assert_eq!(
        (jelly.life(), jelly.contact_damage(), jelly.defense()),
        (70, 30, 6)
    );
}

#[test]
fn the_fungo_fish_matches_the_original() {
    let fish = NpcType::FungoFish.spawn(0.0, 0.0);
    assert_eq!(
        (fish.life(), fish.contact_damage(), fish.defense()),
        (140, 90, 20)
    );
}

#[test]
fn the_blood_jelly_matches_the_original() {
    let jelly = NpcType::BloodJelly.spawn(0.0, 0.0);
    assert_eq!(
        (jelly.life(), jelly.contact_damage(), jelly.defense()),
        (150, 75, 20)
    );
}

#[test]
fn the_orca_matches_the_original() {
    let orca = NpcType::Orca.spawn(0.0, 0.0);
    assert_eq!(
        (orca.life(), orca.contact_damage(), orca.defense()),
        (400, 50, 20)
    );
}

#[test]
fn the_demon_matches_the_original() {
    let demon = NpcType::Demon.spawn(0.0, 0.0);
    assert_eq!(
        (demon.life(), demon.contact_damage(), demon.defense()),
        (120, 32, 8)
    );
}

#[test]
fn the_voodoo_demon_matches_the_original() {
    let demon = NpcType::VoodooDemon.spawn(0.0, 0.0);
    assert_eq!(
        (demon.life(), demon.contact_damage(), demon.defense()),
        (140, 32, 8)
    );
}

#[test]
fn the_red_devil_matches_the_original() {
    let devil = NpcType::RedDevil.spawn(0.0, 0.0);
    assert_eq!(
        (devil.life(), devil.contact_damage(), devil.defense()),
        (600, 50, 40)
    );
}

#[test]
fn the_hellbat_matches_the_original() {
    let bat = NpcType::Hellbat.spawn(0.0, 0.0);
    assert_eq!(
        (bat.life(), bat.contact_damage(), bat.defense()),
        (46, 35, 8)
    );
}

#[test]
fn the_spiked_jungle_slime_shoots_spikes() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut slime = NpcType::SpikedJungleSlime.spawn(100.0, 15.0 * TILE - 18.0);
    assert_eq!(slime.life(), 65);
    assert_eq!(slime.defense(), 8);
    assert_eq!(slime.contact_damage(), 28);
    let target = (300.0, 15.0 * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..240 {
        slime.update_toward(DT, &world, &registry, Some(target));
        if slime.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never shot");
}

#[test]
fn the_lava_bat_matches_the_original() {
    let bat = NpcType::LavaBat.spawn(0.0, 0.0);
    assert_eq!(
        (bat.life(), bat.contact_damage(), bat.defense()),
        (160, 50, 16)
    );
}

#[test]
fn the_ice_bat_matches_the_original() {
    let bat = NpcType::IceBat.spawn(0.0, 0.0);
    assert_eq!(
        (bat.life(), bat.contact_damage(), bat.defense()),
        (30, 18, 6)
    );
}

#[test]
fn the_jungle_bat_matches_the_original() {
    let bat = NpcType::JungleBat.spawn(0.0, 0.0);
    assert_eq!(
        (bat.life(), bat.contact_damage(), bat.defense()),
        (34, 20, 4)
    );
}

#[test]
fn the_spore_bat_matches_the_original() {
    let bat = NpcType::SporeBat.spawn(0.0, 0.0);
    assert_eq!(
        (bat.life(), bat.contact_damage(), bat.defense()),
        (16, 13, 2)
    );
}

#[test]
fn the_undead_miner_matches_the_original() {
    let miner = NpcType::UndeadMiner.spawn(0.0, 0.0);
    assert_eq!(
        (miner.life(), miner.contact_damage(), miner.defense()),
        (70, 22, 9)
    );
}

#[test]
fn the_werewolf_matches_the_original() {
    let wolf = NpcType::Werewolf.spawn(0.0, 0.0);
    assert_eq!(
        (wolf.life(), wolf.contact_damage(), wolf.defense()),
        (350, 70, 38)
    );
}

#[test]
fn the_possessed_armor_matches_the_original() {
    let armor = NpcType::PossessedArmor.spawn(0.0, 0.0);
    assert_eq!(
        (armor.life(), armor.contact_damage(), armor.defense()),
        (260, 55, 28)
    );
}

#[test]
fn the_armored_skeleton_matches_the_original() {
    let skeleton = NpcType::ArmoredSkeleton.spawn(0.0, 0.0);
    assert_eq!(
        (
            skeleton.life(),
            skeleton.contact_damage(),
            skeleton.defense()
        ),
        (260, 40, 28)
    );
}

#[test]
fn broken_armor_roundtrips() {
    assert_eq!(
        BuffKind::from_id(BuffKind::BrokenArmor.id()),
        Some(BuffKind::BrokenArmor)
    );
}

#[test]
fn the_wandering_eye_matches_the_original() {
    let eye = NpcType::WanderingEye.spawn(0.0, 0.0);
    assert_eq!(
        (eye.life(), eye.contact_damage(), eye.defense()),
        (300, 40, 20)
    );
    // The second form swaps to the mouth frames below half health.
    assert_eq!(eye.frame_override(), None);
    let mut hurt = NpcType::WanderingEye.spawn(0.0, 0.0);
    hurt.take_damage(200);
    assert_eq!(hurt.frame_override(), Some(2));
}

#[test]
fn the_blood_squid_shoots_blood() {
    let world = World::new(80, 30).unwrap();
    let registry = TileRegistry::new(true);
    let mut squid = NpcType::BloodSquid.spawn(100.0, 200.0);
    assert_eq!(squid.life(), 750);
    assert_eq!(squid.defense(), 16);
    assert_eq!(squid.contact_damage(), 60);
    let target = (300.0, 200.0);
    let mut shots = 0;
    for _ in 0..180 {
        squid.update_toward(DT, &world, &registry, Some(target));
        if squid.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never shot");
}

#[test]
fn the_blood_feeder_matches_the_original() {
    let fish = NpcType::BloodFeeder.spawn(0.0, 0.0);
    assert_eq!(
        (fish.life(), fish.contact_damage(), fish.defense()),
        (150, 50, 20)
    );
}

#[test]
fn the_nailhead_shoots_nails_when_hit() {
    let world = World::new(60, 20).unwrap();
    let registry = TileRegistry::new(true);
    let mut nailhead = NpcType::Nailhead.spawn(100.0, 200.0);
    assert_eq!(nailhead.life(), 4000);
    assert_eq!(nailhead.defense(), 34);
    assert_eq!(nailhead.contact_damage(), 100);
    let mut shots = 0;
    for _ in 0..30 {
        nailhead.take_damage(1);
        for _ in 0..2 {
            nailhead.update_toward(DT, &world, &registry, None);
            if nailhead.take_ranged_attack() {
                shots += 1;
            }
        }
    }
    assert!(shots > 0, "never shot");
}

#[test]
fn the_psycho_matches_the_original() {
    let psycho = NpcType::Psycho.spawn(0.0, 0.0);
    assert_eq!(
        (psycho.life(), psycho.contact_damage(), psycho.defense()),
        (550, 70, 40)
    );
}

#[test]
fn the_reaper_matches_the_original() {
    let reaper = NpcType::Reaper.spawn(0.0, 0.0);
    assert_eq!(
        (reaper.life(), reaper.contact_damage(), reaper.defense()),
        (700, 80, 22)
    );
}

#[test]
fn the_butcher_matches_the_original() {
    let butcher = NpcType::Butcher.spawn(0.0, 0.0);
    assert_eq!(
        (butcher.life(), butcher.contact_damage(), butcher.defense()),
        (700, 70, 30)
    );
}

#[test]
fn the_deadly_sphere_dashes_with_collision() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut sphere = NpcType::DeadlySphere.spawn(100.0, 200.0);
    assert_eq!(sphere.life(), 350);
    assert_eq!(sphere.defense(), 80);
    assert_eq!(sphere.contact_damage(), 100);
    // Approaching phases through blocks.
    assert!(sphere.no_collision());
    let target = (300.0, 200.0);
    let mut dashed = false;
    for _ in 0..300 {
        sphere.update_toward(DT, &world, &registry, Some(target));
        if !sphere.no_collision() {
            dashed = true;
            break;
        }
    }
    assert!(dashed, "never dashed");
}

#[test]
fn dr_man_fly_lobs_a_flask_and_plants_while_aiming() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut doctor = NpcType::DrManFly.spawn(100.0, 200.0);
    assert_eq!(doctor.life(), 500);
    assert_eq!(doctor.defense(), 24);
    assert_eq!(doctor.contact_damage(), 65);
    let target = (300.0, 600.0);
    let mut threw = false;
    for _ in 0..600 {
        doctor.update_toward(DT, &world, &registry, Some(target));
        if doctor.take_ranged_attack() {
            threw = true;
            break;
        }
    }
    assert!(threw, "never threw a flask");
}

#[test]
fn the_possessed_matches_the_original_and_climbs_walls() {
    let mut world = World::new(40, 20).unwrap();
    let registry = TileRegistry::new(true);
    let mut girl = NpcType::Possessed.spawn(100.0, 200.0);
    assert_eq!(girl.life(), 600);
    assert_eq!(girl.defense(), 28);
    assert_eq!(girl.contact_damage(), 68);
    // Without a wall it behaves like a fighter and chases sideways.
    for _ in 0..60 {
        girl.update_toward(DT, &world, &registry, Some((400.0, 200.0)));
    }
    assert!(girl.x() > 100.0, "did not walk: {}", girl.x());
    // A background wall makes it climb toward a target above.
    for x in 0..40 {
        for y in 0..20 {
            let mut tile = *world.tile(x, y).unwrap();
            tile.wall = 1;
            world.set_tile(x, y, tile);
        }
    }
    let start_y = girl.y();
    for _ in 0..60 {
        let x = girl.x();
        girl.update_toward(DT, &world, &registry, Some((x, 0.0)));
    }
    assert!(girl.y() < start_y, "did not climb: {}", girl.y());
    assert!(girl.climbing());
}

#[test]
fn eyezor_matches_the_original_and_fires_a_laser() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut eyezor = NpcType::Eyezor.spawn(100.0, 200.0);
    assert_eq!(eyezor.life(), 1000);
    assert_eq!(eyezor.defense(), 30);
    assert_eq!(eyezor.contact_damage(), 50);
    let target = (300.0, 600.0);
    let mut fired = false;
    for _ in 0..3600 {
        eyezor.update_toward(DT, &world, &registry, Some(target));
        if eyezor.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired a laser");
}

#[test]
fn fritz_matches_the_original_and_runs_fast() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut fritz = NpcType::Fritz.spawn(100.0, 200.0);
    assert_eq!(fritz.life(), 270);
    assert_eq!(fritz.defense(), 14);
    assert_eq!(fritz.contact_damage(), 70);
    for _ in 0..60 {
        fritz.update_toward(DT, &world, &registry, Some((1000.0, 600.0)));
    }
    assert!(fritz.x() > 150.0, "did not run: {}", fritz.x());
}

#[test]
fn the_creature_from_the_deep_swims_and_walks() {
    let mut world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut creature = NpcType::CreatureFromTheDeep.spawn(100.0, 200.0);
    assert_eq!(creature.life(), 400);
    assert_eq!(creature.defense(), 22);
    assert_eq!(creature.contact_damage(), 60);
    // On land it walks like a fighter.
    for _ in 0..60 {
        creature.update_toward(DT, &world, &registry, Some((400.0, 200.0)));
    }
    assert!(creature.x() > 100.0, "did not walk: {}", creature.x());
    // In water it swims toward a target above.
    for x in 0..80 {
        for y in 0..40 {
            let mut tile = *world.tile(x, y).unwrap();
            tile.liquid = 255;
            tile.liquid_kind = LiquidKind::Water;
            world.set_tile(x, y, tile);
        }
    }
    let start_y = creature.y();
    for _ in 0..60 {
        let x = creature.x();
        creature.update_toward(DT, &world, &registry, Some((x, 0.0)));
    }
    assert!(creature.y() < start_y, "did not swim up: {}", creature.y());
}

#[test]
fn blue_armored_bones_matches_the_original_and_walks() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::BlueArmoredBones.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 500);
    assert_eq!(bones.defense(), 50);
    assert_eq!(bones.contact_damage(), 45);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn mace_blue_armored_bones_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::MaceBlueArmoredBones.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 350);
    assert_eq!(bones.defense(), 34);
    assert_eq!(bones.contact_damage(), 65);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn sword_blue_armored_bones_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::SwordBlueArmoredBones.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 500);
    assert_eq!(bones.defense(), 54);
    assert_eq!(bones.contact_damage(), 85);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn no_pants_blue_armored_bones_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::NoPantsBlueArmoredBones.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 550);
    assert_eq!(bones.defense(), 50);
    assert_eq!(bones.contact_damage(), 45);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn dungeon_spirit_matches_the_original_and_phases_through_blocks() {
    let mut world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    // A solid wall between the spirit and its target.
    for y in 0..40 {
        world.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut spirit = NpcType::DungeonSpirit.spawn(100.0, 200.0);
    assert_eq!(spirit.life(), 200);
    assert_eq!(spirit.defense(), 30);
    assert_eq!(spirit.contact_damage(), 70);
    let target = (600.0, 200.0);
    for _ in 0..240 {
        spirit.update_toward(DT, &world, &registry, Some(target));
    }
    assert!(
        spirit.x() > 20.0 * TILE,
        "did not phase through: {}",
        spirit.x()
    );
}

#[test]
fn rusty_armored_bones_axe_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::RustyArmoredBonesAxe.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 550);
    assert_eq!(bones.defense(), 34);
    assert_eq!(bones.contact_damage(), 70);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn rusty_armored_bones_flail_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::RustyArmoredBonesFlail.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 400);
    assert_eq!(bones.defense(), 50);
    assert_eq!(bones.contact_damage(), 55);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn rusty_armored_bones_sword_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::RustyArmoredBonesSword.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 450);
    assert_eq!(bones.defense(), 40);
    assert_eq!(bones.contact_damage(), 70);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn rusty_armored_bones_no_armor_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::RustyArmoredBonesNoArmor.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 400);
    assert_eq!(bones.defense(), 28);
    assert_eq!(bones.contact_damage(), 75);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn hell_armored_bones_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::HellArmoredBones.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 400);
    assert_eq!(bones.defense(), 32);
    assert_eq!(bones.contact_damage(), 70);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn hell_armored_bones_spike_shield_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::HellArmoredBonesSpikeShield.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 450);
    assert_eq!(bones.defense(), 48);
    assert_eq!(bones.contact_damage(), 65);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn hell_armored_bones_mace_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::HellArmoredBonesMace.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 500);
    assert_eq!(bones.defense(), 54);
    assert_eq!(bones.contact_damage(), 40);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn hell_armored_bones_sword_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bones = NpcType::HellArmoredBonesSword.spawn(100.0, 200.0);
    assert_eq!(bones.life(), 500);
    assert_eq!(bones.defense(), 34);
    assert_eq!(bones.contact_damage(), 75);
    for _ in 0..60 {
        bones.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bones.x() > 100.0, "did not walk: {}", bones.x());
}

#[test]
fn angry_nimbus_matches_the_original_and_rains_from_above() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut cloud = NpcType::AngryNimbus.spawn(100.0, 200.0);
    assert_eq!(cloud.life(), 300);
    assert_eq!(cloud.defense(), 24);
    assert_eq!(cloud.contact_damage(), 50);
    let target = (400.0, 600.0);
    let mut rained = false;
    for _ in 0..900 {
        cloud.update_toward(DT, &world, &registry, Some(target));
        if cloud.take_ranged_attack() {
            rained = true;
            break;
        }
    }
    assert!(rained, "never rained");
    // It hangs above the player.
    assert!(
        cloud.y() + cloud.height() / 2.0 < 600.0,
        "not above: {}",
        cloud.y()
    );
}

#[test]
fn ichor_sticker_matches_the_original_and_spews_ichor() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut sticker = NpcType::IchorSticker.spawn(100.0, 200.0);
    assert_eq!(sticker.life(), 340);
    assert_eq!(sticker.defense(), 20);
    assert_eq!(sticker.contact_damage(), 55);
    let target = (300.0, 300.0);
    let mut fired = false;
    for _ in 0..1200 {
        sticker.update_toward(DT, &world, &registry, Some(target));
        if sticker.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never spewed ichor");
}

#[test]
fn floaty_gross_matches_the_original_and_phases_through_blocks() {
    let mut world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    // A solid wall between the blob and its target.
    for y in 0..40 {
        world.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut gross = NpcType::FloatyGross.spawn(100.0, 200.0);
    assert_eq!(gross.life(), 240);
    assert_eq!(gross.defense(), 18);
    assert_eq!(gross.contact_damage(), 65);
    let target = (600.0, 200.0);
    for _ in 0..240 {
        gross.update_toward(DT, &world, &registry, Some(target));
    }
    assert!(
        gross.x() > 20.0 * TILE,
        "did not phase through: {}",
        gross.x()
    );
}

#[test]
fn fungi_bulb_matches_the_original_and_reaches() {
    let mut world = World::new(60, 20).unwrap();
    // The plant is rooted: its anchor tile must exist.
    world.set_tile(
        7,
        8,
        Tile {
            active: true,
            block: 1,
            ..Tile::default()
        },
    );
    let registry = TileRegistry::new(true);
    let mut bulb = NpcType::FungiBulb.spawn(100.0, 100.0);
    assert_eq!(bulb.life(), 90);
    assert_eq!(bulb.defense(), 4);
    assert_eq!(bulb.contact_damage(), 24);
    let start = (bulb.x(), bulb.y());
    for _ in 0..60 {
        bulb.update_toward(DT, &world, &registry, Some((400.0, 100.0)));
    }
    assert!((bulb.x(), bulb.y()) != start, "did not move");
}

#[test]
fn corrupt_slime_and_slimeling_match_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut slime = NpcType::CorruptSlime.spawn(100.0, 200.0);
    assert_eq!(slime.life(), 170);
    assert_eq!(slime.defense(), 20);
    assert_eq!(slime.contact_damage(), 55);
    slime.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    let mut child = NpcType::Slimeling.spawn(100.0, 200.0);
    assert_eq!(child.life(), 90);
    assert_eq!(child.defense(), 10);
    assert_eq!(child.contact_damage(), 45);
    child.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
}

#[test]
fn mushi_ladybug_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut bug = NpcType::MushiLadybug.spawn(100.0, 200.0);
    assert_eq!(bug.life(), 220);
    assert_eq!(bug.defense(), 16);
    assert_eq!(bug.contact_damage(), 60);
    for _ in 0..60 {
        bug.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(bug.x() > 100.0, "did not walk: {}", bug.x());
}

#[test]
fn anomura_fungus_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut crab = NpcType::AnomuraFungus.spawn(100.0, 200.0);
    assert_eq!(crab.life(), 230);
    assert_eq!(crab.defense(), 24);
    assert_eq!(crab.contact_damage(), 38);
    for _ in 0..60 {
        crab.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(crab.x() > 100.0, "did not walk: {}", crab.x());
}

#[test]
fn giant_fungi_bulb_matches_the_original_and_fires_spores() {
    let mut world = World::new(60, 20).unwrap();
    // The plant is rooted: its anchor tile must exist.
    world.set_tile(
        7,
        8,
        Tile {
            active: true,
            block: 1,
            ..Tile::default()
        },
    );
    let registry = TileRegistry::new(true);
    let mut bulb = NpcType::GiantFungiBulb.spawn(100.0, 100.0);
    assert_eq!(bulb.life(), 300);
    assert_eq!(bulb.defense(), 20);
    assert_eq!(bulb.contact_damage(), 70);
    let mut fired = false;
    for _ in 0..600 {
        bulb.update_toward(DT, &world, &registry, Some((400.0, 100.0)));
        if bulb.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired a spore");
}

#[test]
fn clinger_matches_the_original_and_fires_cursed_flame() {
    let mut world = World::new(60, 20).unwrap();
    // The plant is rooted: its anchor tile must exist.
    world.set_tile(
        7,
        8,
        Tile {
            active: true,
            block: 1,
            ..Tile::default()
        },
    );
    let registry = TileRegistry::new(true);
    let mut clinger = NpcType::Clinger.spawn(100.0, 100.0);
    assert_eq!(clinger.life(), 320);
    assert_eq!(clinger.defense(), 30);
    assert_eq!(clinger.contact_damage(), 70);
    let mut fired = false;
    for _ in 0..600 {
        clinger.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
        if clinger.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired a curse");
}

#[test]
fn goblin_warlock_matches_the_original_and_casts() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut warlock = NpcType::GoblinWarlock.spawn(100.0, 200.0);
    assert_eq!(warlock.life(), 2000);
    assert_eq!(warlock.defense(), 26);
    assert_eq!(warlock.contact_damage(), 80);
    let target = (400.0, 400.0);
    let mut fired = false;
    for _ in 0..120 {
        warlock.update_toward(DT, &world, &registry, Some(target));
        if warlock.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never cast");
}

#[test]
fn shadowflame_apparition_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut ghost = NpcType::ShadowflameApparition.spawn(100.0, 200.0);
    assert_eq!(ghost.life(), 180);
    assert_eq!(ghost.defense(), 18);
    assert_eq!(ghost.contact_damage(), 50);
    ghost.update_toward(DT, &world, &registry, Some((400.0, 400.0)));
}

#[test]
fn spore_zombies_match_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut plain = NpcType::SporeZombie.spawn(100.0, 200.0);
    assert_eq!(plain.life(), 180);
    assert_eq!(plain.defense(), 10);
    assert_eq!(plain.contact_damage(), 40);
    let mut hat = NpcType::HatSporeZombie.spawn(100.0, 200.0);
    assert_eq!(hat.life(), 220);
    assert_eq!(hat.defense(), 16);
    assert_eq!(hat.contact_damage(), 38);
    for _ in 0..60 {
        plain.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
        hat.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(plain.x() > 100.0, "plain did not walk: {}", plain.x());
    assert!(hat.x() > 100.0, "hat did not walk: {}", hat.x());
}

#[test]
fn lihzahrd_becomes_a_crawler_below_half_health() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut lizard = NpcType::Lihzahrd.spawn(100.0, 200.0);
    assert_eq!(lizard.life(), 400);
    assert_eq!(lizard.defense(), 20);
    assert_eq!(lizard.contact_damage(), 38);
    lizard.take_damage(300);
    lizard.update_toward(DT, &world, &registry, None);
    assert_eq!(lizard.id(), NpcType::LihzahrdCrawler.id());
    assert_eq!(lizard.defense(), 30);
    assert_eq!(lizard.contact_damage(), 60);
}

#[test]
fn sand_shark_matches_the_original_and_moves() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut shark = NpcType::SandShark.spawn(100.0, 200.0);
    assert_eq!(shark.life(), 360);
    assert_eq!(shark.defense(), 20);
    assert_eq!(shark.contact_damage(), 50);
    let target = (300.0, 200.0);
    for _ in 0..120 {
        shark.update_toward(DT, &world, &registry, Some(target));
    }
    assert!(shark.x() > 100.0, "did not move: {}", shark.x());
}

#[test]
fn dreadnautilus_matches_the_original_and_sprays() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut nautilus = NpcType::Dreadnautilus.spawn(100.0, 200.0);
    assert_eq!(nautilus.life(), 7000);
    assert_eq!(nautilus.defense(), 24);
    assert_eq!(nautilus.contact_damage(), 55);
    let target = (400.0, 400.0);
    let mut sprayed = false;
    for _ in 0..600 {
        nautilus.update_toward(DT, &world, &registry, Some(target));
        if nautilus.take_ranged_attack() {
            sprayed = true;
            break;
        }
    }
    assert!(sprayed, "never sprayed");
}

#[test]
fn blood_eel_segments_match_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut head = NpcType::BloodEelHead.spawn(100.0, 200.0);
    assert_eq!(head.life(), 6000);
    assert_eq!(head.contact_damage(), 90);
    let body = NpcType::BloodEelBody.spawn(100.0, 200.0);
    assert_eq!(body.defense(), 30);
    let mut tail = NpcType::BloodEelTail.spawn(100.0, 200.0);
    assert_eq!(tail.defense(), 40);
    head.update_toward(DT, &world, &registry, Some((400.0, 400.0)));
    tail.update_toward(DT, &world, &registry, Some((400.0, 400.0)));
}

#[test]
fn hemogoblin_shark_matches_the_original_and_fires() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut shark = NpcType::HemogoblinShark.spawn(100.0, 200.0);
    assert_eq!(shark.life(), 5000);
    assert_eq!(shark.defense(), 30);
    assert_eq!(shark.contact_damage(), 70);
    let target = (300.0, 600.0);
    let mut fired = false;
    for _ in 0..600 {
        shark.update_toward(DT, &world, &registry, Some(target));
        if shark.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired");
}

#[test]
fn present_mimic_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut mimic = NpcType::PresentMimic.spawn(100.0, 200.0);
    assert_eq!(mimic.life(), 900);
    assert_eq!(mimic.defense(), 32);
    assert_eq!(mimic.contact_damage(), 100);
    // It starts disguised as a present and reveals on damage.
    assert_eq!(mimic.frame_override(), Some(0));
    mimic.take_damage(1);
    mimic.update_toward(DT, &world, &registry, Some((300.0, 200.0)));
    assert_ne!(mimic.frame_override(), Some(0));
}

#[test]
fn santa_nk1_matches_the_original_and_attacks() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut santa = NpcType::SantaNK1.spawn(100.0, 200.0);
    assert_eq!(santa.life(), 18000);
    assert_eq!(santa.defense(), 56);
    assert_eq!(santa.contact_damage(), 120);
    let target = (400.0, 400.0);
    let mut fired = false;
    for _ in 0..120 {
        santa.update_toward(DT, &world, &registry, Some(target));
        if santa.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never attacked");
}

#[test]
fn flocko_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut flocko = NpcType::Flocko.spawn(100.0, 200.0);
    assert_eq!(flocko.life(), 450);
    assert_eq!(flocko.defense(), 8);
    assert_eq!(flocko.contact_damage(), 75);
    for _ in 0..120 {
        flocko.update_toward(DT, &world, &registry, Some((400.0, 400.0)));
    }
    assert!(flocko.x() > 100.0, "did not fly: {}", flocko.x());
}

#[test]
fn mourning_wood_matches_the_original_and_attacks() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut wood = NpcType::MourningWood.spawn(100.0, 200.0);
    assert_eq!(wood.life(), 14000);
    assert_eq!(wood.defense(), 34);
    assert_eq!(wood.contact_damage(), 120);
    let target = (400.0, 600.0);
    let mut fired = false;
    for _ in 0..300 {
        wood.update_toward(DT, &world, &registry, Some(target));
        if wood.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never attacked");
}

#[test]
fn headless_horseman_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut rider = NpcType::HeadlessHorseman.spawn(100.0, 200.0);
    assert_eq!(rider.life(), 5000);
    assert_eq!(rider.defense(), 40);
    assert_eq!(rider.contact_damage(), 130);
    for _ in 0..60 {
        rider.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(rider.x() > 100.0, "did not charge: {}", rider.x());
}

#[test]
fn elf_copter_matches_the_original_and_fires() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut copter = NpcType::ElfCopter.spawn(100.0, 200.0);
    assert_eq!(copter.life(), 1200);
    assert_eq!(copter.defense(), 28);
    assert_eq!(copter.contact_damage(), 60);
    let target = (400.0, 400.0);
    let mut fired = false;
    for _ in 0..300 {
        copter.update_toward(DT, &world, &registry, Some(target));
        if copter.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired");
}

#[test]
fn pirate_captain_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut captain = NpcType::PirateCaptain.spawn(100.0, 200.0);
    assert_eq!(captain.life(), 3000);
    assert_eq!(captain.defense(), 30);
    assert_eq!(captain.contact_damage(), 70);
    for _ in 0..60 {
        captain.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(captain.x() > 100.0, "did not walk: {}", captain.x());
}

#[test]
fn parrot_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut parrot = NpcType::Parrot.spawn(100.0, 200.0);
    assert_eq!(parrot.life(), 100);
    assert_eq!(parrot.defense(), 12);
    assert_eq!(parrot.contact_damage(), 80);
    for _ in 0..120 {
        parrot.update_toward(DT, &world, &registry, Some((400.0, 400.0)));
    }
    assert!(parrot.x() > 100.0, "did not fly: {}", parrot.x());
}

#[test]
fn zombie_merman_matches_the_original_and_speeds_up_when_hurt() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut merman = NpcType::ZombieMerman.spawn(100.0, 200.0);
    assert_eq!(merman.life(), 400);
    assert_eq!(merman.defense(), 20);
    assert_eq!(merman.contact_damage(), 40);
    for _ in 0..60 {
        merman.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    let slow_x = merman.x();
    merman.take_damage(350);
    for _ in 0..60 {
        merman.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(
        merman.x() - slow_x > 60.0,
        "did not speed up: {}",
        merman.x() - slow_x
    );
}

#[test]
fn granite_golem_shields_and_ignores_damage() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut golem = NpcType::GraniteGolem.spawn(100.0, 200.0);
    assert_eq!(golem.life(), 110);
    assert_eq!(golem.defense(), 18);
    assert_eq!(golem.contact_damage(), 30);
    let mut blocked = false;
    for _ in 0..400 {
        golem.update_toward(DT, &world, &registry, None);
        if golem.shielded() {
            let before = golem.life();
            golem.take_damage(10);
            assert_eq!(golem.life(), before);
            blocked = true;
            break;
        }
    }
    assert!(blocked, "never shielded");
}

#[test]
fn gastropod_matches_the_original_and_fires_a_laser() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut snail = NpcType::Gastropod.spawn(100.0, 200.0);
    assert_eq!(snail.life(), 220);
    assert_eq!(snail.defense(), 22);
    assert_eq!(snail.contact_damage(), 60);
    let target = (400.0, 400.0);
    let mut fired = false;
    for _ in 0..600 {
        snail.update_toward(DT, &world, &registry, Some(target));
        if snail.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired");
}

#[test]
fn wandering_eye_fish_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut fish = NpcType::WanderingEyeFish.spawn(100.0, 200.0);
    assert_eq!(fish.life(), 300);
    assert_eq!(fish.defense(), 18);
    assert_eq!(fish.contact_damage(), 35);
    for _ in 0..60 {
        fish.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(fish.x() > 100.0, "did not move: {}", fish.x());
}

#[test]
fn squid_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut squid = NpcType::Squid.spawn(100.0, 200.0);
    assert_eq!(squid.life(), 30);
    assert_eq!(squid.defense(), 2);
    assert_eq!(squid.contact_damage(), 20);
    squid.update_toward(DT, &world, &registry, Some((400.0, 400.0)));
}

#[test]
fn sea_snail_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut snail = NpcType::SeaSnail.spawn(100.0, 200.0);
    assert_eq!(snail.life(), 40);
    assert_eq!(snail.defense(), 10);
    assert_eq!(snail.contact_damage(), 20);
    for _ in 0..120 {
        snail.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(snail.x() > 100.0, "did not crawl: {}", snail.x());
}

#[test]
fn flying_snake_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut snake = NpcType::FlyingSnake.spawn(100.0, 200.0);
    assert_eq!(snake.life(), 260);
    assert_eq!(snake.defense(), 28);
    assert_eq!(snake.contact_damage(), 85);
    for _ in 0..120 {
        snake.update_toward(DT, &world, &registry, Some((400.0, 400.0)));
    }
    assert!(snake.x() > 100.0, "did not fly: {}", snake.x());
}

#[test]
fn antlion_larva_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut larva = NpcType::AntlionLarva.spawn(100.0, 200.0);
    assert_eq!(larva.life(), 30);
    assert_eq!(larva.defense(), 2);
    assert_eq!(larva.contact_damage(), 10);
    for _ in 0..60 {
        larva.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(larva.x() > 100.0, "did not walk: {}", larva.x());
}

#[test]
fn angry_dandelion_matches_the_original_and_fires_seeds() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut flower = NpcType::AngryDandelion.spawn(100.0, 300.0);
    assert_eq!(flower.life(), 50);
    assert_eq!(flower.contact_damage(), 15);
    let target = (400.0, 300.0);
    let mut fired = false;
    for _ in 0..120 {
        flower.update_toward(DT, &world, &registry, Some(target));
        if flower.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired");
}

#[test]
fn beetles_match_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    for kind in [
        NpcType::CochinealBeetle,
        NpcType::CyanBeetle,
        NpcType::LacBeetle,
    ] {
        let mut bug = kind.spawn(100.0, 200.0);
        assert_eq!(bug.life(), 40);
        assert_eq!(bug.defense(), 10);
        assert_eq!(bug.contact_damage(), 20);
        for _ in 0..60 {
            bug.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
        }
        assert!(bug.x() > 100.0, "{kind:?} did not walk: {}", bug.x());
    }
}

#[test]
fn yeti_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut yeti = NpcType::Yeti.spawn(100.0, 200.0);
    assert_eq!(yeti.life(), 3500);
    assert_eq!(yeti.defense(), 50);
    assert_eq!(yeti.contact_damage(), 140);
    for _ in 0..60 {
        yeti.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(yeti.x() > 100.0, "did not walk: {}", yeti.x());
}

#[test]
fn nutcracker_becomes_a_spinning_form_below_half_health() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut soldier = NpcType::Nutcracker.spawn(100.0, 200.0);
    assert_eq!(soldier.life(), 1800);
    assert_eq!(soldier.defense(), 26);
    assert_eq!(soldier.contact_damage(), 80);
    soldier.take_damage(1000);
    soldier.update_toward(DT, &world, &registry, None);
    assert_eq!(soldier.id(), NpcType::SpinningNutcracker.id());
    assert_eq!(soldier.defense(), 42);
    assert_eq!(soldier.contact_damage(), 100);
}

#[test]
fn krampus_matches_the_original() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut krampus = NpcType::Krampus.spawn(100.0, 200.0);
    assert_eq!(krampus.life(), 2500);
    assert_eq!(krampus.defense(), 40);
    assert_eq!(krampus.contact_damage(), 100);
    for _ in 0..60 {
        krampus.update_toward(DT, &world, &registry, Some((400.0, 600.0)));
    }
    assert!(krampus.x() > 100.0, "did not walk: {}", krampus.x());
}

#[test]
fn elf_archer_matches_the_original_and_fires() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut elf = NpcType::ElfArcher.spawn(100.0, 200.0);
    assert_eq!(elf.life(), 900);
    assert_eq!(elf.defense(), 30);
    assert_eq!(elf.contact_damage(), 70);
    let target = (400.0, 600.0);
    let mut fired = false;
    for _ in 0..900 {
        elf.update_toward(DT, &world, &registry, Some(target));
        if elf.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "never fired");
}

#[test]
fn truffle_is_a_friendly_town_npc() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut truffle = NpcType::Truffle.spawn(100.0, 200.0);
    assert_eq!(truffle.life(), 250);
    assert_eq!(truffle.defense(), 15);
    assert!(truffle.is_town_npc());
    // It wanders but never chases: the player is far to the right.
    for _ in 0..300 {
        truffle.update_toward(DT, &world, &registry, Some((1000.0, 200.0)));
    }
    assert!(truffle.x() < 500.0, "chased the player: {}", truffle.x());
    // It does not damage the player on contact.
    let mut player = Player::new(truffle.x(), truffle.y());
    assert!(!truffle.damage_player(&mut player));
}

#[test]
fn the_slow_debuff_halves_move_speed() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let input = Input {
        right: true,
        ..Input::default()
    };
    let mut normal = Player::new(100.0, 15.0 * TILE - 42.0);
    let mut slowed = Player::new(100.0, 15.0 * TILE - 42.0);
    slowed.buffs_mut().apply(BuffKind::Slow, 10.0);
    for _ in 0..120 {
        normal.update(DT, input, &world, &registry);
        slowed.update(DT, input, &world, &registry);
    }
    assert!(
        (slowed.vx() - normal.vx() / 2.0).abs() < 1.0,
        "normal {} slowed {}",
        normal.vx(),
        slowed.vx()
    );
}

#[test]
fn spider_stats_match_the_original() {
    let creeper = Npc::wall_creeper(1, 0.0, 0.0);
    assert_eq!(creeper.life(), 80);
    assert_eq!(creeper.defense(), 10);
    assert_eq!(creeper.contact_damage(), 30);
    let crawler = Npc::blood_crawler(2, 0.0, 0.0);
    assert_eq!(crawler.life(), 60);
    assert_eq!(crawler.defense(), 8);
    assert_eq!(crawler.contact_damage(), 30);
    assert_eq!(NpcType::from_id(103), Some(NpcType::WallCreeper));
    assert_eq!(NpcType::from_id(104), Some(NpcType::BloodCrawler));
}

#[test]
fn spiders_climb_walls_and_walk_without_them() {
    let mut world = World::new(40, 20).unwrap();
    let registry = TileRegistry::new(true);
    let mut spider = Npc::wall_creeper(1, 100.0, 200.0);
    // Without a wall it behaves like a fighter and chases sideways.
    for _ in 0..60 {
        spider.update_toward(DT, &world, &registry, Some((400.0, 200.0)));
    }
    assert!(spider.x() > 100.0, "spider did not walk: {}", spider.x());
    // A background wall makes it climb toward a target above.
    for x in 0..40 {
        for y in 0..20 {
            let mut tile = *world.tile(x, y).unwrap();
            tile.wall = 1;
            world.set_tile(x, y, tile);
        }
    }
    let start_y = spider.y();
    for _ in 0..60 {
        let x = spider.x();
        spider.update_toward(DT, &world, &registry, Some((x, 0.0)));
    }
    assert!(spider.y() < start_y, "spider did not climb: {}", spider.y());
    assert!(spider.climbing());
}

#[test]
fn the_man_eater_reaches_through_walls_within_its_anchor() {
    let mut world = World::new(60, 20).unwrap();
    for y in 0..20 {
        world.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    // The plant is rooted: its anchor tile must exist.
    world.set_tile(
        7,
        8,
        Tile {
            active: true,
            block: 1,
            ..Tile::default()
        },
    );
    let registry = TileRegistry::new(true);
    let mut plant = Npc::man_eater(1, 100.0, 100.0);
    assert!(plant.no_collision());
    assert_eq!(plant.life(), 110);
    assert_eq!(plant.defense(), 10);
    assert_eq!(plant.contact_damage(), 34);
    for _ in 0..240 {
        plant.update_toward(DT, &world, &registry, Some((900.0, 100.0)));
    }
    assert!(plant.x() > 20.0 * TILE, "plant stuck at {}", plant.x());
    // The head stays near its anchor's 250 px reach, plus inertia.
    let anchor = (115.0, 130.0);
    let dx = plant.x() + 15.0 - anchor.0;
    let dy = plant.y() + 15.0 - anchor.1;
    let distance = (dx * dx + dy * dy).sqrt();
    assert!(
        distance < 330.0,
        "plant strayed {distance} px from its anchor"
    );
}

#[test]
fn lava_slime_stats_match_the_original() {
    let slime = Npc::lava_slime(1, 0.0, 0.0);
    assert_eq!(slime.life(), 50);
    assert_eq!(slime.defense(), 10);
    assert_eq!(slime.contact_damage(), 15);
    assert_eq!(NpcType::from_id(132), Some(NpcType::LavaSlime));
}

#[test]
fn medusa_petrifies_a_target_in_front() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut medusa = NpcType::Medusa.spawn(100.0, 15.0 * TILE - 40.0);
    assert_eq!(medusa.life(), 400);
    assert_eq!(medusa.defense(), 20);
    let mut gazed = None;
    for _ in 0..300 {
        medusa.update_toward(DT, &world, &registry, Some((300.0, 15.0 * TILE)));
        if let Some(seconds) = medusa.take_gaze() {
            gazed = Some(seconds);
            break;
        }
    }
    let seconds = gazed.expect("medusa never gazed");
    assert!((1.0..=4.0).contains(&seconds), "{seconds}");
}

#[test]
fn the_bunny_is_harmless_and_flees() {
    let mut world = World::new(40, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut bunny = NpcType::Bunny.spawn(200.0, 15.0 * TILE - 20.0);
    assert_eq!(bunny.contact_damage(), 0);
    assert_eq!(bunny.life(), 5);
    let start = bunny.x();
    // The player is left of it, so it flees to the right.
    for _ in 0..120 {
        bunny.update_toward(DT, &world, &registry, Some((100.0, 15.0 * TILE)));
    }
    assert!(
        bunny.x() > start + 10.0,
        "bunny did not flee: {}",
        bunny.x()
    );
}

#[test]
fn giant_bat_stats_match_the_original() {
    let bat = Npc::giant_bat(1, 0.0, 0.0);
    assert_eq!(bat.life(), 100);
    assert_eq!(bat.defense(), 16);
    assert_eq!(bat.contact_damage(), 45);
    let fox = Npc::giant_flying_fox(2, 0.0, 0.0);
    assert_eq!(fox.life(), 220);
    assert_eq!(fox.defense(), 24);
    assert_eq!(NpcType::from_id(130), Some(NpcType::GiantBat));
    assert_eq!(NpcType::from_id(131), Some(NpcType::GiantFlyingFox));
}

#[test]
fn the_shark_swims_faster_than_a_piranha() {
    let mut world = World::new(40, 20).unwrap();
    for x in 0..40 {
        for y in 0..20 {
            let mut tile = *world.tile(x, y).unwrap();
            tile.liquid = 255;
            tile.liquid_kind = terraria_core::LiquidKind::Water;
            world.set_tile(x, y, tile);
        }
    }
    let registry = TileRegistry::new(true);
    let mut shark = NpcType::Shark.spawn(100.0, 100.0);
    let mut piranha = NpcType::Piranha.spawn(100.0, 100.0);
    assert_eq!(shark.life(), 300);
    assert_eq!(shark.defense(), 2);
    assert_eq!(shark.contact_damage(), 40);
    for _ in 0..30 {
        shark.update_toward(DT, &world, &registry, Some((600.0, 100.0)));
        piranha.update_toward(DT, &world, &registry, Some((600.0, 100.0)));
    }
    assert!(shark.x() > piranha.x(), "{} !> {}", shark.x(), piranha.x());
}

#[test]
fn the_clown_throws_bombs_on_a_timer() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut clown = NpcType::Clown.spawn(100.0, 15.0 * TILE - 98.0);
    assert_eq!(clown.life(), 800);
    assert_eq!(clown.defense(), 25);
    // Nothing is thrown during the first second.
    for _ in 0..50 {
        clown.update_toward(DT, &world, &registry, Some((400.0, 15.0 * TILE)));
        assert!(!clown.take_ranged_attack());
    }
    let mut thrown = 0;
    for _ in 0..180 {
        clown.update_toward(DT, &world, &registry, Some((400.0, 15.0 * TILE)));
        if clown.take_ranged_attack() {
            thrown += 1;
        }
    }
    assert!(thrown >= 2, "threw only {thrown} bombs");
}

#[test]
fn the_goblin_sorcerer_casts_three_chaos_balls() {
    let mut world = World::new(60, 30).unwrap();
    floor(&mut world, 25);
    let registry = TileRegistry::new(true);
    let mut sorcerer = NpcType::GoblinSorcerer.spawn(100.0, 25.0 * TILE - 38.0);
    assert_eq!(sorcerer.life(), 40);
    assert_eq!(sorcerer.defense(), 2);
    let mut fired = 0;
    for _ in 0..(60 * 12) {
        sorcerer.update_toward(DT, &world, &registry, Some((400.0, 25.0 * TILE)));
        if sorcerer.take_ranged_attack() {
            fired += 1;
        }
    }
    assert!(fired >= 3, "cast only {fired} orbs");
}

#[test]
fn the_fire_imp_teleports_and_casts() {
    let mut world = World::new(60, 30).unwrap();
    floor(&mut world, 25);
    let registry = TileRegistry::new(true);
    let mut imp = NpcType::FireImp.spawn(100.0, 25.0 * TILE - 40.0);
    assert_eq!(imp.life(), 70);
    assert_eq!(imp.defense(), 16);
    let start_x = imp.x();
    let mut fired = 0;
    for _ in 0..(60 * 12) {
        imp.update_toward(DT, &world, &registry, Some((400.0, 25.0 * TILE)));
        if imp.take_ranged_attack() {
            fired += 1;
        }
    }
    assert!((imp.x() - start_x).abs() > 1.0, "did not teleport");
    assert!(fired >= 3, "cast only {fired} spheres");
}

#[test]
fn the_jellyfish_bursts_in_water_and_falls_on_land() {
    let registry = TileRegistry::new(true);
    let mut world = World::new(40, 20).unwrap();
    let mut jelly = NpcType::BlueJellyfish.spawn(100.0, 100.0);
    assert_eq!(jelly.life(), 34);
    assert_eq!(jelly.defense(), 4);
    let start_y = jelly.y();
    for _ in 0..60 {
        jelly.update_toward(DT, &world, &registry, Some((400.0, 100.0)));
    }
    assert!(jelly.y() > start_y + 10.0, "jellyfish did not fall");
    // Flood the world: it bursts toward the target instead.
    for x in 0..40 {
        for y in 0..20 {
            let mut tile = *world.tile(x, y).unwrap();
            tile.liquid = 255;
            tile.liquid_kind = terraria_core::LiquidKind::Water;
            world.set_tile(x, y, tile);
        }
    }
    let mut jelly = NpcType::BlueJellyfish.spawn(100.0, 100.0);
    let start_x = jelly.x();
    for _ in 0..60 {
        jelly.update_toward(DT, &world, &registry, Some((400.0, 100.0)));
    }
    assert!(jelly.x() > start_x + 10.0, "jellyfish did not swim");
}

#[test]
fn the_mimic_disguises_then_jumps() {
    let mut world = World::new(40, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut mimic = NpcType::Mimic.spawn(100.0, 15.0 * TILE - 24.0);
    assert_eq!(mimic.life(), 500);
    assert_eq!(mimic.defense(), 30);
    assert_eq!(mimic.frame_override(), Some(6));
    // A far target keeps it disguised.
    for _ in 0..60 {
        mimic.update_toward(DT, &world, &registry, Some((900.0, 100.0)));
    }
    assert_eq!(mimic.frame_override(), Some(6));
    // A nearby target reveals it and it jumps.
    let mut jumped = false;
    for _ in 0..180 {
        mimic.update_toward(DT, &world, &registry, Some((150.0, 15.0 * TILE)));
        jumped |= mimic.vy() < -100.0;
    }
    assert!(jumped, "the mimic never jumped");
}

#[test]
fn the_tortoise_leaps_at_the_target() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut tortoise = NpcType::GiantTortoise.spawn(100.0, 15.0 * TILE - 32.0);
    assert_eq!(tortoise.life(), 470);
    assert_eq!(tortoise.defense(), 30);
    assert_eq!(tortoise.contact_damage(), 80);
    let mut max_speed = 0.0f32;
    // The default cooldown is 6.67 s, so the first leap comes after it.
    for _ in 0..500 {
        tortoise.update_toward(DT, &world, &registry, Some((110.0, 60.0)));
        let speed = (tortoise.vx() * tortoise.vx() + tortoise.vy() * tortoise.vy()).sqrt();
        max_speed = max_speed.max(speed);
    }
    assert!(max_speed > 200.0, "never leapt: {max_speed}");
}

#[test]
fn the_lost_girl_reveals_the_nymph() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut girl = NpcType::LostGirl.spawn(100.0, 15.0 * TILE - 42.0);
    assert_eq!(girl.life(), 250);
    assert_eq!(girl.defense(), 30);
    // A far target leaves her disguised.
    for _ in 0..10 {
        girl.update_toward(DT, &world, &registry, Some((900.0, 100.0)));
    }
    assert_eq!(NpcType::from_id(girl.id()), Some(NpcType::LostGirl));
    // A nearby target reveals the Nymph, keeping current health.
    for _ in 0..10 {
        girl.update_toward(DT, &world, &registry, Some((150.0, 15.0 * TILE)));
    }
    assert_eq!(NpcType::from_id(girl.id()), Some(NpcType::Nymph));
    assert_eq!(girl.contact_damage(), 35);
    assert_eq!(girl.defense(), 16);
    assert_eq!(girl.life(), 250);
}

#[test]
fn crimera_stats_match_the_original() {
    let crimera = Npc::crimera(1, 0.0, 0.0);
    assert_eq!(crimera.life(), 40);
    assert_eq!(crimera.defense(), 8);
    assert_eq!(crimera.contact_damage(), 22);
    assert_eq!(NpcType::from_id(120), Some(NpcType::Crimera));
}

#[test]
fn the_piranha_swims_in_water_and_falls_on_land() {
    let registry = TileRegistry::new(true);
    let mut world = World::new(40, 20).unwrap();
    let mut fish = Npc::piranha(1, 100.0, 100.0);
    let start_y = fish.y();
    for _ in 0..60 {
        fish.update_toward(DT, &world, &registry, Some((400.0, 100.0)));
    }
    assert!(fish.y() > start_y + 10.0, "piranha did not fall");
    // Flood the world: it swims horizontally near its depth.
    for x in 0..40 {
        for y in 0..20 {
            let mut tile = *world.tile(x, y).unwrap();
            tile.liquid = 255;
            tile.liquid_kind = terraria_core::LiquidKind::Water;
            world.set_tile(x, y, tile);
        }
    }
    let mut fish = Npc::piranha(2, 100.0, 100.0);
    let start_y = fish.y();
    for _ in 0..60 {
        fish.update_toward(DT, &world, &registry, Some((400.0, 100.0)));
    }
    assert!(fish.x() > 100.0, "piranha did not swim");
    assert!(
        (fish.y() - start_y).abs() < 30.0,
        "piranha sank to {}",
        fish.y()
    );
}

#[test]
fn the_corruptor_spits_only_with_line_of_sight() {
    let world = World::new(80, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut corruptor = Npc::corruptor(1, 100.0, 100.0);
    assert_eq!(corruptor.life(), 230);
    assert_eq!(corruptor.defense(), 32);
    let mut fired = false;
    for _ in 0..240 {
        corruptor.update_toward(DT, &world, &registry, Some((400.0, 100.0)));
        fired |= corruptor.take_ranged_attack();
    }
    assert!(fired, "the corruptor never spat");

    let mut walled = World::new(80, 40).unwrap();
    for y in 0..40 {
        walled.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut blocked = Npc::corruptor(2, 100.0, 100.0);
    for _ in 0..240 {
        blocked.update_toward(DT, &walled, &registry, Some((400.0, 100.0)));
        assert!(!blocked.take_ranged_attack());
    }
}

#[test]
fn the_eater_of_souls_chases_but_cannot_pass_walls() {
    let mut world = World::new(60, 20).unwrap();
    for y in 0..20 {
        world.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let registry = TileRegistry::new(true);
    let mut eater = Npc::eater_of_souls(1, 100.0, 100.0);
    assert_eq!(eater.life(), 40);
    assert_eq!(eater.defense(), 8);
    assert_eq!(eater.contact_damage(), 22);
    for _ in 0..300 {
        eater.update_toward(DT, &world, &registry, Some((900.0, 100.0)));
    }
    assert!(eater.x() > 100.0, "eater did not move");
    assert!(
        eater.x() < 20.0 * TILE,
        "eater passed the wall at {}",
        eater.x()
    );
}

#[test]
fn the_man_eater_dies_with_its_anchor() {
    let mut world = World::new(40, 20).unwrap();
    world.set_tile(
        10,
        10,
        Tile {
            active: true,
            block: 1,
            ..Tile::default()
        },
    );
    let registry = TileRegistry::new(true);
    let mut plant = Npc::man_eater(1, 10.0 * TILE, 10.0 * TILE - 30.0);
    for _ in 0..10 {
        plant.update(DT, &world, &registry);
    }
    assert!(plant.active());
    world.set_tile(10, 10, Tile::default());
    plant.update(DT, &world, &registry);
    assert!(!plant.active(), "plant survived its anchor");
}

#[test]
fn projectile_kinds_roundtrip() {
    for id in 0..=23u16 {
        let kind = ProjectileType::from_id(id).expect("known id");
        assert_eq!(kind.id(), id);
    }
    assert_eq!(ProjectileType::from_id(999), None);
    let projectile = Projectile::new(0.0, 0.0, 1.0, 0.0, 1).with_kind(ProjectileType::Feather);
    assert_eq!(projectile.kind(), ProjectileType::Feather);
    assert_eq!(
        Projectile::new(0.0, 0.0, 1.0, 0.0, 1).kind(),
        ProjectileType::Generic
    );
}

#[test]
fn antlion_shoots_sand_when_the_target_is_in_sight() {
    let world = World::new(60, 20).unwrap();
    let registry = TileRegistry::new(true);
    let mut antlion = Npc::antlion(1, 100.0, 300.0);
    assert_eq!(antlion.life(), 45);
    assert_eq!(antlion.defense(), 6);
    assert_eq!(antlion.contact_damage(), 10);
    let mut fired = false;
    for _ in 0..300 {
        antlion.update_toward(DT, &world, &registry, Some((200.0, 100.0)));
        fired |= antlion.take_ranged_attack();
    }
    assert!(fired, "the antlion never shot");
    // The head tilts toward a target above, clamped to ±0.8 rad.
    assert!(antlion.rotation() > 0.0 && antlion.rotation() <= 0.8);
    // A target below leaves the rotation frozen.
    let mut below = Npc::antlion(3, 100.0, 100.0);
    for _ in 0..10 {
        below.update_toward(DT, &world, &registry, Some((200.0, 500.0)));
    }
    assert_eq!(below.rotation(), 0.0);

    // A wall blocks line of sight and the shot.
    let mut walled = World::new(60, 20).unwrap();
    for y in 0..20 {
        walled.set_tile(
            12,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut blocked = Npc::antlion(2, 100.0, 300.0);
    for _ in 0..300 {
        blocked.update_toward(DT, &walled, &registry, Some((200.0, 100.0)));
        assert!(!blocked.take_ranged_attack());
    }
}

#[test]
fn face_monster_chases_as_a_fighter() {
    let mut world = World::new(60, 12).unwrap();
    floor(&mut world, 10);
    let mut monster = Npc::face_monster(1, 100.0, 10.0 * TILE - 44.0);
    assert_eq!(monster.life(), 70);
    assert_eq!(monster.defense(), 10);
    assert_eq!(monster.contact_damage(), 25);
    for _ in 0..240 {
        monster.update_toward(DT, &world, &registry(), Some((500.0, 10.0 * TILE)));
    }
    assert!(monster.x() > 120.0, "stuck at {}", monster.x());
}

#[test]
fn skeleton_requests_a_closed_door() {
    let mut world = World::new(60, 12).unwrap();
    floor(&mut world, 10);
    for (row, frame_y) in [(7, 0), (8, 18), (9, 36)] {
        world.set_tile(
            20,
            row,
            Tile {
                active: true,
                block: 10,
                frame_y,
                ..Tile::default()
            },
        );
    }
    let mut skeleton = Npc::skeleton(1, 100.0, 10.0 * TILE - 40.0);
    let mut request = None;
    for _ in 0..600 {
        skeleton.update_toward(DT, &world, &registry(), Some((500.0, 10.0 * TILE)));
        if let Some(door) = skeleton.take_door_request() {
            request = Some(door);
            break;
        }
    }
    assert_eq!(request, Some((20, 7, true)));
}

#[test]
fn skeleton_drops_a_hook_about_one_in_twenty_five() {
    const ROLLS: u32 = 1000;
    let skeleton = Npc::skeleton(1, 0.0, 0.0);
    let mut rng = terraria_core::SplitMix64::new(12_345);
    let mut hooks = 0;
    for _ in 0..ROLLS {
        hooks += skeleton
            .roll_loot(&mut rng)
            .iter()
            .filter(|item| item.item == 118)
            .count() as u32;
    }
    // Expected 40; the band spans about three standard deviations.
    assert!((20..=60).contains(&hooks), "hooks: {hooks}");
}

#[test]
fn roll_loot_keeps_guaranteed_drops() {
    let slime = Npc::slime(2, 0.0, 0.0);
    let mut rng = terraria_core::SplitMix64::new(9);
    assert_eq!(slime.roll_loot(&mut rng).as_slice(), slime.loot());
}

#[test]
fn skeleton_types_roundtrip() {
    let kind = NpcType::from_id(94).expect("skeleton id");
    assert_eq!(kind, NpcType::Skeleton);
    assert_eq!(kind.name(), "Skeleton");
    assert_eq!(kind.spawn(0.0, 0.0).defense(), 8);
}

#[test]
fn the_wraith_hovers_two_tiles_over_the_floor() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut wraith = Npc::wraith(1, 100.0, 100.0);
    assert!(wraith.no_collision());
    for _ in 0..600 {
        wraith.update(DT, &world, &registry);
    }
    let bottom = wraith.y() + wraith.height();
    let expected = 15.0 * TILE - 2.0 * TILE;
    assert!((bottom - expected).abs() < 2.0, "bottom {bottom}");
}

#[test]
fn the_wraith_chases_through_walls() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    for y in 0..20 {
        world.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let registry = TileRegistry::new(true);
    let mut wraith = Npc::wraith(1, 100.0, 15.0 * TILE - 80.0);
    for _ in 0..600 {
        wraith.update_toward(DT, &world, &registry, Some((900.0, 200.0)));
    }
    assert!(wraith.x() > 20.0 * TILE, "wraith stuck at {}", wraith.x());
}

#[test]
fn a_no_collision_npc_passes_through_walls() {
    let mut world = World::new(40, 10).unwrap();
    for y in 0..10 {
        world.set_tile(
            20,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let registry = TileRegistry::new(true);
    let mut ghost = Npc::new(1, 100.0, 100.0, 18.0, 18.0, 50, 5).with_no_collision();
    assert!(ghost.no_collision());
    for _ in 0..300 {
        ghost.update(DT, &world, &registry);
    }
    assert!(ghost.x() > 20.0 * TILE, "ghost stuck at {}", ghost.x());
    // A colliding walker turns around at the same wall.
    let mut walker = Npc::new(2, 100.0, 100.0, 18.0, 18.0, 50, 5);
    for _ in 0..300 {
        walker.update(DT, &world, &registry);
    }
    assert!(walker.x() < 20.0 * TILE, "walker passed the wall");
}

#[test]
fn the_eye_attacks_while_charging() {
    let world = World::new(80, 40).unwrap();
    let mut eye = Npc::eye_of_cthulhu(4, 100.0, 100.0);
    assert!(!eye.attacking());
    let mut charged = false;
    for _ in 0..600 {
        eye.update_toward(DT, &world, &registry(), Some((500.0, 100.0)));
        charged |= eye.attacking();
    }
    assert!(charged, "the eye never charged");
}

#[test]
fn cave_bat_closes_in_on_the_target() {
    let world = World::new(50, 50).unwrap();
    let mut bat = Npc::cave_bat(7, 100.0, 100.0);
    let target = (300.0, 300.0);
    let distance = |bat: &Npc| {
        let dx = target.0 - (bat.x() + bat.width() / 2.0);
        let dy = target.1 - (bat.y() + bat.height() / 2.0);
        (dx * dx + dy * dy).sqrt()
    };
    let before = distance(&bat);
    for _ in 0..120 {
        bat.update_toward(DT, &world, &registry(), Some(target));
    }
    assert!(distance(&bat) < before - 20.0);
}

#[test]
fn queen_bee_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::queen_bee(6, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(601);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn queen_bee_charges_faster_than_it_hovers() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::queen_bee(6, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 200.0);
}

#[test]
fn skeletron_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::skeletron(8, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(2201);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn skeletron_charges_faster_than_it_hovers() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::skeletron(8, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 200.0);
}

#[test]
fn skeletron_prime_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::skeletron_prime(67, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(2751);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn skeletron_prime_spins_around_the_target_in_phase_two() {
    let world = World::new(160, 160).unwrap();
    let mut boss = Npc::skeletron_prime(67, 400.0, 400.0);
    boss.take_damage(5000);
    let target = (800.0, 800.0);
    let mut saw_spin = false;
    for _ in 0..600 {
        boss.update_toward(DT, &world, &registry(), Some(target));
        let center_x = boss.x() + boss.width() / 2.0;
        let center_y = boss.y() + boss.height() / 2.0;
        let distance = ((center_x - target.0).powi(2) + (center_y - target.1).powi(2)).sqrt();
        let speed = (boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt();
        // Spin speed (275) is below the charge speed (375) and above hover.
        if (250.0..350.0).contains(&speed) && distance > 40.0 {
            saw_spin = true;
        }
    }
    assert!(saw_spin);
}

#[test]
fn the_twins_enter_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut retinazer = Npc::retinazer(68, 100.0, 100.0);
    let mut spazmatism = Npc::spazmatism(69, 100.0, 100.0);
    retinazer.take_damage(4001);
    spazmatism.take_damage(4501);
    retinazer.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    spazmatism.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(retinazer.boss_phase(), Some(2));
    assert_eq!(spazmatism.boss_phase(), Some(2));
}

#[test]
fn spazmatism_charges_faster_than_retinazer() {
    let world = World::new(160, 160).unwrap();
    let mut retinazer = Npc::retinazer(68, 100.0, 300.0);
    let mut spazmatism = Npc::spazmatism(69, 100.0, 300.0);
    let mut retinazer_max = 0.0f32;
    let mut spazmatism_max = 0.0f32;
    for _ in 0..300 {
        retinazer.update_toward(DT, &world, &registry(), Some((800.0, 800.0)));
        spazmatism.update_toward(DT, &world, &registry(), Some((800.0, 800.0)));
        retinazer_max = retinazer_max.max((retinazer.vx().powi(2) + retinazer.vy().powi(2)).sqrt());
        spazmatism_max =
            spazmatism_max.max((spazmatism.vx().powi(2) + spazmatism.vy().powi(2)).sqrt());
    }
    assert!(spazmatism_max > retinazer_max);
}

#[test]
fn lunatic_cultist_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::lunatic_cultist(70, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(1601);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn lunatic_cultist_blinks_after_dashing() {
    let world = World::new(120, 120).unwrap();
    let mut boss = Npc::lunatic_cultist(70, 200.0, 200.0);
    let target = (800.0, 800.0);
    let mut last = (boss.x(), boss.y());
    let mut saw_blink = false;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some(target));
        let now = (boss.x(), boss.y());
        let jump = ((now.0 - last.0).powi(2) + (now.1 - last.1).powi(2)).sqrt();
        // A dash moves a few pixels per step; only a blink jumps far.
        if jump > 50.0 {
            saw_blink = true;
        }
        last = now;
    }
    assert!(saw_blink);
}

#[test]
fn deerclops_enters_phase_two_at_half_life() {
    let mut world = World::new(30, 20).unwrap();
    floor(&mut world, 10);
    let mut boss = Npc::deerclops(71, 100.0, 10.0 * TILE - 90.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(2501);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 100.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn deerclops_walks_toward_the_target_and_leaps() {
    let mut world = World::new(80, 20).unwrap();
    floor(&mut world, 10);
    let ground_y = 10.0 * TILE - 90.0;
    let mut boss = Npc::deerclops(71, 200.0, ground_y);
    let start = boss.x();
    let mut saw_leap = false;
    for _ in 0..180 {
        boss.update_toward(DT, &world, &registry(), Some((800.0, ground_y)));
        if boss.vy() < -100.0 {
            saw_leap = true;
        }
    }
    assert!(boss.x() > start + 50.0, "walked {}", boss.x() - start);
    assert!(saw_leap);
}

#[test]
fn martian_saucer_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::martian_saucer(72, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(3001);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn martian_saucer_strafes_side_to_side() {
    let world = World::new(120, 80).unwrap();
    let mut boss = Npc::martian_saucer(72, 400.0, 200.0);
    let target = (800.0, 600.0);
    let mut saw_left = false;
    let mut saw_right = false;
    for _ in 0..600 {
        boss.update_toward(DT, &world, &registry(), Some(target));
        if boss.vx() > 1.0 {
            saw_right = true;
        }
        if boss.vx() < -1.0 {
            saw_left = true;
        }
    }
    assert!(saw_left && saw_right);
}

#[test]
fn pumpking_enters_phase_two_at_half_life() {
    let world = World::new(60, 60).unwrap();
    let mut boss = Npc::pumpking(79, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(1101);
    boss.update_toward(DT, &world, &registry(), Some((400.0, 400.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn knockback_interrupts_the_ai() {
    let world = World::new(60, 30).unwrap();
    let mut slime = Npc::slime(2, 100.0, 100.0);
    slime.apply_knockback(300.0, 0.0, 0.2);
    let start = slime.x();
    // Even though the target is far to the left, the push wins.
    slime.update_toward(DT, &world, &registry(), Some((0.0, 100.0)));
    assert!(slime.x() > start, "pushed to {}", slime.x());
    assert!(slime.knockback_timer() > 0.0);
    for _ in 0..30 {
        slime.update_toward(DT, &world, &registry(), None);
    }
    assert_eq!(slime.knockback_timer(), 0.0);
}

#[test]
fn bosses_resist_knockback() {
    let mut boss = Npc::eye_of_cthulhu(4, 100.0, 100.0);
    boss.apply_knockback(300.0, 0.0, 0.2);
    assert_eq!(boss.knockback_timer(), 0.0);
}

#[test]
fn projectile_hits_knock_the_npc_back() {
    let mut npc = Npc::slime(2, 100.0, 100.0);
    let mut projectile = Projectile::new(100.0, 100.0, 200.0, 0.0, 10);
    assert!(projectile.hit_npc(&mut npc));
    assert!(npc.knockback_timer() > 0.0);
    assert!(npc.vx() > 0.0);
}

#[test]
fn everscream_enters_phase_two_at_half_life() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::everscream(90, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(1301);
    boss.update_toward(DT, &world, &registry(), Some((400.0, 400.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn blood_moon_enemies_chase_and_carry_loot() {
    let world = World::new(40, 20).unwrap();
    let mut zombie = Npc::blood_zombie(NpcType::BloodZombie.id(), 100.0, 100.0);
    let start = zombie.x();
    for _ in 0..120 {
        zombie.update_toward(DT, &world, &registry(), Some((500.0, 100.0)));
    }
    assert!(zombie.x() > start);
    assert_eq!(zombie.loot()[0].item, 12);

    let mut drippler = Npc::drippler(NpcType::Drippler.id(), 100.0, 100.0);
    let start = drippler.x();
    for _ in 0..120 {
        drippler.update_toward(DT, &world, &registry(), Some((500.0, 300.0)));
    }
    assert!(drippler.x() > start);
}

#[test]
fn eater_of_worlds_burrows_through_blocks() {
    let mut world = World::new(60, 30).unwrap();
    for y in 0..30 {
        world.set_tile(
            20,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut boss = Npc::eater_of_worlds(9, 100.0, 100.0);
    for _ in 0..180 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 100.0)));
    }
    assert!(boss.x() > 20.0 * TILE);
}

#[test]
fn worm_segments_have_no_ai() {
    let world = World::new(20, 20).unwrap();
    let mut segment = Npc::worm_segment(10, 50.0, 60.0);
    for _ in 0..60 {
        segment.update_toward(DT, &world, &registry(), Some((200.0, 200.0)));
    }
    assert_eq!((segment.x(), segment.y()), (50.0, 60.0));
}

#[test]
fn brain_of_cthulhu_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::brain_of_cthulhu(30, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(501);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn brain_of_cthulhu_charges_faster_than_it_hovers() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::brain_of_cthulhu(30, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 200.0);
}

#[test]
fn harpy_closes_in_on_a_distant_target() {
    let world = World::new(60, 30).unwrap();
    let mut harpy = Npc::harpy(40, 100.0, 100.0);
    let distance = |harpy: &Npc| {
        let dx = 900.0 - (harpy.x() + harpy.width() / 2.0);
        let dy = 100.0 - (harpy.y() + harpy.height() / 2.0);
        (dx * dx + dy * dy).sqrt()
    };
    let before = distance(&harpy);
    for _ in 0..240 {
        harpy.update_toward(DT, &world, &registry(), Some((900.0, 100.0)));
    }
    assert!(distance(&harpy) < before - 100.0);
}

#[test]
fn harpy_attack_cools_down() {
    let world = World::new(20, 20).unwrap();
    let mut harpy = Npc::harpy(40, 100.0, 100.0);
    assert!(!harpy.take_ranged_attack());
    for _ in 0..(60 * 2) {
        harpy.update_toward(DT, &world, &registry(), Some((200.0, 200.0)));
    }
    assert!(harpy.take_ranged_attack());
    assert!(!harpy.take_ranged_attack());
}

#[test]
fn wall_of_flesh_moves_toward_the_target() {
    let world = World::new(60, 40).unwrap();
    let mut boss = Npc::wall_of_flesh(50, 100.0, 100.0);
    let start = boss.x();
    for _ in 0..120 {
        boss.update_toward(DT, &world, &registry(), Some((800.0, 100.0)));
    }
    assert!(boss.x() > start + 50.0);
}

#[test]
fn wall_of_flesh_enters_phase_two_at_half_life() {
    let world = World::new(60, 40).unwrap();
    let mut boss = Npc::wall_of_flesh(50, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(4001);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn duke_fishron_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::duke_fishron(60, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(1501);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn duke_fishron_charges_faster_than_it_hovers() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::duke_fishron(60, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 250.0);
}

#[test]
fn npc_types_roundtrip() {
    for npc_type in [
        NpcType::Slime,
        NpcType::WallOfFlesh,
        NpcType::DukeFishron,
        NpcType::Vulture,
        NpcType::Harpy,
        NpcType::EaterOfWorlds,
    ] {
        assert_eq!(NpcType::from_id(npc_type.id()), Some(npc_type));
        assert_eq!(npc_type.spawn(10.0, 20.0).id(), npc_type.id());
    }
    assert_eq!(NpcType::from_id(999), None);
}

#[test]
fn summon_items_map_to_bosses() {
    assert_eq!(NpcType::from_summon_item(15), Some(NpcType::KingSlime));
    assert_eq!(NpcType::from_summon_item(19), Some(NpcType::EyeOfCthulhu));
    assert_eq!(NpcType::from_summon_item(20), Some(NpcType::QueenBee));
    assert_eq!(NpcType::from_summon_item(21), Some(NpcType::SkeletronPrime));
    assert_eq!(NpcType::from_summon_item(22), Some(NpcType::Golem));
    assert_eq!(NpcType::from_summon_item(0), None);
    assert_eq!(NpcType::from_summon_item(2), None);
}

#[test]
fn vulture_dives_faster_than_it_circles() {
    let world = World::new(60, 40).unwrap();
    let mut vulture = Npc::vulture(42, 100.0, 100.0);
    let mut max_speed = 0.0f32;
    for _ in 0..240 {
        vulture.update_toward(DT, &world, &registry(), Some((400.0, 400.0)));
        max_speed =
            max_speed.max((vulture.vx() * vulture.vx() + vulture.vy() * vulture.vy()).sqrt());
    }
    assert!(max_speed > 150.0);
}

#[test]
fn hornet_chases_and_shoots() {
    let world = World::new(60, 40).unwrap();
    let mut hornet = Npc::hornet(43, 100.0, 100.0);
    let target = (400.0, 100.0);
    let before = target.0 - (hornet.x() + hornet.width() / 2.0);
    for _ in 0..120 {
        hornet.update_toward(DT, &world, &registry(), Some(target));
    }
    let after = target.0 - (hornet.x() + hornet.width() / 2.0);
    assert!(after < before - 50.0);
    for _ in 0..(60 * 2) {
        hornet.update_toward(DT, &world, &registry(), Some(target));
    }
    assert!(hornet.take_ranged_attack());
    assert!(!hornet.take_ranged_attack());
}

#[test]
fn queen_slime_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::queen_slime(61, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(751);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn queen_slime_dives_faster_than_it_hovers() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::queen_slime(61, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 200.0);
}

#[test]
fn plantera_enters_phase_two_at_half_life() {
    let world = World::new(50, 50).unwrap();
    let mut boss = Npc::plantera(63, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(1501);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn plantera_chases_faster_after_phase_two() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::plantera(63, 100.0, 300.0);
    boss.take_damage(1501);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 250.0);
}

#[test]
fn golem_walks_toward_the_target() {
    let mut world = World::new(40, 10).unwrap();
    floor(&mut world, 5);
    let mut boss = Npc::golem(64, 100.0, 5.0 * TILE - 110.0);
    for _ in 0..240 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 5.0 * TILE)));
    }
    assert!(boss.x() > 120.0);
}

#[test]
fn golem_enters_phase_two_at_half_life() {
    let world = World::new(40, 10).unwrap();
    let mut boss = Npc::golem(64, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(2001);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 100.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn network_phase_is_applied_to_boss_ai() {
    let mut eye = Npc::eye_of_cthulhu(4, 0.0, 0.0);
    assert_eq!(eye.boss_phase(), Some(1));
    eye.set_boss_phase(2);
    assert_eq!(eye.boss_phase(), Some(2));
    eye.set_boss_phase(9);
    assert_eq!(eye.boss_phase(), Some(2), "phases clamp to 2");
    let mut slime = Npc::slime(2, 0.0, 0.0);
    slime.set_boss_phase(2);
    assert_eq!(slime.boss_phase(), None);
}

#[test]
fn moon_lord_enters_phase_two_at_half_life() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::moon_lord(65, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(10001);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn moon_lord_charges_faster_than_it_hovers() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::moon_lord(65, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 300.0);
}

#[test]
fn empress_of_light_enters_phase_two_at_half_life() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::empress_of_light(66, 100.0, 100.0);
    assert_eq!(boss.boss_phase(), Some(1));
    boss.take_damage(2501);
    boss.update_toward(DT, &world, &registry(), Some((300.0, 300.0)));
    assert_eq!(boss.boss_phase(), Some(2));
}

#[test]
fn empress_of_light_charges_faster_than_it_hovers() {
    let world = World::new(80, 80).unwrap();
    let mut boss = Npc::empress_of_light(66, 100.0, 300.0);
    let mut max_speed = 0.0f32;
    for _ in 0..300 {
        boss.update_toward(DT, &world, &registry(), Some((500.0, 500.0)));
        max_speed = max_speed.max((boss.vx() * boss.vx() + boss.vy() * boss.vy()).sqrt());
    }
    assert!(max_speed > 250.0);
}

#[test]
fn hornets_poison_on_contact() {
    let mut player = Player::new(0.0, 0.0);
    let hornet = Npc::hornet(43, 0.0, 0.0);
    assert!(hornet.damage_player(&mut player));
    assert!(
        player
            .buffs()
            .is_active(terraria_entities::buffs::BuffKind::Poisoned)
    );
}

#[test]
fn crimslime_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut slime = NpcType::Crimslime.spawn(5.0 * TILE, 5.0 * TILE - 33.0);
    assert_eq!(slime.life(), 200);
    assert_eq!(slime.defense(), 26);
    assert_eq!(slime.contact_damage(), 60);
    let start = slime.x();
    for _ in 0..240 {
        slime.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        slime.x() > start + TILE,
        "did not hop: {}",
        slime.x() - start
    );
}

#[test]
fn toxic_sludge_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut slime = NpcType::ToxicSludge.spawn(5.0 * TILE, 5.0 * TILE - 30.0);
    assert_eq!(slime.life(), 150);
    assert_eq!(slime.defense(), 18);
    assert_eq!(slime.contact_damage(), 50);
    let start = slime.x();
    for _ in 0..240 {
        slime.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        slime.x() > start + TILE,
        "did not hop: {}",
        slime.x() - start
    );
}

#[test]
fn umbrella_slime_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut slime = NpcType::UmbrellaSlime.spawn(5.0 * TILE, 5.0 * TILE - 18.0);
    assert_eq!(slime.life(), 35);
    assert_eq!(slime.defense(), 5);
    assert_eq!(slime.contact_damage(), 10);
    let start = slime.x();
    for _ in 0..240 {
        slime.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        slime.x() > start + TILE,
        "did not hop: {}",
        slime.x() - start
    );
}

#[test]
fn goblin_archer_matches_the_original_and_shoots() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut archer = NpcType::GoblinArcher.spawn(100.0, 100.0);
    assert_eq!(archer.life(), 80);
    assert_eq!(archer.defense(), 6);
    assert_eq!(archer.contact_damage(), 20);
    for _ in 0..60 {
        archer.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(archer.take_ranged_attack());
}

#[test]
fn snowman_gangsta_matches_the_original_and_shoots() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut snowman = NpcType::SnowmanGangsta.spawn(100.0, 100.0);
    assert_eq!(snowman.life(), 200);
    assert_eq!(snowman.defense(), 20);
    assert_eq!(snowman.contact_damage(), 50);
    for _ in 0..60 {
        snowman.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(snowman.take_ranged_attack());
}

#[test]
fn mister_stabby_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut snowman = NpcType::MisterStabby.spawn(5.0 * TILE, 5.0 * TILE - 40.0);
    assert_eq!(snowman.life(), 240);
    assert_eq!(snowman.defense(), 26);
    assert_eq!(snowman.contact_damage(), 65);
    let start = snowman.x();
    for _ in 0..240 {
        snowman.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        snowman.x() > start + TILE,
        "did not run: {}",
        snowman.x() - start
    );
}

#[test]
fn snow_balla_matches_the_original_and_throws() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut snowman = NpcType::SnowBalla.spawn(100.0, 100.0);
    assert_eq!(snowman.life(), 220);
    assert_eq!(snowman.defense(), 22);
    assert_eq!(snowman.contact_damage(), 55);
    for _ in 0..60 {
        snowman.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(snowman.take_ranged_attack());
}

#[test]
fn the_martian_officer_shield_absorbs_then_regenerates() {
    let world = World::new(60, 20).unwrap();
    let registry = TileRegistry::new(true);
    let mut officer = NpcType::MartianOfficer.spawn(100.0, 100.0);
    assert_eq!(officer.life(), 300);
    assert_eq!(officer.defense(), 50);
    assert_eq!(officer.contact_damage(), 75);
    assert!(officer.shielded());
    // 12 hits of 90 effective damage break the 1000-point shield.
    for _ in 0..12 {
        assert!(!officer.take_damage(100));
    }
    assert!(!officer.shielded());
    assert_eq!(officer.life(), 300);
    // The exposed officer takes real damage.
    officer.take_damage(10);
    assert!(officer.life() < 300);
    // Three seconds later the shield is back at full strength.
    for _ in 0..200 {
        officer.update_toward(DT, &world, &registry, None);
    }
    assert!(officer.shielded());
    let life = officer.life();
    officer.take_damage(100);
    assert_eq!(officer.life(), life);
}

#[test]
fn gigazapper_matches_the_original_and_throws_a_spear() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut zapper = NpcType::Gigazapper.spawn(100.0, 100.0);
    assert_eq!(zapper.life(), 600);
    assert_eq!(zapper.defense(), 38);
    assert_eq!(zapper.contact_damage(), 75);
    for _ in 0..60 {
        zapper.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(zapper.take_ranged_attack());
}

#[test]
fn martian_walker_matches_the_original_and_fires_fast() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut walker = NpcType::MartianWalker.spawn(5.0 * TILE, 5.0 * TILE - 90.0);
    assert_eq!(walker.life(), 2000);
    assert_eq!(walker.defense(), 40);
    assert_eq!(walker.contact_damage(), 60);
    let mut shots = 0;
    for _ in 0..180 {
        walker.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
        if walker.take_ranged_attack() {
            shots += 1;
        }
    }
    // A quarter-second interval allows several shots in three seconds.
    assert!(shots >= 4, "walker fired only {shots} times");
}

#[test]
fn scutlix_pair_matches_the_original() {
    let mount = NpcType::Scutlix.spawn(100.0, 100.0);
    assert_eq!(mount.life(), 600);
    assert_eq!(mount.defense(), 30);
    assert_eq!(mount.contact_damage(), 85);
    let gunner = NpcType::ScutlixGunner.spawn(100.0, 100.0);
    assert_eq!(gunner.life(), 350);
    assert_eq!(gunner.defense(), 30);
    assert_eq!(gunner.contact_damage(), 65);
}

#[test]
fn a_rider_sits_on_its_mount() {
    let mount = NpcType::Scutlix.spawn(100.0, 200.0);
    let mut rider = NpcType::ScutlixGunner.spawn(0.0, 0.0);
    rider.ride_on(&mount);
    assert_eq!(rider.x(), mount.x() + (mount.width() - rider.width()) / 2.0);
    assert_eq!(rider.y(), mount.y() - rider.height());
}

#[test]
fn the_tesla_turret_deploys_then_fires() {
    let world = World::new(60, 20).unwrap();
    let registry = TileRegistry::new(true);
    let mut turret = NpcType::TeslaTurret.spawn(100.0, 100.0);
    assert_eq!(turret.life(), 200);
    assert_eq!(turret.defense(), 40);
    assert_eq!(turret.contact_damage(), 10);
    // Deploying: invulnerable.
    assert!(!turret.take_damage(100));
    assert_eq!(turret.life(), 200);
    for _ in 0..130 {
        turret.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    turret.take_damage(10);
    assert!(turret.life() < 200);
    for _ in 0..200 {
        turret.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(turret.take_ranged_attack());
}

#[test]
fn gray_grunt_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut grunt = NpcType::GrayGrunt.spawn(5.0 * TILE, 5.0 * TILE - 44.0);
    assert_eq!(grunt.life(), 750);
    assert_eq!(grunt.defense(), 30);
    assert_eq!(grunt.contact_damage(), 80);
    let start = grunt.x();
    for _ in 0..240 {
        grunt.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        grunt.x() > start + TILE,
        "did not walk: {}",
        grunt.x() - start
    );
}

#[test]
fn martian_engineer_matches_the_original() {
    let engineer = NpcType::MartianEngineer.spawn(100.0, 100.0);
    assert_eq!(engineer.life(), 400);
    assert_eq!(engineer.defense(), 34);
    assert_eq!(engineer.contact_damage(), 40);
}

#[test]
fn martian_probe_matches_the_original() {
    let probe = NpcType::MartianProbe.spawn(100.0, 100.0);
    assert_eq!(probe.life(), 500);
    assert_eq!(probe.defense(), 5);
    assert_eq!(probe.contact_damage(), 5);
}

#[test]
fn ray_gunner_matches_the_original_and_fires() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut gunner = NpcType::RayGunner.spawn(100.0, 100.0);
    assert_eq!(gunner.life(), 350);
    assert_eq!(gunner.defense(), 25);
    assert_eq!(gunner.contact_damage(), 50);
    for _ in 0..60 {
        gunner.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(gunner.take_ranged_attack());
}

#[test]
fn brain_scrambler_matches_the_original_and_fires() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut soldier = NpcType::BrainScrambler.spawn(100.0, 100.0);
    assert_eq!(soldier.life(), 350);
    assert_eq!(soldier.defense(), 25);
    assert_eq!(soldier.contact_damage(), 50);
    for _ in 0..60 {
        soldier.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(soldier.take_ranged_attack());
}

#[test]
fn goblin_thief_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut thief = NpcType::GoblinThief.spawn(5.0 * TILE, 5.0 * TILE - 36.0);
    assert_eq!(thief.life(), 80);
    assert_eq!(thief.defense(), 6);
    assert_eq!(thief.contact_damage(), 20);
    let start = thief.x();
    for _ in 0..240 {
        thief.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        thief.x() > start + TILE,
        "did not walk: {}",
        thief.x() - start
    );
}

#[test]
fn goblin_scout_matches_the_original() {
    let scout = NpcType::GoblinScout.spawn(100.0, 100.0);
    assert_eq!(scout.life(), 80);
    assert_eq!(scout.defense(), 6);
    assert_eq!(scout.contact_damage(), 20);
}

#[test]
fn goblin_warrior_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut warrior = NpcType::GoblinWarrior.spawn(5.0 * TILE, 5.0 * TILE - 36.0);
    assert_eq!(warrior.life(), 110);
    assert_eq!(warrior.defense(), 8);
    assert_eq!(warrior.contact_damage(), 25);
    let start = warrior.x();
    for _ in 0..240 {
        warrior.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        warrior.x() > start + TILE,
        "did not walk: {}",
        warrior.x() - start
    );
}

#[test]
fn pirates_curse_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut ghost = NpcType::PiratesCurse.spawn(5.0 * TILE, 5.0 * TILE - 40.0);
    assert_eq!(ghost.life(), 500);
    assert_eq!(ghost.defense(), 22);
    assert_eq!(ghost.contact_damage(), 75);
    let start = ghost.x();
    for _ in 0..120 {
        ghost.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        ghost.x() > start + TILE,
        "did not fly: {}",
        ghost.x() - start
    );
}

#[test]
fn pirate_crossbower_matches_the_original_and_fires() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut pirate = NpcType::PirateCrossbower.spawn(100.0, 100.0);
    assert_eq!(pirate.life(), 350);
    assert_eq!(pirate.defense(), 20);
    assert_eq!(pirate.contact_damage(), 35);
    for _ in 0..60 {
        pirate.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(pirate.take_ranged_attack());
}

#[test]
fn pirate_deadeye_matches_the_original_and_fires() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut pirate = NpcType::PirateDeadeye.spawn(100.0, 100.0);
    assert_eq!(pirate.life(), 225);
    assert_eq!(pirate.defense(), 14);
    assert_eq!(pirate.contact_damage(), 30);
    for _ in 0..60 {
        pirate.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(pirate.take_ranged_attack());
}

#[test]
fn the_spiked_ice_slime_shoots_ice_spikes() {
    let mut world = World::new(60, 20).unwrap();
    floor(&mut world, 15);
    let registry = TileRegistry::new(true);
    let mut slime = NpcType::SpikedIceSlime.spawn(100.0, 15.0 * TILE - 18.0);
    assert_eq!(slime.life(), 60);
    assert_eq!(slime.defense(), 8);
    assert_eq!(slime.contact_damage(), 12);
    let target = (300.0, 15.0 * TILE - 20.0);
    let mut shots = 0;
    for _ in 0..240 {
        slime.update_toward(DT, &world, &registry, Some(target));
        if slime.take_ranged_attack() {
            shots += 1;
        }
    }
    assert!(shots >= 1, "never shot");
}

#[test]
fn wolf_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut wolf = NpcType::Wolf.spawn(5.0 * TILE, 5.0 * TILE - 40.0);
    assert_eq!(wolf.life(), 300);
    assert_eq!(wolf.defense(), 30);
    assert_eq!(wolf.contact_damage(), 65);
    let start = wolf.x();
    for _ in 0..240 {
        wolf.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(wolf.x() > start + TILE, "did not run: {}", wolf.x() - start);
}

#[test]
fn snow_flinx_takes_extra_knockback() {
    let flinx = NpcType::SnowFlinx.spawn(0.0, 0.0);
    assert_eq!(flinx.life(), 70);
    assert_eq!(flinx.defense(), 12);
    assert_eq!(flinx.contact_damage(), 26);
    let mut pushed = flinx;
    pushed.apply_knockback(100.0, 0.0, 0.2);
    // -10% resistance means 110% of the push.
    assert!((pushed.vx() - 110.0).abs() < 0.001);
}

#[test]
fn ice_mimic_matches_the_mimic() {
    let mimic = NpcType::Mimic.spawn(0.0, 0.0);
    let ice = NpcType::IceMimic.spawn(0.0, 0.0);
    assert_eq!(ice.life(), mimic.life());
    assert_eq!(ice.defense(), mimic.defense());
    assert_eq!(ice.contact_damage(), mimic.contact_damage());
}

#[test]
fn pixie_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut pixie = NpcType::Pixie.spawn(5.0 * TILE, 5.0 * TILE - 20.0);
    assert_eq!(pixie.life(), 150);
    assert_eq!(pixie.defense(), 20);
    assert_eq!(pixie.contact_damage(), 55);
    let start = pixie.x();
    for _ in 0..120 {
        pixie.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        pixie.x() > start + TILE,
        "did not fly: {}",
        pixie.x() - start
    );
}

#[test]
fn chaos_elemental_teleports_toward_the_player() {
    let mut world = World::new(80, 20).unwrap();
    floor(&mut world, 10);
    // A wall it runs into, so its speed drops as it turns around.
    for y in 0..10 {
        world.set_tile(
            8,
            y,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let registry = TileRegistry::new(true);
    let mut elemental = NpcType::ChaosElemental.spawn(100.0, 10.0 * TILE - 40.0);
    let target = (1200.0, 10.0 * TILE);
    let mut last = (elemental.x(), elemental.y());
    let mut jumped = false;
    for _ in 0..1800 {
        elemental.update_toward(DT, &world, &registry, Some(target));
        let now = (elemental.x(), elemental.y());
        if (now.0 - last.0).abs() > 100.0 || (now.1 - last.1).abs() > 100.0 {
            jumped = true;
            break;
        }
        last = now;
    }
    assert!(jumped, "never teleported");
}

#[test]
fn unicorn_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut unicorn = NpcType::Unicorn.spawn(5.0 * TILE, 5.0 * TILE - 42.0);
    assert_eq!(unicorn.life(), 400);
    assert_eq!(unicorn.defense(), 30);
    assert_eq!(unicorn.contact_damage(), 65);
    let start = unicorn.x();
    for _ in 0..240 {
        unicorn.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        unicorn.x() > start + TILE,
        "did not run: {}",
        unicorn.x() - start
    );
}

#[test]
fn rainbow_slime_matches_the_original() {
    let slime = NpcType::RainbowSlime.spawn(0.0, 0.0);
    assert_eq!(slime.life(), 400);
    assert_eq!(slime.defense(), 26);
    assert_eq!(slime.contact_damage(), 85);
}

#[test]
fn ghost_matches_the_original() {
    let mut world = World::new(20, 10).unwrap();
    floor(&mut world, 5);
    let registry = TileRegistry::new(true);
    let mut ghost = NpcType::Ghost.spawn(5.0 * TILE, 5.0 * TILE - 36.0);
    assert_eq!(ghost.life(), 50);
    assert_eq!(ghost.defense(), 4);
    assert_eq!(ghost.contact_damage(), 15);
    let start = ghost.x();
    for _ in 0..120 {
        ghost.update_toward(DT, &world, &registry, Some((15.0 * TILE, 5.0 * TILE)));
    }
    assert!(
        ghost.x() > start + TILE,
        "did not float: {}",
        ghost.x() - start
    );
}

#[test]
fn raven_matches_the_original() {
    let raven = NpcType::Raven.spawn(100.0, 100.0);
    assert_eq!(raven.life(), 35);
    assert_eq!(raven.defense(), 2);
    assert_eq!(raven.contact_damage(), 12);
}

#[test]
fn hoppin_jack_matches_the_original() {
    let slime = NpcType::HoppinJack.spawn(0.0, 0.0);
    assert_eq!(slime.life(), 175);
    assert_eq!(slime.defense(), 20);
    assert_eq!(slime.contact_damage(), 80);
}

#[test]
fn maggot_zombie_matches_the_original() {
    let zombie = NpcType::MaggotZombie.spawn(100.0, 100.0);
    assert_eq!(zombie.life(), 45);
    assert_eq!(zombie.defense(), 6);
    assert_eq!(zombie.contact_damage(), 14);
}

#[test]
fn critters_are_harmless() {
    for kind in [
        NpcType::Bird,
        NpcType::Squirrel,
        NpcType::Mouse,
        NpcType::Frog,
        NpcType::SeaTurtle,
        NpcType::Dolphin,
        NpcType::Seahorse,
        NpcType::HellButterfly,
        NpcType::Lavafly,
        NpcType::MagmaSnail,
        NpcType::LightningBug,
        NpcType::GlowingSnail,
        NpcType::JungleTurtle,
        NpcType::Firefly,
        NpcType::Penguin,
        NpcType::Duck,
        NpcType::Owl,
        NpcType::Turtle,
    ] {
        let critter = kind.spawn(0.0, 0.0);
        assert_eq!(critter.life(), 5, "{kind:?}");
        assert_eq!(critter.contact_damage(), 0, "{kind:?}");
    }
}

#[test]
fn a_bird_flees_upward_from_the_player() {
    let world = World::new(60, 20).unwrap();
    let registry = TileRegistry::new(true);
    let mut bird = NpcType::Bird.spawn(300.0, 100.0);
    let start = bird.y();
    for _ in 0..120 {
        bird.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
    }
    assert!(bird.y() < start, "bird did not flee upward: {}", bird.y());
}

#[test]
fn special_zombies_match_the_original() {
    let groom = NpcType::TheGroom.spawn(0.0, 0.0);
    assert_eq!(groom.life(), 200);
    assert_eq!(groom.defense(), 8);
    assert_eq!(groom.contact_damage(), 14);
    let bones = NpcType::DoctorBones.spawn(0.0, 0.0);
    assert_eq!(bones.life(), 500);
    assert_eq!(bones.defense(), 10);
    assert_eq!(bones.contact_damage(), 20);
    let bride = NpcType::TheBride.spawn(0.0, 0.0);
    assert_eq!(bride.life(), 200);
    assert_eq!(bride.defense(), 8);
    assert_eq!(bride.contact_damage(), 14);
    let raincoat = NpcType::RaincoatZombie.spawn(0.0, 0.0);
    assert_eq!(raincoat.life(), 50);
    assert_eq!(raincoat.defense(), 8);
    assert_eq!(raincoat.contact_damage(), 16);
}

#[test]
fn crab_matches_the_original() {
    let crab = NpcType::Crab.spawn(0.0, 0.0);
    assert_eq!(crab.life(), 40);
    assert_eq!(crab.defense(), 10);
    assert_eq!(crab.contact_damage(), 20);
}

#[test]
fn hallow_and_dungeon_weapons_match_the_original() {
    let sword = NpcType::EnchantedSword.spawn(0.0, 0.0);
    assert_eq!(sword.life(), 200);
    assert_eq!(sword.defense(), 18);
    assert_eq!(sword.contact_damage(), 80);
    let wheel = NpcType::BlazingWheel.spawn(0.0, 0.0);
    assert_eq!(wheel.life(), 100);
    assert_eq!(wheel.defense(), 100);
    assert_eq!(wheel.contact_damage(), 24);
    let axe = NpcType::CrimsonAxe.spawn(0.0, 0.0);
    assert_eq!(axe.life(), 200);
    assert_eq!(axe.defense(), 18);
    assert_eq!(axe.contact_damage(), 80);
    let hammer = NpcType::CursedHammer.spawn(0.0, 0.0);
    assert_eq!(hammer.life(), 200);
    assert_eq!(hammer.defense(), 18);
    assert_eq!(hammer.contact_damage(), 80);
}

#[test]
fn nebula_floater_matches_the_original_and_fires() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut floater = NpcType::NebulaFloater.spawn(100.0, 100.0);
    assert_eq!(floater.life(), 1300);
    assert_eq!(floater.defense(), 20);
    assert_eq!(floater.contact_damage(), 75);
    let mut fired = false;
    for _ in 0..240 {
        floater.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
        if floater.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "no nebula laser");
}

#[test]
fn the_crawltipede_tail_takes_tenfold_damage() {
    let mut tail = NpcType::CrawltipedeTail.spawn(0.0, 0.0);
    let mut head = NpcType::CrawltipedeHead.spawn(0.0, 0.0);
    let tail_life = tail.life();
    let head_life = head.life();
    tail.take_damage(10);
    head.take_damage(10);
    assert_eq!(tail_life - tail.life(), 100);
    assert_eq!(head_life - head.life(), 1);
}

#[test]
fn stargazer_matches_the_original_and_fires() {
    let registry = TileRegistry::new(true);
    let world = World::new(60, 20).unwrap();
    let mut gazer = NpcType::Stargazer.spawn(100.0, 100.0);
    assert_eq!(gazer.life(), 700);
    assert_eq!(gazer.defense(), 34);
    assert_eq!(gazer.contact_damage(), 80);
    let mut fired = false;
    for _ in 0..120 {
        gazer.update_toward(DT, &world, &registry, Some((300.0, 100.0)));
        if gazer.take_ranged_attack() {
            fired = true;
            break;
        }
    }
    assert!(fired, "no cosmic ray");
}

#[test]
fn solar_warriors_match_the_original() {
    let selenian = NpcType::Selenian.spawn(0.0, 0.0);
    assert_eq!(selenian.life(), 800);
    assert_eq!(selenian.defense(), 30);
    assert_eq!(selenian.contact_damage(), 90);
    let drakanian = NpcType::Drakanian.spawn(0.0, 0.0);
    assert_eq!(drakanian.life(), 1000);
    assert_eq!(drakanian.defense(), 28);
    assert_eq!(drakanian.contact_damage(), 80);
}

#[test]
fn corite_matches_the_original() {
    let corite = NpcType::Corite.spawn(0.0, 0.0);
    assert_eq!(corite.life(), 600);
    assert_eq!(corite.defense(), 26);
    assert_eq!(corite.contact_damage(), 70);
}

#[test]
fn pillar_soldiers_match_the_original() {
    let predictor = NpcType::Predictor.spawn(0.0, 0.0);
    assert_eq!(predictor.life(), 700);
    assert_eq!(predictor.defense(), 30);
    assert_eq!(predictor.contact_damage(), 80);
    let vortexian = NpcType::Vortexian.spawn(0.0, 0.0);
    assert_eq!(vortexian.life(), 700);
    assert_eq!(vortexian.defense(), 34);
    assert_eq!(vortexian.contact_damage(), 90);
    let diver = NpcType::StormDiver.spawn(0.0, 0.0);
    assert_eq!(diver.life(), 800);
    assert_eq!(diver.defense(), 40);
    assert_eq!(diver.contact_damage(), 100);
}

#[test]
fn stardust_spiders_match_the_original() {
    let popper = NpcType::TwinklePopper.spawn(0.0, 0.0);
    assert_eq!(popper.life(), 800);
    assert_eq!(popper.defense(), 40);
    assert_eq!(popper.contact_damage(), 70);
    let twinkle = NpcType::Twinkle.spawn(0.0, 0.0);
    assert_eq!(twinkle.life(), 200);
    assert_eq!(twinkle.defense(), 10);
    assert_eq!(twinkle.contact_damage(), 80);
}

#[test]
fn vortex_and_nebula_insects_match_the_original() {
    let hornet = NpcType::AlienHornet.spawn(0.0, 0.0);
    assert_eq!(hornet.life(), 500);
    assert_eq!(hornet.contact_damage(), 75);
    let sucker = NpcType::BrainSuckler.spawn(0.0, 0.0);
    assert_eq!(sucker.life(), 330);
    assert_eq!(sucker.defense(), 34);
    let beast = NpcType::EvolutionBeast.spawn(0.0, 0.0);
    assert_eq!(beast.life(), 850);
    assert_eq!(beast.defense(), 46);
    assert_eq!(beast.contact_damage(), 90);
    let larva = NpcType::AlienLarva.spawn(0.0, 0.0);
    assert_eq!(larva.life(), 200);
    assert_eq!(larva.contact_damage(), 50);
}

#[test]
fn cavern_and_lunar_oddities_match_the_original() {
    let golem = NpcType::RockGolem.spawn(0.0, 0.0);
    assert_eq!(golem.life(), 1000);
    assert_eq!(golem.defense(), 35);
    assert_eq!(golem.contact_damage(), 85);
    let invader = NpcType::FlowInvader.spawn(0.0, 0.0);
    assert_eq!(invader.life(), 1500);
    assert_eq!(invader.defense(), 38);
    let gnome = NpcType::Gnome.spawn(0.0, 0.0);
    assert_eq!(gnome.life(), 25);
    assert_eq!(gnome.contact_damage(), 10);
    let weaver = NpcType::MilkywayWeaverHead.spawn(0.0, 0.0);
    assert_eq!(weaver.life(), 1200);
    assert_eq!(weaver.contact_damage(), 80);
}

#[test]
fn celestial_pillars_are_stationary() {
    let world = World::new(60, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut pillar = NpcType::SolarPillar.spawn(300.0, 300.0);
    assert_eq!(pillar.life(), 20_000);
    assert_eq!(pillar.defense(), 20);
    assert_eq!(pillar.contact_damage(), 0);
    let start = (pillar.x(), pillar.y());
    for _ in 0..120 {
        pillar.update_toward(DT, &world, &registry, Some((100.0, 100.0)));
    }
    assert_eq!((pillar.x(), pillar.y()), start, "pillar moved");
}

#[test]
fn hallowed_mimic_matches_the_original() {
    let mimic = NpcType::HallowedMimic.spawn(0.0, 0.0);
    assert_eq!(mimic.life(), 3500);
    assert_eq!(mimic.defense(), 34);
    assert_eq!(mimic.contact_damage(), 90);
}

#[test]
fn crimson_mimic_matches_the_original() {
    let mimic = NpcType::CrimsonMimic.spawn(0.0, 0.0);
    assert_eq!(mimic.life(), 3500);
    assert_eq!(mimic.defense(), 34);
    assert_eq!(mimic.contact_damage(), 90);
}

#[test]
fn corrupt_mimic_matches_the_original() {
    let mimic = NpcType::CorruptMimic.spawn(0.0, 0.0);
    assert_eq!(mimic.life(), 3500);
    assert_eq!(mimic.defense(), 34);
    assert_eq!(mimic.contact_damage(), 90);
}

#[test]
fn jungle_mimic_matches_the_original() {
    let mimic = NpcType::JungleMimic.spawn(0.0, 0.0);
    assert_eq!(mimic.life(), 3500);
    assert_eq!(mimic.defense(), 34);
    assert_eq!(mimic.contact_damage(), 90);
}

#[test]
fn solar_riders_match_the_original() {
    let sroller = NpcType::Sroller.spawn(0.0, 0.0);
    assert_eq!(sroller.life(), 700);
    assert_eq!(sroller.defense(), 34);
    assert_eq!(sroller.contact_damage(), 80);
    let drakomire = NpcType::Drakomire.spawn(0.0, 0.0);
    assert_eq!(drakomire.life(), 800);
    assert_eq!(drakomire.defense(), 32);
    assert_eq!(drakomire.contact_damage(), 55);
    let rider = NpcType::DrakomireRider.spawn(0.0, 0.0);
    assert_eq!(rider.life(), 800);
    assert_eq!(rider.defense(), 28);
    assert_eq!(rider.contact_damage(), 80);
}

#[test]
fn snatcher_matches_the_original() {
    let snatcher = NpcType::Snatcher.spawn(100.0, 100.0);
    assert_eq!(snatcher.life(), 60);
    assert_eq!(snatcher.defense(), 10);
    assert_eq!(snatcher.contact_damage(), 25);
}

#[test]
fn jungle_plants_and_critters_match_the_original() {
    let snatcher = NpcType::Snatcher.spawn(100.0, 100.0);
    assert_eq!(snatcher.life(), 60);
    assert_eq!(snatcher.defense(), 10);
    assert_eq!(snatcher.contact_damage(), 25);
    let slime = NpcType::JungleSlime.spawn(0.0, 0.0);
    assert_eq!(slime.life(), 60);
    assert_eq!(slime.defense(), 6);
    assert_eq!(slime.contact_damage(), 18);
    let fly = NpcType::Dragonfly.spawn(0.0, 0.0);
    assert_eq!(fly.life(), 5);
    assert_eq!(fly.contact_damage(), 0);
}

#[test]
fn sand_slime_matches_the_original() {
    let slime = NpcType::SandSlime.spawn(0.0, 0.0);
    assert_eq!(slime.life(), 50);
    assert_eq!(slime.defense(), 5);
    assert_eq!(slime.contact_damage(), 15);
}

#[test]
fn desert_dwellers_match_the_original() {
    let tumbler = NpcType::AngryTumbler.spawn(0.0, 0.0);
    assert_eq!(tumbler.life(), 50);
    assert_eq!(tumbler.defense(), 6);
    assert_eq!(tumbler.contact_damage(), 30);
    let reaver = NpcType::FleshReaver.spawn(0.0, 0.0);
    assert_eq!(reaver.life(), 400);
    assert_eq!(reaver.defense(), 22);
    assert_eq!(reaver.contact_damage(), 64);
}

#[test]
fn eternia_crystal_is_stationary() {
    let world = World::new(60, 40).unwrap();
    let registry = TileRegistry::new(true);
    let mut crystal = NpcType::EterniaCrystal.spawn(300.0, 300.0);
    assert_eq!(crystal.life(), 1000);
    assert_eq!(crystal.defense(), 14);
    assert_eq!(crystal.contact_damage(), 0);
    let start = (crystal.x(), crystal.y());
    for _ in 0..60 {
        crystal.update_toward(DT, &world, &registry, Some((100.0, 100.0)));
    }
    assert_eq!((crystal.x(), crystal.y()), start, "crystal moved");
}

#[test]
fn bets_army_boss_matches_the_original() {
    let betsy = NpcType::Betsy.spawn(0.0, 0.0);
    assert_eq!(betsy.life(), 50_000);
    assert_eq!(betsy.defense(), 38);
    assert_eq!(betsy.contact_damage(), 80);
}

#[test]
fn dark_mages_match_the_original() {
    let t1 = NpcType::DarkMageT1.spawn(0.0, 0.0);
    assert_eq!(t1.life(), 800);
    assert_eq!(t1.defense(), 18);
    assert_eq!(t1.contact_damage(), 40);
    let t3 = NpcType::DarkMageT3.spawn(0.0, 0.0);
    assert_eq!(t3.life(), 4_000);
    assert_eq!(t3.defense(), 38);
    assert_eq!(t3.contact_damage(), 90);
}

#[test]
fn ogres_match_the_original() {
    let t2 = NpcType::OgreT2.spawn(0.0, 0.0);
    assert_eq!(t2.life(), 5_000);
    assert_eq!(t2.defense(), 34);
    assert_eq!(t2.contact_damage(), 70);
    let t3 = NpcType::OgreT3.spawn(0.0, 0.0);
    assert_eq!(t3.life(), 13_000);
    assert_eq!(t3.defense(), 40);
    assert_eq!(t3.contact_damage(), 90);
}

#[test]
fn special_slimes_match_the_original() {
    let golden = NpcType::GoldenSlime.spawn(0.0, 0.0);
    assert_eq!(golden.life(), 300);
    assert_eq!(golden.defense(), 5);
    assert_eq!(golden.contact_damage(), 5);
    let slimer = NpcType::Slimer.spawn(0.0, 0.0);
    assert_eq!(slimer.life(), 60);
    assert_eq!(slimer.defense(), 20);
    assert_eq!(slimer.contact_damage(), 45);
    let pinky = NpcType::Pinky.spawn(0.0, 0.0);
    assert_eq!(pinky.life(), 150);
    assert_eq!(pinky.defense(), 5);
    assert_eq!(pinky.contact_damage(), 5);
    let dummy = NpcType::TorchGod.spawn(0.0, 0.0);
    assert_eq!(dummy.life(), 20);
    assert_eq!(dummy.contact_damage(), 0);
}

#[test]
fn boss_parts_match_the_original() {
    let servant = NpcType::ServantOfCthulhu.spawn(0.0, 0.0);
    assert_eq!(servant.life(), 8);
    assert_eq!(servant.contact_damage(), 12);
    let fist = NpcType::GolemFistLeft.spawn(0.0, 0.0);
    assert_eq!(fist.life(), 10_000);
    assert_eq!(fist.defense(), 28);
    assert_eq!(fist.contact_damage(), 59);
}

#[test]
fn skeletron_hand_matches_the_original() {
    let hand = NpcType::SkeletronHand.spawn(0.0, 0.0);
    assert_eq!(hand.life(), 600);
    assert_eq!(hand.defense(), 14);
    assert_eq!(hand.contact_damage(), 20);
}
