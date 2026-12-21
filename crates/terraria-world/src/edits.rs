//! Mining and placing blocks.
//!
//! An edit only touches the block layer: walls, liquids, paint and wiring
//! flags survive mining, and placement never overwrites an occupied or wet
//! tile. Callers are responsible for relighting and settling liquids.

use terraria_core::Tile;

use crate::chest::Chest;
use crate::world::World;

/// What a mining operation removed.
#[derive(Debug, Clone, PartialEq)]
pub struct MinedBlock {
    /// The removed tile, as it was before mining.
    pub tile: Tile,
    /// Chest that occupied the tile, including its contents.
    pub chest: Option<Chest>,
}

/// Removes the block at `(x, y)`, keeping wall, liquid, paint and flags.
///
/// A chest on the tile is detached and returned with its contents.
/// Returns `None` when the position is outside the world or holds no block.
pub fn mine(world: &mut World, x: usize, y: usize) -> Option<MinedBlock> {
    let removed = *world.tile(x, y)?;
    if !removed.is_active() {
        return None;
    }
    let chest = world.remove_chest(x, y);
    let mut kept = removed;
    kept.active = false;
    kept.block = 0;
    kept.frame_x = 0;
    kept.frame_y = 0;
    world.set_tile(x, y, kept);
    Some(MinedBlock {
        tile: removed,
        chest,
    })
}

/// Places `block` at `(x, y)` when the tile has no block and no liquid.
///
/// Returns `false` when the position is outside the world or occupied.
pub fn place(world: &mut World, x: usize, y: usize, block: u16) -> bool {
    let Some(tile) = world.tile(x, y).copied() else {
        return false;
    };
    if tile.is_active() || tile.liquid > 0 {
        return false;
    }
    world.set_tile(
        x,
        y,
        Tile {
            active: true,
            block,
            wall: tile.wall,
            wall_paint: tile.wall_paint,
            ..Tile::default()
        },
    )
}

/// Places `wall` at `(x, y)` when the tile has no wall.
///
/// Blocks and liquids do not prevent wall placement, so a wall can be added
/// behind existing terrain. Returns `false` when the position is outside the
/// world or already has a wall.
pub fn place_wall(world: &mut World, x: usize, y: usize, wall: u16) -> bool {
    let Some(tile) = world.tile(x, y).copied() else {
        return false;
    };
    if tile.wall != 0 {
        return false;
    }
    let mut placed = tile;
    placed.wall = wall;
    world.set_tile(x, y, placed)
}

#[cfg(test)]
mod tests {
    use terraria_core::LiquidKind;

    use super::*;

    #[test]
    fn mining_clears_the_block_but_keeps_liquid_and_wall() {
        let mut world = World::new(4, 4).unwrap();
        world.set_tile(
            1,
            2,
            Tile {
                active: true,
                block: 1,
                wall: 9,
                wall_paint: 3,
                liquid: 120,
                liquid_kind: LiquidKind::Water,
                ..Tile::default()
            },
        );
        let removed = mine(&mut world, 1, 2).unwrap();
        assert_eq!(removed.tile.block, 1);
        assert!(removed.chest.is_none());
        let left = world.tile(1, 2).unwrap();
        assert!(!left.is_active());
        assert_eq!(left.wall, 9);
        assert_eq!(left.wall_paint, 3);
        assert_eq!(left.liquid, 120);
        assert_eq!(left.liquid_kind, LiquidKind::Water);
    }

    #[test]
    fn walls_go_behind_existing_blocks() {
        let mut world = World::new(4, 4).unwrap();
        world.set_tile(
            1,
            1,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
        assert!(place_wall(&mut world, 1, 1, 7));
        let tile = world.tile(1, 1).unwrap();
        assert_eq!(tile.wall, 7);
        assert_eq!(tile.block, 1);
        // An occupied wall is not replaced.
        assert!(!place_wall(&mut world, 1, 1, 8));
    }

    #[test]
    fn mining_air_does_nothing() {
        let mut world = World::new(2, 2).unwrap();
        assert!(mine(&mut world, 0, 0).is_none());
        assert!(mine(&mut world, 5, 5).is_none());
    }

    #[test]
    fn mining_a_chest_detaches_it_with_its_contents() {
        use crate::chest::ChestItem;

        let mut world = World::new(4, 4).unwrap();
        world.set_tile(
            2,
            2,
            Tile {
                active: true,
                block: 21,
                ..Tile::default()
            },
        );
        let mut chest = Chest::new();
        chest.add(ChestItem::new(2, 5));
        chest.add(ChestItem::new(9, 1));
        assert!(world.set_chest(2, 2, chest));

        let removed = mine(&mut world, 2, 2).unwrap();
        assert_eq!(removed.tile.block, 21);
        let chest = removed.chest.expect("chest is detached");
        assert_eq!(chest.items()[0], Some(ChestItem::new(2, 5)));
        assert_eq!(chest.items()[1], Some(ChestItem::new(9, 1)));
        assert!(world.chest(2, 2).is_none());
        assert_eq!(world.chest_count(), 0);
    }

    #[test]
    fn placing_fills_an_empty_dry_tile() {
        let mut world = World::new(2, 2).unwrap();
        assert!(place(&mut world, 0, 0, 0));
        let tile = world.tile(0, 0).unwrap();
        assert!(tile.is_active());
        assert_eq!(tile.block, 0);
    }

    #[test]
    fn placing_rejects_occupied_or_wet_tiles() {
        let mut world = World::new(3, 3).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
        world.set_tile(
            1,
            1,
            Tile {
                liquid: 80,
                liquid_kind: LiquidKind::Water,
                ..Tile::default()
            },
        );
        assert!(!place(&mut world, 0, 0, 2));
        assert!(!place(&mut world, 1, 1, 2));
        assert!(!place(&mut world, 9, 9, 2));
    }
}
