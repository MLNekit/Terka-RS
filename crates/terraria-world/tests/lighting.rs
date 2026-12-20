//! Lighting propagation tests.

use terraria_core::Tile;
use terraria_world::lighting::{DAYLIGHT, Lighting};
use terraria_world::world::World;

fn opaque(tile: &Tile) -> bool {
    tile.block == 1
}

fn no_emission(_: &Tile) -> Option<[u8; 3]> {
    None
}

#[test]
fn open_air_is_bright() {
    let world = World::new(10, 10).unwrap();
    let light = Lighting::compute(&world, opaque, no_emission);
    assert_eq!(light.at(5, 5), Some(DAYLIGHT));
}

#[test]
fn a_roof_shades_the_space_below() {
    let mut world = World::new(10, 10).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            2,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let light = Lighting::compute(&world, opaque, no_emission);
    let above = light.at(5, 1).unwrap();
    let below = light.at(5, 8).unwrap();
    assert!(below[0] < above[0]);
}

#[test]
fn a_torch_lights_nearby_tiles() {
    let mut world = World::new(20, 20).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            2,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    world.set_tile(
        10,
        10,
        Tile {
            block: 4,
            ..Tile::default()
        },
    );
    let emission = |tile: &Tile| {
        if tile.block == 4 {
            Some([255, 180, 80])
        } else {
            None
        }
    };
    let light = Lighting::compute(&world, opaque, emission);
    let near = light.at(10, 11).unwrap();
    let far = light.at(2, 11).unwrap();
    assert!(near[0] > far[0]);
}

fn emission(tile: &Tile) -> Option<[u8; 3]> {
    if tile.block == 4 {
        Some([255, 180, 80])
    } else {
        None
    }
}

fn assert_matches_full(world: &World, light: &Lighting, context: &str) {
    let full = Lighting::compute(world, opaque, emission);
    for y in 0..world.height() {
        for x in 0..world.width() {
            assert_eq!(
                light.at(x, y),
                full.at(x, y),
                "{context}: mismatch at ({x}, {y})"
            );
        }
    }
}

#[test]
fn update_columns_matches_a_full_recompute() {
    let mut world = World::new(80, 60).unwrap();
    for x in 0..80 {
        world.set_tile(
            x,
            30,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    for y in 25..35 {
        world.set_tile(
            40,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    world.set_tile(
        20,
        20,
        Tile {
            block: 4,
            ..Tile::default()
        },
    );
    let mut light = Lighting::compute(&world, opaque, emission);

    // Mine a hole in the roof.
    world.set_tile(10, 30, Tile::default());
    light.update_columns(&world, 10, 11, opaque, emission);
    assert_matches_full(&world, &light, "after mining");

    // Place a block that shades what was open.
    world.set_tile(
        12,
        10,
        Tile {
            block: 1,
            ..Tile::default()
        },
    );
    light.update_columns(&world, 12, 13, opaque, emission);
    assert_matches_full(&world, &light, "after placing");

    // Move the torch.
    world.set_tile(20, 20, Tile::default());
    light.update_columns(&world, 20, 21, opaque, emission);
    world.set_tile(
        25,
        25,
        Tile {
            block: 4,
            ..Tile::default()
        },
    );
    light.update_columns(&world, 25, 26, opaque, emission);
    assert_matches_full(&world, &light, "after moving the torch");
}
