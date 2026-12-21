//! Chunked world storage tests.

use terraria_core::{LiquidKind, Tile};
use terraria_world::chest::{Chest, ChestItem};
use terraria_world::world::{CHUNK_SIZE, World};

fn block(id: u16) -> Tile {
    Tile {
        block: id,
        ..Tile::default()
    }
}

#[test]
fn dimensions_are_split_into_chunks() {
    let world = World::new(130, 70).unwrap();
    assert_eq!(world.width(), 130);
    assert_eq!(world.height(), 70);
    assert_eq!(world.chunks_x(), 3);
    assert_eq!(world.chunks_y(), 2);
    assert_eq!(world.chunk_count(), 6);
}

#[test]
fn tiles_are_addressed_across_chunk_boundaries() {
    let mut world = World::new(130, 70).unwrap();
    for (x, y) in [
        (0, 0),
        (CHUNK_SIZE - 1, 0),
        (CHUNK_SIZE, 0),
        (0, CHUNK_SIZE),
        (129, 69),
    ] {
        assert!(world.set_tile(x, y, block((x + y) as u16)));
    }
    assert_eq!(world.tile(63, 0).unwrap().block, 63);
    assert_eq!(world.tile(64, 0).unwrap().block, 64);
    assert_eq!(world.tile(0, 64).unwrap().block, 64);
    assert_eq!(world.tile(129, 69).unwrap().block, 198);
}

#[test]
fn out_of_bounds_access_is_rejected() {
    let mut world = World::new(10, 10).unwrap();
    assert!(world.tile(10, 0).is_none());
    assert!(world.tile(0, 10).is_none());
    assert!(!world.set_tile(10, 0, block(1)));
}

#[test]
fn chunks_do_not_share_storage() {
    let mut world = World::new(130, 70).unwrap();
    world.set_tile(63, 0, block(7));
    assert_eq!(world.tile(63, 0).unwrap().block, 7);
    assert_eq!(world.tile(64, 0).unwrap().block, 0);
    assert_eq!(world.tile(63, 1).unwrap().block, 0);
}

#[test]
fn liquids_are_kept_per_tile() {
    let mut world = World::new(4, 4).unwrap();
    let tile = Tile {
        liquid: 200,
        liquid_kind: LiquidKind::Lava,
        ..Tile::default()
    };
    assert!(world.set_tile(1, 1, tile));
    assert_eq!(world.tile(1, 1).unwrap().liquid, 200);
    assert_eq!(world.tile(1, 1).unwrap().liquid_kind, LiquidKind::Lava);
}

#[test]
fn zero_dimensions_are_rejected() {
    assert!(World::new(0, 10).is_err());
    assert!(World::new(10, 0).is_err());
}

#[test]
fn chests_are_stored_per_tile() {
    let mut world = World::new(10, 10).unwrap();
    let mut chest = Chest::new();
    chest.add(ChestItem::new(2, 5));
    assert!(world.set_chest(3, 4, chest));
    assert_eq!(world.chest_count(), 1);
    assert!(world.chest(3, 4).is_some());
    assert!(world.chest(4, 4).is_none());

    world.chest_mut(3, 4).unwrap().add(ChestItem::new(9, 1));
    assert_eq!(
        world.chest(3, 4).unwrap().item(1),
        Some(ChestItem::new(9, 1))
    );

    assert!(world.remove_chest(3, 4).is_some());
    assert_eq!(world.chest_count(), 0);
}

#[test]
fn chests_outside_the_world_are_rejected() {
    let mut world = World::new(10, 10).unwrap();
    assert!(!world.set_chest(10, 0, Chest::new()));
    assert!(!world.set_chest(0, 10, Chest::new()));
    assert_eq!(world.chest_count(), 0);
}

#[test]
fn vertical_runs_span_multi_tiles() {
    let mut world = World::new(8, 8).unwrap();
    let solid = |id| Tile {
        active: true,
        block: id,
        ..Tile::default()
    };
    for y in 2..5 {
        world.set_tile(3, y, solid(10));
    }
    // The whole door is one run from any of its tiles.
    assert_eq!(world.vertical_run(3, 3), Some((2, 4)));
    assert_eq!(world.vertical_run(3, 2), Some((2, 4)));
    // A different block ends the run.
    world.set_tile(3, 0, solid(11));
    assert_eq!(world.vertical_run(3, 1), None);
    // Empty tiles have no run.
    assert_eq!(world.vertical_run(4, 3), None);
}
