//! Block mining, placement and door rules.
//!
//! Hit points and pickaxe power are a first-pass heuristic in Terraria's
//! spirit, not extracted game data. They only decide how many hits a block
//! takes; the rules are pure and unit-tested here so the app loop stays thin.

pub use terraria_world::door::{
    DOOR_CLOSED, DOOR_OPEN, close_door_tiles, closed_door_style, door_drop, open_door_style,
    open_door_tiles,
};

/// Hit points a block needs before it breaks, or `None` when unbreakable.
#[must_use]
pub fn block_hit_points(block: u16) -> Option<u16> {
    Some(match block {
        4 => 25,              // torch
        0 | 2 | 5 | 53 => 50, // dirt, grass, wood, sand
        6..=9 => 150,         // ores
        _ => 100,             // stone and unknown blocks
    })
}

/// Item dropped when a block is mined, in this prototype's item ids.
#[must_use]
pub fn block_drop(block: u16) -> Option<u16> {
    Some(match block {
        0 | 2 => 5, // dirt
        1 => 6,     // stone
        4 => 2,     // torch
        5 => 7,     // wood
        6 => 9,     // copper ore
        7 => 10,    // iron ore
        8 => 11,    // silver ore
        9 => 12,    // gold ore
        53 => 8,    // sand
        18 => 14,   // work bench
        132 => 39,  // lever
        144 => 40,  // 1 second timer
        _ => return None,
    })
}

/// Pickaxe power of an item, or `None` when it is not a pickaxe.
#[must_use]
pub fn pickaxe_power(item: u16) -> Option<u16> {
    // 13 = Copper Pickaxe.
    (item == 13).then_some(35)
}

/// Block placed by an item, or `None` when the item is not placeable.
#[must_use]
pub fn item_places(item: u16) -> Option<u16> {
    Some(match item {
        2 => 4,    // torch
        5 => 0,    // dirt
        6 => 1,    // stone
        7 => 5,    // wood
        8 => 53,   // sand
        9 => 6,    // copper ore
        10 => 7,   // iron ore
        11 => 8,   // silver ore
        12 => 9,   // gold ore
        14 => 18,  // work bench
        39 => 132, // lever
        40 => 144, // 1 second timer
        _ => return None,
    })
}

/// Shape field after one hammer hit.
///
/// The cycle is full block → half block → slope 1 → 2 → 3 → 4 → full.
#[must_use]
pub fn hammer_shape(shape: u32) -> u32 {
    match shape {
        0..=4 => shape + 1,
        _ => 0,
    }
}

/// Hammer power of an item, or `None` when it is not a hammer.
#[must_use]
pub fn hammer_power(item: u16) -> Option<u16> {
    (item == 46).then_some(100)
}

/// Wall placed by an item, or `None` when the item is not a wall.
#[must_use]
pub fn item_places_wall(item: u16) -> Option<u16> {
    match item {
        45 => Some(1), // wood wall
        _ => None,
    }
}

/// Wire color bit toggled by a wiring item.
///
/// `1` red, `2` blue, `4` green, `8` yellow; `None` for other items.
#[must_use]
pub fn wire_color(item: u16) -> Option<u8> {
    Some(match item {
        38 => 1, // red wrench
        41 => 2, // blue wrench
        42 => 4, // green wrench
        43 => 8, // yellow wrench
        _ => return None,
    })
}

/// Accumulated pickaxe damage on one target tile.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MiningProgress {
    target: Option<(usize, usize)>,
    damage: u16,
}

impl MiningProgress {
    /// Applies one hit. Returns `true` when the block breaks.
    ///
    /// Switching targets discards accumulated damage.
    pub fn hit(&mut self, x: usize, y: usize, power: u16, hit_points: u16) -> bool {
        if self.target != Some((x, y)) {
            self.target = Some((x, y));
            self.damage = 0;
        }
        self.damage = self.damage.saturating_add(power);
        if self.damage >= hit_points {
            self.reset();
            true
        } else {
            false
        }
    }

    /// Damage accumulated on the current target.
    #[must_use]
    pub fn damage(&self) -> u16 {
        self.damage
    }

    /// Current target tile.
    #[must_use]
    pub fn target(&self) -> Option<(usize, usize)> {
        self.target
    }

    /// Forgets the current target and its damage.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirt_breaks_after_two_copper_hits() {
        let mut progress = MiningProgress::default();
        let power = pickaxe_power(13).unwrap();
        let hit_points = block_hit_points(0).unwrap();
        assert!(!progress.hit(3, 4, power, hit_points));
        assert_eq!(progress.damage(), power);
        assert!(progress.hit(3, 4, power, hit_points));
        assert_eq!(progress.damage(), 0);
        assert_eq!(progress.target(), None);
    }

    #[test]
    fn changing_target_resets_damage() {
        let mut progress = MiningProgress::default();
        progress.hit(1, 1, 35, 100);
        assert_eq!(progress.damage(), 35);
        progress.hit(2, 1, 35, 100);
        assert_eq!(progress.damage(), 35);
        assert_eq!(progress.target(), Some((2, 1)));
    }

    #[test]
    fn rules_cover_terrain_round_trip() {
        for block in [0u16, 1, 4, 5, 6, 7, 8, 9, 53] {
            let item = block_drop(block).expect("terrain drops an item");
            assert_eq!(item_places(item), Some(block), "block {block} round-trip");
            assert!(pickaxe_power(item).is_none());
        }
        // Grass drops dirt, which places dirt again.
        assert_eq!(block_drop(2), Some(5));
        assert_eq!(item_places(5), Some(0));
        // Mechanism items round-trip through their tiles.
        assert_eq!(item_places(39), Some(132));
        assert_eq!(block_drop(132), Some(39));
        assert_eq!(item_places(40), Some(144));
        assert_eq!(block_drop(144), Some(40));
    }

    #[test]
    fn the_hammer_cycles_through_every_shape() {
        let mut shape = 0;
        let mut seen = Vec::new();
        for _ in 0..6 {
            shape = hammer_shape(shape);
            seen.push(shape);
        }
        assert_eq!(seen, [1, 2, 3, 4, 5, 0]);
        assert_eq!(hammer_power(46), Some(100));
        assert_eq!(hammer_power(13), None);
    }

    #[test]
    fn wall_items_place_walls() {
        assert_eq!(item_places_wall(45), Some(1));
        assert_eq!(item_places_wall(5), None);
        assert_eq!(item_places(45), None);
    }

    #[test]
    fn wrenches_toggle_their_own_color() {
        assert_eq!(wire_color(38), Some(1));
        assert_eq!(wire_color(41), Some(2));
        assert_eq!(wire_color(42), Some(4));
        assert_eq!(wire_color(43), Some(8));
        assert_eq!(wire_color(1), None);
    }

    #[test]
    fn only_the_pickaxe_mines() {
        assert_eq!(pickaxe_power(13), Some(35));
        assert_eq!(pickaxe_power(1), None);
    }

    #[test]
    fn mining_under_water_lets_the_water_flow() {
        use terraria_core::{LiquidKind, Tile};
        use terraria_world::edits;
        use terraria_world::liquids::{self, TileRegion};
        use terraria_world::world::World;

        let mut world = World::new(8, 8).unwrap();
        for x in 0..8 {
            world.set_tile(
                x,
                6,
                Tile {
                    active: true,
                    block: 1,
                    ..Tile::default()
                },
            );
        }
        world.set_tile(
            4,
            5,
            Tile {
                active: true,
                block: 0,
                ..Tile::default()
            },
        );
        world.set_tile(
            4,
            4,
            Tile {
                liquid: 255,
                liquid_kind: LiquidKind::Water,
                ..Tile::default()
            },
        );

        let mut progress = MiningProgress::default();
        let power = pickaxe_power(13).unwrap();
        let hit_points = block_hit_points(0).unwrap();
        let mut broke = false;
        for _ in 0..10 {
            if progress.hit(4, 5, power, hit_points) {
                broke = true;
                break;
            }
        }
        assert!(broke, "dirt should break within ten copper hits");
        assert!(edits::mine(&mut world, 4, 5).is_some());
        liquids::settle(&mut world, TileRegion::new(0, 0, 8, 8), 16);

        assert_eq!(world.tile(4, 4).unwrap().liquid, 0);
        assert_eq!(
            liquids::total_liquid(&world, TileRegion::new(0, 0, 8, 8)),
            255
        );
    }
}
