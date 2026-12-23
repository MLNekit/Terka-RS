//! Town NPC state: housing detection and passive behavior.
//!
//! The housing helpers are consumed by the server move-in (ADR 0011, Phase 2).
#![allow(dead_code)]

use terraria_core::Rect;
use terraria_world::door::{DOOR_CLOSED, DOOR_OPEN};
use terraria_world::world::World;

use crate::collision::{CollisionKind, TileRegistry, collision_kind};

/// Tile id of Mushroom Grass.
pub const MUSHROOM_GRASS: u16 = 70;
/// Mushroom grass tiles a Truffle house needs around it.
pub const MUSHROOM_BIOME_TILES: usize = 100;
/// Smallest interior area of a house, in tiles.
pub const MIN_HOUSE_AREA: usize = 60;
/// Largest interior area of a house, in tiles.
pub const MAX_HOUSE_AREA: usize = 750;
/// Smallest share of interior tiles backed by a wall.
pub const MIN_WALL_COVERAGE: f32 = 0.5;

/// State of a friendly town NPC.
#[derive(Debug, Clone, Copy)]
pub struct TownState {
    /// Interior bounds of the house, when assigned.
    pub home: Option<Rect>,
    /// Seconds until the next direction change.
    pub wander: f32,
    /// Seconds until the next defensive attack.
    pub attack: f32,
}

impl TownState {
    /// Whether the NPC fits inside its house bounds.
    #[must_use]
    pub fn inside(&self, x: f32, width: f32) -> bool {
        self.home
            .is_none_or(|home| x >= home.x && x + width <= home.x + home.width)
    }
}

/// A room that can house a town NPC, in tile coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct House {
    /// Left interior tile.
    pub left: usize,
    /// Top interior tile.
    pub top: usize,
    /// Right interior tile, exclusive.
    pub right: usize,
    /// Bottom interior tile, exclusive.
    pub bottom: usize,
}

impl House {
    /// Interior width in tiles.
    #[must_use]
    pub fn width(&self) -> usize {
        self.right - self.left
    }

    /// Interior height in tiles.
    #[must_use]
    pub fn height(&self) -> usize {
        self.bottom - self.top
    }

    /// Interior area in tiles.
    #[must_use]
    pub fn area(&self) -> usize {
        self.width() * self.height()
    }

    /// Interior bounds in world pixels.
    #[must_use]
    pub fn rect(&self) -> Rect {
        let tile = super::TILE;
        Rect::new(
            self.left as f32 * tile,
            self.top as f32 * tile,
            self.width() as f32 * tile,
            self.height() as f32 * tile,
        )
    }

    /// Whether two houses share any tile.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }
}

/// Finds an enclosed room inside `scan` (tiles: left, top, width, height).
///
/// A room is a bounded flood fill of non-solid tiles; it is a house when it is
/// 60-750 tiles, has a wall behind at least half of it, has a door or platform
/// entrance, is rectangular, and does not overlap an occupied house.
#[must_use]
pub fn find_house(
    world: &World,
    registry: &TileRegistry,
    scan: (usize, usize, usize, usize),
    occupied: &[House],
) -> Option<House> {
    let (sx, sy, sw, sh) = scan;
    if sw == 0 || sh == 0 {
        return None;
    }
    let mut seen = vec![false; sw * sh];
    for y in 0..sh {
        for x in 0..sw {
            if seen[y * sw + x] {
                continue;
            }
            let (wx, wy) = (sx + x, sy + y);
            if is_boundary(world, registry, wx, wy) {
                continue;
            }
            seen[y * sw + x] = true;
            let mut queue = vec![(wx, wy)];
            let mut inside = Vec::new();
            let mut walls = 0usize;
            let mut entrance = false;
            let mut leaked = false;
            while let Some((cx, cy)) = queue.pop() {
                inside.push((cx, cy));
                if world.tile(cx, cy).is_some_and(|tile| tile.wall != 0) {
                    walls += 1;
                }
                for (dx, dy) in [(0i32, -1), (0, 1), (-1, 0), (1, 0)] {
                    let (Ok(nx), Ok(ny)) = (
                        usize::try_from(cx as i32 + dx),
                        usize::try_from(cy as i32 + dy),
                    ) else {
                        continue;
                    };
                    if nx < sx || ny < sy || nx >= sx + sw || ny >= sy + sh {
                        leaked = true;
                        continue;
                    }
                    let index = (ny - sy) * sw + (nx - sx);
                    if seen[index] {
                        continue;
                    }
                    if is_boundary(world, registry, nx, ny) {
                        // Boundary tiles are shared with other rooms, so they
                        // are never marked seen: each room checks its own.
                        if is_entrance(world, registry, nx, ny) {
                            entrance = true;
                        }
                    } else {
                        seen[index] = true;
                        queue.push((nx, ny));
                    }
                }
            }
            if leaked || !entrance {
                continue;
            }
            if inside.len() < MIN_HOUSE_AREA || inside.len() > MAX_HOUSE_AREA {
                continue;
            }
            if (walls as f32 / inside.len() as f32) < MIN_WALL_COVERAGE {
                continue;
            }
            let left = inside.iter().map(|tile| tile.0).min().unwrap_or(0);
            let top = inside.iter().map(|tile| tile.1).min().unwrap_or(0);
            let right = inside.iter().map(|tile| tile.0).max().unwrap_or(0) + 1;
            let bottom = inside.iter().map(|tile| tile.1).max().unwrap_or(0) + 1;
            let house = House {
                left,
                top,
                right,
                bottom,
            };
            // Reject L-shaped caves: the room must fill its bounding box.
            if house.area() != inside.len() {
                continue;
            }
            if occupied.iter().any(|other| other.overlaps(&house)) {
                continue;
            }
            return Some(house);
        }
    }
    None
}

/// Counts Mushroom Grass tiles in a margin around the house.
#[must_use]
pub fn mushroom_tiles(world: &World, house: &House, margin: usize) -> usize {
    let left = house.left.saturating_sub(margin);
    let top = house.top.saturating_sub(margin);
    let right = house.right + margin;
    let bottom = house.bottom + margin;
    let mut count = 0;
    for y in top..bottom {
        for x in left..right {
            if world
                .tile(x, y)
                .is_some_and(|tile| tile.is_active() && tile.block == MUSHROOM_GRASS)
            {
                count += 1;
            }
        }
    }
    count
}

fn is_boundary(world: &World, registry: &TileRegistry, x: usize, y: usize) -> bool {
    let Some(tile) = world.tile(x, y) else {
        return true;
    };
    if tile.is_active() && matches!(tile.block, DOOR_CLOSED | DOOR_OPEN) {
        return true;
    }
    matches!(
        collision_kind(tile, registry),
        CollisionKind::Solid | CollisionKind::Slope(_) | CollisionKind::HalfBlock
    )
}

fn is_entrance(world: &World, registry: &TileRegistry, x: usize, y: usize) -> bool {
    let Some(tile) = world.tile(x, y) else {
        return false;
    };
    if tile.is_active() && matches!(tile.block, DOOR_CLOSED | DOOR_OPEN) {
        return true;
    }
    matches!(collision_kind(tile, registry), CollisionKind::Platform)
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::Tile;

    fn room(world: &mut World, left: usize, top: usize, w: usize, h: usize, door: bool) {
        for y in top..=top + h + 1 {
            for x in left..=left + w + 1 {
                let edge = x == left || y == top || x == left + w + 1 || y == top + h + 1;
                let tile = if edge {
                    Tile {
                        active: true,
                        block: 1,
                        ..Tile::default()
                    }
                } else {
                    Tile {
                        wall: 1,
                        ..Tile::default()
                    }
                };
                world.set_tile(x, y, tile);
            }
        }
        if door {
            world.set_tile(
                left + w + 1,
                top + h,
                Tile {
                    active: true,
                    block: DOOR_CLOSED,
                    ..Tile::default()
                },
            );
        }
    }

    #[test]
    fn a_walled_room_with_a_door_is_a_house() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 12, 8, true);
        let registry = TileRegistry::new(true);
        let house = find_house(&world, &registry, (0, 0, 40, 30), &[]);
        assert!(house.is_some(), "no house found");
        let house = house.unwrap();
        assert_eq!((house.width(), house.height()), (12, 8));
    }

    #[test]
    fn a_room_without_an_entrance_is_rejected() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 12, 8, false);
        let registry = TileRegistry::new(true);
        assert!(find_house(&world, &registry, (0, 0, 40, 30), &[]).is_none());
    }

    #[test]
    fn a_tiny_room_is_rejected() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 4, 4, true);
        let registry = TileRegistry::new(true);
        assert!(find_house(&world, &registry, (0, 0, 40, 30), &[]).is_none());
    }

    #[test]
    fn an_occupied_house_is_skipped() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 12, 8, true);
        let registry = TileRegistry::new(true);
        let occupied = [House {
            left: 11,
            top: 11,
            right: 23,
            bottom: 19,
        }];
        assert!(find_house(&world, &registry, (0, 0, 40, 30), &occupied).is_none());
    }

    #[test]
    fn mushroom_tiles_are_counted_around_the_house() {
        let mut world = World::new(40, 30).unwrap();
        let house = House {
            left: 10,
            top: 10,
            right: 22,
            bottom: 18,
        };
        for x in 8..24 {
            world.set_tile(
                x,
                20,
                Tile {
                    active: true,
                    block: MUSHROOM_GRASS,
                    ..Tile::default()
                },
            );
        }
        assert_eq!(mushroom_tiles(&world, &house, 12), 16);
    }
}
