//! Deterministic world generation tests.

use terraria_world::generation::{WorldGenConfig, generate};

fn config(seed: u64) -> WorldGenConfig {
    WorldGenConfig {
        width: 256,
        height: 128,
        seed,
        dirt_depth: 8,
        cave_threshold: 0.63,
    }
}

fn same_tiles(a: &terraria_world::world::World, b: &terraria_world::world::World) -> bool {
    if (a.width(), a.height()) != (b.width(), b.height()) {
        return false;
    }
    for y in 0..a.height() {
        for x in 0..a.width() {
            if a.tile(x, y) != b.tile(x, y) {
                return false;
            }
        }
    }
    true
}

#[test]
fn same_seed_is_identical() {
    let first = generate(config(1234)).unwrap();
    let second = generate(config(1234)).unwrap();
    assert!(same_tiles(&first.world, &second.world));
    assert_eq!(
        (first.spawn_x, first.spawn_y),
        (second.spawn_x, second.spawn_y)
    );
}

#[test]
fn different_seeds_diverge() {
    let first = generate(config(1)).unwrap();
    let second = generate(config(2)).unwrap();
    assert!(!same_tiles(&first.world, &second.world));
}

#[test]
fn surface_layers_are_grass_dirt_and_stone() {
    let generated = generate(config(99)).unwrap();
    let x = generated.world.width() / 2;
    let surface = (0..generated.world.height())
        .find(|y| generated.world.tile(x, *y).unwrap().is_active())
        .unwrap();
    let grass = generated.world.tile(x, surface).unwrap();
    assert!(grass.is_active());
    assert_eq!(grass.block, 2);
    let dirt = generated.world.tile(x, surface + 1).unwrap();
    assert!(dirt.is_active());
    assert_eq!(dirt.block, 0);
    let stone_count = (surface + 12..generated.world.height())
        .filter(|y| {
            let tile = generated.world.tile(x, *y).unwrap();
            tile.is_active() && tile.block == 1
        })
        .count();
    assert!(stone_count > 0);
}

#[test]
fn spawn_pocket_is_clear() {
    let generated = generate(config(7)).unwrap();
    for dy in 0..4 {
        for dx in -1..=1 {
            let tile = generated
                .world
                .tile(
                    (generated.spawn_x + dx) as usize,
                    (generated.spawn_y + dy) as usize,
                )
                .unwrap();
            assert!(!tile.is_active());
        }
    }
}

#[test]
fn caves_are_carved_below_the_surface() {
    let generated = generate(config(42)).unwrap();
    let mut caves = 0;
    for y in 80..generated.world.height() {
        for x in 0..generated.world.width() {
            if !generated.world.tile(x, y).unwrap().is_active() {
                caves += 1;
            }
        }
    }
    assert!(caves > 100);
}
