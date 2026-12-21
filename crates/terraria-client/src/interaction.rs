//! Block mining, placement and door rules.
//!
//! Hit points and pickaxe power are a first-pass heuristic in Terraria's
//! spirit, not extracted game data. They only decide how many hits a block
//! takes; the rules are pure and unit-tested here so the app loop stays thin.

use terraria_core::Tile;

/// Closed door tile id (1x3, solid).
pub const DOOR_CLOSED: u16 = 10;
/// Open door tile id (2x3, pass-through).
pub const DOOR_OPEN: u16 = 11;

/// Style and hinge of a closed door tile.
///
/// Closed doors are 1x3 with `frameY = 54*a + 18*row` and
/// `frameX = 54*b + hinge`; the style is `a + 36*b`.
#[must_use]
pub fn closed_door_style(tile: &Tile) -> Option<(u8, i16)> {
    if !tile.is_active() || tile.block != DOOR_CLOSED || tile.frame_x < 0 || tile.frame_y < 0 {
        return None;
    }
    let sheet = u8::try_from(tile.frame_x / 54).ok()?;
    let part = u8::try_from(tile.frame_y / 54).ok()?;
    let style = sheet.checked_mul(36)?.checked_add(part)?;
    Some((style, tile.frame_x % 54))
}

/// Style and side of an open door tile.
///
/// Open doors are 2x3 with `frameX = 72*b + side*36 + 18*col` and
/// `frameY = 54*a + 18*row`; the style is `a + 36*b` and `side` is `true` for
/// the left-opening panel.
#[must_use]
pub fn open_door_style(tile: &Tile) -> Option<(u8, bool)> {
    if !tile.is_active() || tile.block != DOOR_OPEN || tile.frame_x < 0 || tile.frame_y < 0 {
        return None;
    }
    let sheet = u8::try_from(tile.frame_x / 72).ok()?;
    let part = u8::try_from(tile.frame_y / 54).ok()?;
    let style = sheet.checked_mul(36)?.checked_add(part)?;
    Some((style, tile.frame_x % 72 >= 36))
}

/// Six open-door tiles replacing a closed 1x3 door.
///
/// Ordered column-major: left column top..bottom, then right column
/// top..bottom. `side` opens the panel to the left.
#[must_use]
pub fn open_door_tiles(closed: &[Tile; 3], side: bool) -> Option<[Tile; 6]> {
    let (style, _hinge) = closed_door_style(&closed[0])?;
    let part = i16::from(style % 36);
    let sheet = i16::from(style / 36);
    let side_offset = if side { 36 } else { 0 };
    let mut out = [closed[0]; 6];
    for row in 0..3usize {
        for col in 0..2usize {
            let mut tile = closed[row];
            tile.block = DOOR_OPEN;
            tile.frame_x = 72 * sheet + side_offset + 18 * i16::try_from(col).ok()?;
            tile.frame_y = 54 * part + 18 * i16::try_from(row).ok()?;
            out[col * 3 + row] = tile;
        }
    }
    Some(out)
}

/// Three closed-door tiles replacing an open 2x3 door, top..bottom.
///
/// `hinge` is 0, 18 or 36; the original picks it at random on closing.
#[must_use]
pub fn close_door_tiles(open: &[Tile; 6], hinge: i16) -> Option<[Tile; 3]> {
    if !(0..54).contains(&hinge) || hinge % 18 != 0 {
        return None;
    }
    let (style, _side) = open_door_style(&open[0])?;
    let part = i16::from(style % 36);
    let sheet = i16::from(style / 36);
    let mut out = [open[0]; 3];
    for row in 0..3usize {
        let mut tile = open[row];
        tile.block = DOOR_CLOSED;
        tile.frame_x = 54 * sheet + hinge;
        tile.frame_y = 54 * part + 18 * i16::try_from(row).ok()?;
        out[row] = tile;
    }
    Some(out)
}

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

/// Item dropped by a door tile, by its style.
///
/// The original maps every door style to an item; only the wooden door
/// (style 0) is identified so far.
#[must_use]
pub fn door_drop(tile: &Tile) -> Option<u16> {
    let style = match tile.block {
        DOOR_CLOSED => closed_door_style(tile)?.0,
        DOOR_OPEN => open_door_style(tile)?.0,
        _ => return None,
    };
    match style {
        0 => Some(25), // Wooden Door
        _ => None,
    }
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
    fn doors_convert_between_their_states() {
        let door = |frame_y| Tile {
            active: true,
            block: DOOR_CLOSED,
            frame_x: 18,
            frame_y,
            ..Tile::default()
        };
        let closed = [door(108), door(126), door(144)];
        // a = 2, b = 0, hinge = 18.
        assert_eq!(closed_door_style(&closed[0]), Some((2, 18)));
        let open = open_door_tiles(&closed, false).unwrap();
        assert_eq!((open[0].frame_x, open[0].frame_y), (0, 108));
        assert_eq!((open[3].frame_x, open[3].frame_y), (18, 108));
        assert_eq!(open_door_style(&open[0]), Some((2, false)));
        let back = close_door_tiles(&open, 18).unwrap();
        assert_eq!(back[0].frame_x, 18);
        assert_eq!(back[2].frame_y, 144);
        // Invalid hinges are rejected.
        assert_eq!(close_door_tiles(&open, 20), None);
    }

    #[test]
    fn wooden_doors_drop_their_item() {
        let door = |frame_x, frame_y| Tile {
            active: true,
            block: DOOR_CLOSED,
            frame_x,
            frame_y,
            ..Tile::default()
        };
        // Style 0 is the wooden door.
        assert_eq!(door_drop(&door(0, 0)), Some(25));
        assert_eq!(door_drop(&door(18, 18)), Some(25));
        // Other styles are not mapped yet.
        assert_eq!(door_drop(&door(18, 108)), None);
        assert_eq!(door_drop(&door(54, 0)), None);
        assert_eq!(door_drop(&Tile::default()), None);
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
