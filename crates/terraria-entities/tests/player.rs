//! Player physics against a small tile world.

use terraria_core::Tile;
use terraria_entities::armor::ArmorSlot;
use terraria_entities::buffs::BuffKind;
use terraria_entities::collision::{TileProperties, TileRegistry};
use terraria_entities::item::ItemStack;
use terraria_entities::player::{CONTROL_JUMP, Input, Player};
use terraria_world::world::World;

const DT: f32 = 1.0 / 60.0;
const TILE: f32 = 16.0;

fn registry() -> TileRegistry {
    TileRegistry::new(true)
}

fn empty_world(width: usize, height: usize) -> World {
    World::new(width, height).unwrap()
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

fn wall(world: &mut World, x: usize) {
    for y in 0..world.height() {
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

fn step(player: &mut Player, world: &World, input: Input, ticks: usize) {
    step_with(player, world, input, ticks, &registry());
}

fn step_with(
    player: &mut Player,
    world: &World,
    input: Input,
    ticks: usize,
    registry: &TileRegistry,
) {
    for _ in 0..ticks {
        player.update(DT, input, world, registry);
    }
}

#[test]
fn falls_and_lands_on_the_floor() {
    let mut world = empty_world(10, 10);
    floor(&mut world, 5);
    let mut player = Player::new(TILE * 2.0, 0.0);
    step(&mut player, &world, Input::default(), 180);
    assert!(player.on_ground());
    assert!(player.y() + player.height() <= 5.0 * TILE + 0.01);
}

#[test]
fn walks_right_on_flat_ground() {
    let mut world = empty_world(20, 10);
    floor(&mut world, 5);
    let mut player = Player::new(TILE, 0.0);
    step(&mut player, &world, Input::default(), 120);
    let start = player.x();
    step(
        &mut player,
        &world,
        Input {
            right: true,
            ..Input::default()
        },
        60,
    );
    assert!(player.x() > start + 20.0);
    assert!(player.on_ground());
}

#[test]
fn stoned_blocks_movement() {
    let mut world = empty_world(20, 10);
    floor(&mut world, 5);
    let mut player = Player::new(TILE, 0.0);
    step(&mut player, &world, Input::default(), 120);
    player.buffs_mut().apply(BuffKind::Stoned, 5.0);
    let start = player.x();
    step(
        &mut player,
        &world,
        Input {
            right: true,
            ..Input::default()
        },
        30,
    );
    assert!((player.x() - start).abs() < 0.01, "stoned player moved");
}

#[test]
fn faces_the_last_walk_direction() {
    let mut world = empty_world(20, 10);
    floor(&mut world, 5);
    let mut player = Player::new(TILE, 0.0);
    step(&mut player, &world, Input::default(), 60);
    assert_eq!(player.facing(), 1.0);
    step(
        &mut player,
        &world,
        Input {
            left: true,
            ..Input::default()
        },
        30,
    );
    assert_eq!(player.facing(), -1.0);
    step(
        &mut player,
        &world,
        Input {
            right: true,
            ..Input::default()
        },
        30,
    );
    assert_eq!(player.facing(), 1.0);
}

#[test]
fn stops_at_a_wall() {
    let mut world = empty_world(20, 10);
    floor(&mut world, 5);
    wall(&mut world, 6);
    let mut player = Player::new(TILE, 0.0);
    step(&mut player, &world, Input::default(), 120);
    step(
        &mut player,
        &world,
        Input {
            right: true,
            ..Input::default()
        },
        300,
    );
    assert!(player.x() + player.width() <= 6.0 * TILE + 0.01);
}

#[test]
fn jumps_only_when_grounded() {
    let mut world = empty_world(10, 10);
    floor(&mut world, 5);
    let mut player = Player::new(TILE, 0.0);
    player.update(
        DT,
        Input {
            jump: true,
            ..Input::default()
        },
        &world,
        &registry(),
    );
    assert!(player.vy() >= 0.0);
    step(&mut player, &world, Input::default(), 120);
    assert!(player.on_ground());
    player.update(
        DT,
        Input {
            jump: true,
            ..Input::default()
        },
        &world,
        &registry(),
    );
    assert!(player.vy() < 0.0);
    assert!(!player.on_ground());
}

#[test]
fn stops_at_a_ceiling() {
    let mut world = empty_world(10, 10);
    floor(&mut world, 8);
    for x in 0..world.width() {
        world.set_tile(
            x,
            3,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut player = Player::new(TILE, 6.0 * TILE);
    step(&mut player, &world, Input::default(), 10);
    let ceiling = 4.0 * TILE;
    for _ in 0..120 {
        player.update(
            DT,
            Input {
                jump: true,
                ..Input::default()
            },
            &world,
            &registry(),
        );
        assert!(player.y() >= ceiling - 0.01);
    }
}

#[test]
fn high_speed_does_not_tunnel_through_floor() {
    let mut world = empty_world(10, 20);
    floor(&mut world, 15);
    let mut player = Player::new(TILE * 2.0, 0.0);
    player.set_velocity(0.0, 5000.0);
    player.update(0.1, Input::default(), &world, &registry());
    assert!(player.y() + player.height() <= 15.0 * TILE + 0.01);
}

#[test]
fn damage_respects_invulnerability_frames() {
    let world = empty_world(50, 50);
    let mut player = Player::new(0.0, 0.0);
    assert!(player.take_damage(10));
    assert_eq!(player.life(), 90);
    assert!(player.is_invulnerable());
    assert!(!player.take_damage(10));
    for _ in 0..2 {
        player.update(0.25, Input::default(), &world, &registry());
    }
    assert!(!player.is_invulnerable());
    assert!(player.take_damage(10));
    assert_eq!(player.life(), 80);
}

#[test]
fn life_never_goes_below_zero() {
    let mut player = Player::new(0.0, 0.0);
    assert!(player.take_damage(1000));
    assert_eq!(player.life(), 0);
    assert!(player.is_dead());
}

#[test]
fn healing_is_clamped_to_max_life() {
    let mut player = Player::new(0.0, 0.0);
    assert!(player.take_damage(30));
    player.heal(10);
    assert_eq!(player.life(), 80);
    player.heal(1000);
    assert_eq!(player.life(), player.max_life());
    player.heal(-5);
    assert_eq!(player.life(), player.max_life());
}

#[test]
fn respawn_restores_life_position_and_immunity() {
    let mut player = Player::new(0.0, 0.0);
    assert!(player.take_damage(1000));
    assert!(player.is_dead());
    player.respawn(100.0, 200.0);
    assert!(!player.is_dead());
    assert_eq!(player.life(), player.max_life());
    assert_eq!((player.x(), player.y()), (100.0, 200.0));
    assert!(player.is_invulnerable());
}

#[test]
fn control_bits_roundtrip_every_input() {
    for bits in 0..=31u8 {
        let input = Input::from_control_bits(bits);
        assert_eq!(Input::from_control_bits(input.to_control_bits()), input);
    }
    let jumping = Input {
        jump: true,
        ..Input::default()
    };
    assert_ne!(jumping.to_control_bits() & CONTROL_JUMP, 0);
}

#[test]
fn lands_on_a_platform_from_above() {
    let mut world = empty_world(10, 10);
    for x in 0..world.width() {
        world.set_tile(
            x,
            5,
            Tile {
                block: 19,
                ..Tile::default()
            },
        );
    }
    let mut registry = registry();
    registry.set(19, TileProperties::PLATFORM);
    let mut player = Player::new(TILE * 2.0, 0.0);
    step_with(&mut player, &world, Input::default(), 180, &registry);
    assert!(player.on_ground());
    assert!((player.y() + player.height() - 5.0 * TILE).abs() < 0.01);

    step_with(
        &mut player,
        &world,
        Input {
            down: true,
            ..Input::default()
        },
        30,
        &registry,
    );
    assert!(player.y() + player.height() > 5.0 * TILE + 1.0);
}

#[test]
fn walks_up_a_slope() {
    let mut world = empty_world(10, 10);
    floor(&mut world, 6);
    world.set_tile(
        5,
        5,
        Tile {
            block: 1,
            flags: 2 << 20, // SlopeDownLeft: lower-left triangle solid
            ..Tile::default()
        },
    );
    let mut player = Player::new(TILE * 2.0, 6.0 * TILE - 42.0);
    step(
        &mut player,
        &world,
        Input {
            right: true,
            ..Input::default()
        },
        300,
    );
    assert!(player.x() > 5.0 * TILE + TILE);
}

#[test]
fn poison_drains_life_over_time() {
    let world = empty_world(10, 10);
    let mut player = Player::new(0.0, 0.0);
    player
        .buffs_mut()
        .apply(terraria_entities::buffs::BuffKind::Poisoned, 1.0);
    for _ in 0..60 {
        player.update(DT, Input::default(), &world, &registry());
    }
    assert!((player.life() - 98).abs() <= 1, "{}", player.life());
}

#[test]
fn regeneration_heals_after_damage() {
    let world = empty_world(10, 10);
    let mut player = Player::new(0.0, 0.0);
    assert!(player.take_damage(20));
    player
        .buffs_mut()
        .apply(terraria_entities::buffs::BuffKind::Regeneration, 1.0);
    for _ in 0..60 {
        player.update(DT, Input::default(), &world, &registry());
    }
    assert!((player.life() - 82).abs() <= 1, "{}", player.life());
}

#[test]
fn respawn_clears_buffs() {
    let mut player = Player::new(0.0, 0.0);
    player
        .buffs_mut()
        .apply(terraria_entities::buffs::BuffKind::OnFire, 5.0);
    player.respawn(0.0, 0.0);
    assert_eq!(player.buffs().entries().len(), 0);
}

#[test]
fn armor_reduces_incoming_damage() {
    let mut player = Player::new(0.0, 0.0);
    for (slot, item) in [
        (ArmorSlot::Head, 26),
        (ArmorSlot::Chest, 27),
        (ArmorSlot::Legs, 28),
    ] {
        player.equip(slot, Some(ItemStack { item, stack: 1 }));
    }
    // 7 from the pieces plus the 2-point full-set bonus.
    assert_eq!(player.defense(), 9);
    assert!(player.take_damage(30));
    // Defense 9 halves to 4 points of reduction.
    assert_eq!(player.life(), 74);
}

#[test]
fn equipping_returns_the_previous_piece() {
    let mut player = Player::new(0.0, 0.0);
    assert_eq!(
        player.equip(ArmorSlot::Head, Some(ItemStack { item: 26, stack: 1 })),
        None
    );
    let previous = player.equip(ArmorSlot::Head, None).unwrap();
    assert_eq!(previous.item, 26);
    assert_eq!(player.defense(), 0);
}

#[test]
fn armor_in_the_wrong_slot_is_ignored() {
    let mut player = Player::new(0.0, 0.0);
    assert_eq!(
        player.equip(ArmorSlot::Head, Some(ItemStack { item: 28, stack: 1 })),
        None
    );
    assert_eq!(player.defense(), 0);
    assert_eq!(player.armor()[0], None);
}

#[test]
fn accessories_add_defense_and_can_be_removed() {
    let mut player = Player::new(0.0, 0.0);
    player.equip_accessory(0, Some(ItemStack { item: 35, stack: 1 }));
    assert_eq!(player.defense(), 1);
    let previous = player.equip_accessory(0, None).unwrap();
    assert_eq!(previous.item, 35);
    assert_eq!(player.defense(), 0);
}

#[test]
fn band_of_regeneration_heals_over_time() {
    let world = empty_world(10, 10);
    let mut player = Player::new(0.0, 0.0);
    assert!(player.take_damage(40));
    player.equip_accessory(0, Some(ItemStack { item: 36, stack: 1 }));
    for _ in 0..(3 * 60) {
        player.update(DT, Input::default(), &world, &registry());
    }
    assert!(player.life() > 60, "{}", player.life());
}

#[test]
fn hermes_boots_raise_top_speed() {
    let world = empty_world(40, 10);
    let run = |player: &mut Player| {
        let mut max = 0.0f32;
        let input = Input {
            right: true,
            ..Input::default()
        };
        for _ in 0..60 {
            player.update(DT, input, &world, &registry());
            max = max.max(player.vx());
        }
        max
    };
    let mut plain = Player::new(0.0, 0.0);
    let mut booted = Player::new(0.0, 0.0);
    booted.equip_accessory(0, Some(ItemStack { item: 37, stack: 1 }));
    assert!(run(&mut booted) > run(&mut plain));
}
