//! Deterministic tile liquid settling.
//!
//! One step moves liquid down into open tiles, then equalizes horizontally
//! with neighbours of the same liquid type. Solid blocks are impassable.
//! Different liquid types never mix here; interactions such as lava + water
//! are a later layer.

use terraria_core::LiquidKind;

use crate::world::World;

/// Rectangular tile region to settle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRegion {
    /// Left tile.
    pub x: usize,
    /// Top tile.
    pub y: usize,
    /// Width in tiles.
    pub width: usize,
    /// Height in tiles.
    pub height: usize,
}

impl TileRegion {
    /// Creates a region.
    #[must_use]
    pub fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Result of settling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LiquidStats {
    /// Number of transfer operations.
    pub transfers: usize,
    /// Number of steps executed.
    pub steps: usize,
}

/// Runs one settling pass over `region`.
pub fn step(world: &mut World, region: TileRegion) -> usize {
    let x0 = region.x.min(world.width());
    let y0 = region.y.min(world.height());
    let x1 = region.x.saturating_add(region.width).min(world.width());
    let y1 = region.y.saturating_add(region.height).min(world.height());
    let mut transfers = 0;
    for y in (y0..y1).rev() {
        for x in x0..x1 {
            let Some((amount, kind)) = liquid(world, x, y) else {
                continue;
            };
            if amount == 0 || kind == LiquidKind::None {
                continue;
            }
            if y + 1 < y1 && can_hold(world, x, y + 1) {
                let (below, below_kind) = liquid(world, x, y + 1).unwrap_or((0, LiquidKind::None));
                if below < 255 && (below == 0 || below_kind == kind) {
                    let moved = amount.min(255 - below);
                    if moved > 0 {
                        transfer(world, (x, y), (x, y + 1), moved, kind);
                        transfers += 1;
                    }
                }
            }
            let Some((amount, kind)) = liquid(world, x, y) else {
                continue;
            };
            if amount <= 1 {
                continue;
            }
            for nx in [x.wrapping_sub(1), x + 1] {
                if nx >= x0 && nx < x1 && can_hold(world, nx, y) {
                    let (neighbor, neighbor_kind) =
                        liquid(world, nx, y).unwrap_or((0, LiquidKind::None));
                    if neighbor_kind != LiquidKind::None && neighbor_kind != kind {
                        continue;
                    }
                    let difference = i32::from(amount) - i32::from(neighbor);
                    if difference > 1 {
                        let moved = (difference / 2) as u8;
                        transfer(world, (x, y), (nx, y), moved, kind);
                        transfers += 1;
                        break;
                    }
                }
            }
        }
    }
    transfers
}

/// Repeats [`step`] until stable or `max_steps` is reached.
pub fn settle(world: &mut World, region: TileRegion, max_steps: usize) -> LiquidStats {
    let mut stats = LiquidStats::default();
    for _ in 0..max_steps {
        let transfers = step(world, region);
        stats.transfers += transfers;
        stats.steps += 1;
        if transfers == 0 {
            break;
        }
    }
    stats
}

/// Total liquid amount in a region.
#[must_use]
pub fn total_liquid(world: &World, region: TileRegion) -> u64 {
    let mut total = 0u64;
    let x1 = region.x.saturating_add(region.width).min(world.width());
    let y1 = region.y.saturating_add(region.height).min(world.height());
    for y in region.y.min(world.height())..y1 {
        for x in region.x.min(world.width())..x1 {
            if let Some(tile) = world.tile(x, y) {
                total += u64::from(tile.liquid);
            }
        }
    }
    total
}

fn liquid(world: &World, x: usize, y: usize) -> Option<(u8, LiquidKind)> {
    world.tile(x, y).map(|tile| (tile.liquid, tile.liquid_kind))
}

fn can_hold(world: &World, x: usize, y: usize) -> bool {
    world.tile(x, y).is_some_and(|tile| !tile.is_active())
}

fn transfer(
    world: &mut World,
    from: (usize, usize),
    to: (usize, usize),
    amount: u8,
    kind: LiquidKind,
) {
    if let Some(source) = world.tile_mut(from.0, from.1) {
        source.liquid = source.liquid.saturating_sub(amount);
        if source.liquid == 0 {
            source.liquid_kind = LiquidKind::None;
        }
    }
    if let Some(target) = world.tile_mut(to.0, to.1) {
        target.liquid = target.liquid.saturating_add(amount);
        target.liquid_kind = kind;
    }
}

#[cfg(test)]
mod tests {
    use terraria_core::Tile;

    use super::*;

    fn water_world(width: usize, height: usize) -> World {
        World::new(width, height).unwrap()
    }

    fn set_water(world: &mut World, x: usize, y: usize, amount: u8) {
        world.set_tile(
            x,
            y,
            Tile {
                liquid: amount,
                liquid_kind: LiquidKind::Water,
                ..Tile::default()
            },
        );
    }

    #[test]
    fn water_falls_down() {
        let mut world = water_world(3, 3);
        set_water(&mut world, 1, 0, 255);
        let transfers = step(&mut world, TileRegion::new(0, 0, 3, 3));
        assert_eq!(transfers, 1);
        assert_eq!(world.tile(1, 0).unwrap().liquid, 0);
        assert_eq!(world.tile(1, 1).unwrap().liquid, 255);
    }

    #[test]
    fn water_spreads_horizontally() {
        let mut world = water_world(3, 1);
        set_water(&mut world, 1, 0, 255);
        settle(&mut world, TileRegion::new(0, 0, 3, 1), 20);
        assert!(world.tile(0, 0).unwrap().liquid > 0);
        assert!(world.tile(2, 0).unwrap().liquid > 0);
    }

    #[test]
    fn a_basin_holds_water() {
        let mut world = water_world(7, 5);
        for x in 0..7 {
            world.set_tile(
                x,
                4,
                Tile {
                    active: true,
                    block: 1,
                    ..Tile::default()
                },
            );
        }
        for y in 0..5 {
            for x in [0, 6] {
                world.set_tile(
                    x,
                    y,
                    Tile {
                        active: true,
                        block: 1,
                        ..Tile::default()
                    },
                );
            }
        }
        set_water(&mut world, 3, 0, 255);
        let before = total_liquid(&world, TileRegion::new(0, 0, 7, 5));
        let stats = settle(&mut world, TileRegion::new(0, 0, 7, 5), 200);
        assert!(stats.transfers > 0);
        let after = total_liquid(&world, TileRegion::new(0, 0, 7, 5));
        assert_eq!(before, after);
        // The water fell to the floor row: it holds all of it and nothing is left above.
        assert_eq!(world.tile(3, 0).unwrap().liquid, 0);
        let floor_total: u32 = (1..6)
            .map(|x| u32::from(world.tile(x, 3).unwrap().liquid))
            .sum();
        assert_eq!(floor_total, 255);
        let floor: Vec<u8> = (1..6).map(|x| world.tile(x, 3).unwrap().liquid).collect();
        assert!(
            floor.iter().all(|&amount| amount > 0),
            "dry bottom: {floor:?}"
        );
    }

    #[test]
    fn solid_floor_blocks_flow() {
        let mut world = water_world(1, 2);
        world.set_tile(
            0,
            1,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
        set_water(&mut world, 0, 0, 100);
        step(&mut world, TileRegion::new(0, 0, 1, 2));
        assert_eq!(world.tile(0, 0).unwrap().liquid, 100);
        assert_eq!(world.tile(0, 1).unwrap().liquid, 0);
    }
}
