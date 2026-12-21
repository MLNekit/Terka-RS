//! Falling tiles: sand and relatives drop when unsupported.
//!
//! One pass moves each unsupported falling tile down by one tile, scanning
//! bottom-up so a stack moves as a unit without duplicating. Liquids do not
//! hold a tile; the destination keeps its wall, paint and liquid.

use terraria_core::Tile;

use crate::liquids::TileRegion;
use crate::world::World;

/// Tile ids that fall when unsupported, from the original's falling set:
/// sand and its variants, silt, slush, the coin piles and the shell pile.
const FALLING: [u16; 11] = [53, 112, 116, 123, 224, 234, 330, 331, 332, 333, 495];

/// Whether `block` falls when the tile below is empty.
#[must_use]
pub fn is_falling(block: u16) -> bool {
    FALLING.contains(&block)
}

/// Damage of a falling block, from the original's falling projectiles
/// (coin piles do none; they are not distinguished here yet).
pub const DAMAGE: i32 = 10;

/// Moves unsupported falling tiles in `region` down one tile.
///
/// Returns the number of tiles that moved.
pub fn step(world: &mut World, region: TileRegion) -> usize {
    step_inner(world, region, &mut |_, _| {})
}

/// Like [`step`], reporting the destination of every moved tile to `on_land`.
fn step_inner(
    world: &mut World,
    region: TileRegion,
    on_land: &mut dyn FnMut(usize, usize),
) -> usize {
    let x0 = region.x.min(world.width());
    let y0 = region.y.min(world.height());
    let x1 = region.x.saturating_add(region.width).min(world.width());
    let y1 = region.y.saturating_add(region.height).min(world.height());
    if y1 <= y0 + 1 || x1 <= x0 {
        return 0;
    }
    let mut moved = 0;
    // Bottom-up: a moved tile lands in a row that is already processed.
    for y in (y0..y1 - 1).rev() {
        for x in x0..x1 {
            let Some(tile) = world.tile(x, y).copied() else {
                continue;
            };
            if !tile.is_active() || !is_falling(tile.block) {
                continue;
            }
            let Some(below) = world.tile(x, y + 1).copied() else {
                continue;
            };
            if below.is_active() {
                // A landing block crushes a half block or slope below it into a
                // full block, like the original does on impact.
                if below.block_shape() != 0 {
                    let mut flattened = below;
                    flattened.flags &= !Tile::SHAPE_MASK;
                    world.set_tile(x, y + 1, flattened);
                }
                continue;
            }
            let mut landed = below;
            landed.active = true;
            landed.block = tile.block;
            landed.frame_x = tile.frame_x;
            landed.frame_y = tile.frame_y;
            let mut vacated = tile;
            vacated.active = false;
            vacated.block = 0;
            vacated.frame_x = 0;
            vacated.frame_y = 0;
            world.set_tile(x, y + 1, landed);
            world.set_tile(x, y, vacated);
            on_land(x, y + 1);
            moved += 1;
        }
    }
    moved
}

/// Steps `region` until nothing moves, bounded by its height.
///
/// Returns the number of tiles that moved in total.
pub fn settle(world: &mut World, region: TileRegion) -> usize {
    settle_landing(world, region, &mut |_, _| {})
}

/// Like [`settle`], reporting the destination of every moved tile to `on_land`.
///
/// A falling block strikes entities standing where it lands.
pub fn settle_landing(
    world: &mut World,
    region: TileRegion,
    on_land: &mut dyn FnMut(usize, usize),
) -> usize {
    let mut total = 0;
    for _ in 0..region.height {
        let moved = step_inner(world, region, on_land);
        if moved == 0 {
            break;
        }
        total += moved;
    }
    total
}

#[cfg(test)]
mod tests {
    use terraria_core::Tile;

    use super::*;

    fn sand() -> Tile {
        Tile {
            active: true,
            block: 53,
            ..Tile::default()
        }
    }

    fn stone() -> Tile {
        Tile {
            active: true,
            block: 1,
            ..Tile::default()
        }
    }

    #[test]
    fn unsupported_sand_falls_one_tile() {
        let mut world = World::new(4, 6).unwrap();
        world.set_tile(1, 2, sand());
        assert_eq!(step(&mut world, TileRegion::new(0, 0, 4, 6)), 1);
        assert!(!world.tile(1, 2).unwrap().is_active());
        assert_eq!(world.tile(1, 3).unwrap().block, 53);
    }

    #[test]
    fn silt_and_slush_fall_too() {
        let mut world = World::new(4, 6).unwrap();
        world.set_tile(
            2,
            2,
            Tile {
                active: true,
                block: 123,
                ..Tile::default()
            },
        );
        assert!(is_falling(123));
        assert!(is_falling(224));
        assert!(!is_falling(1));
        assert_eq!(step(&mut world, TileRegion::new(0, 0, 4, 6)), 1);
        assert_eq!(world.tile(2, 3).unwrap().block, 123);
    }

    #[test]
    fn supported_sand_stays() {
        let mut world = World::new(4, 6).unwrap();
        world.set_tile(1, 2, sand());
        world.set_tile(1, 3, stone());
        assert_eq!(step(&mut world, TileRegion::new(0, 0, 4, 6)), 0);
    }

    #[test]
    fn a_sand_stack_moves_as_a_unit() {
        let mut world = World::new(4, 8).unwrap();
        for y in 2..5 {
            world.set_tile(1, y, sand());
        }
        assert_eq!(step(&mut world, TileRegion::new(0, 0, 4, 8)), 3);
        for y in 3..6 {
            assert_eq!(world.tile(1, y).unwrap().block, 53, "row {y}");
        }
        assert!(!world.tile(1, 2).unwrap().is_active());
    }

    #[test]
    fn sand_keeps_the_destination_wall() {
        let mut world = World::new(4, 6).unwrap();
        world.set_tile(1, 2, sand());
        world.set_tile(
            1,
            3,
            Tile {
                wall: 9,
                ..Tile::default()
            },
        );
        step(&mut world, TileRegion::new(0, 0, 4, 6));
        let landed = world.tile(1, 3).unwrap();
        assert_eq!(landed.block, 53);
        assert_eq!(landed.wall, 9);
    }

    #[test]
    fn landing_crushes_a_half_block_below() {
        let mut world = World::new(4, 6).unwrap();
        world.set_tile(1, 2, sand());
        world.set_tile(
            1,
            3,
            Tile {
                active: true,
                block: 1,
                flags: 1 << 20,
                ..Tile::default()
            },
        );
        assert!(world.tile(1, 3).unwrap().is_half_block());
        step(&mut world, TileRegion::new(0, 0, 4, 6));
        assert!(!world.tile(1, 3).unwrap().is_half_block());
        assert_eq!(world.tile(1, 3).unwrap().block, 1);
        // The sand rests above the now-full block.
        assert_eq!(world.tile(1, 2).unwrap().block, 53);
    }

    #[test]
    fn landings_are_reported() {
        let mut world = World::new(4, 6).unwrap();
        world.set_tile(1, 2, sand());
        let mut landings = Vec::new();
        settle_landing(&mut world, TileRegion::new(0, 0, 4, 6), &mut |x, y| {
            landings.push((x, y));
        });
        assert_eq!(landings, [(1, 3), (1, 4), (1, 5)]);
    }

    #[test]
    fn settle_drops_a_column_to_the_floor() {
        let mut world = World::new(4, 10).unwrap();
        world.set_tile(2, 1, sand());
        world.set_tile(2, 2, sand());
        world.set_tile(2, 9, stone());
        settle(&mut world, TileRegion::new(0, 0, 4, 10));
        assert_eq!(world.tile(2, 7).unwrap().block, 53);
        assert_eq!(world.tile(2, 8).unwrap().block, 53);
        assert!(!world.tile(2, 1).unwrap().is_active());
    }
}
