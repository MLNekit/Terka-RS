//! Wire signal propagation over world tiles.

use std::collections::{HashSet, VecDeque};

use terraria_core::Tile;

use crate::world::World;

/// Tile id of pressure plates (all colors share it).
pub const PRESSURE_PLATE: u16 = 135;
/// Tile id of the dart trap.
pub const DART_TRAP: u16 = 137;
/// Tile id of the lever.
pub const LEVER: u16 = 132;

/// Documented wire bits in the packed flag word: red (bit 9), blue (10),
/// green (11) and yellow (21).
const WIRE_MASK: u32 = (1 << 17) | (1 << 18) | (1 << 19) | (1 << 13);

/// Whether the tile carries any wire.
#[must_use]
pub fn is_wired(tile: &Tile) -> bool {
    tile.flags & WIRE_MASK != 0
}

/// Seconds between pulses for a timer tile, if it is one.
///
/// Tile 144 is the 1 second timer, 145 the 3 second timer and 146 the
/// 5 second timer.
#[must_use]
pub fn timer_period(block: u16) -> Option<f32> {
    match block {
        144 => Some(1.0),
        145 => Some(3.0),
        146 => Some(5.0),
        _ => None,
    }
}

/// Propagates a wire signal from `start`.
///
/// Connectivity is 4-neighborhood, and a signal only travels along the wire
/// color it is on: red, blue, green and yellow wires cross without connecting.
/// A tile carrying several colors does not bridge them. Returns the reached
/// tiles including `start`, in BFS order; empty when `start` is not wired.
#[must_use]
pub fn signal_component(world: &World, start: (usize, usize)) -> Vec<(usize, usize)> {
    let start_wires = world.tile(start.0, start.1).map_or(0, Tile::wire_bits);
    if start_wires == 0 {
        return Vec::new();
    }
    let mut seen: HashSet<((usize, usize), u8)> = HashSet::new();
    let mut reached: HashSet<(usize, usize)> = HashSet::new();
    let mut queue = VecDeque::new();
    for color in [1u8, 2, 4, 8] {
        if start_wires & color != 0 {
            seen.insert((start, color));
            queue.push_back((start, color));
        }
    }
    let mut component = Vec::new();
    while let Some((position, color)) = queue.pop_front() {
        if reached.insert(position) {
            component.push(position);
        }
        let (x, y) = position;
        let neighbors = [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ];
        for next in neighbors {
            if seen.contains(&(next, color)) {
                continue;
            }
            let Some(tile) = world.tile(next.0, next.1) else {
                continue;
            };
            if tile.wire_bits() & color == 0 {
                continue;
            }
            seen.insert((next, color));
            queue.push_back((next, color));
        }
    }
    component
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wired_tile() -> Tile {
        Tile {
            flags: 1 << 17,
            ..Tile::default()
        }
    }

    #[test]
    fn a_wire_line_is_one_component() {
        let mut world = World::new(10, 10).unwrap();
        for x in 2..7 {
            world.set_tile(x, 3, wired_tile());
        }
        let component = signal_component(&world, (2, 3));
        assert_eq!(component.len(), 5);
        assert!(component.contains(&(6, 3)));
    }

    #[test]
    fn a_gap_stops_the_signal() {
        let mut world = World::new(10, 10).unwrap();
        for x in [2, 3, 5, 6] {
            world.set_tile(x, 3, wired_tile());
        }
        let component = signal_component(&world, (2, 3));
        assert_eq!(component.len(), 2);
        assert!(!component.contains(&(5, 3)));
    }

    #[test]
    fn diagonals_do_not_connect() {
        let mut world = World::new(10, 10).unwrap();
        world.set_tile(2, 3, wired_tile());
        world.set_tile(3, 4, wired_tile());
        assert_eq!(signal_component(&world, (2, 3)).len(), 1);
    }

    #[test]
    fn different_colors_do_not_connect() {
        let mut world = World::new(10, 10).unwrap();
        world.set_tile(
            2,
            3,
            Tile {
                flags: Tile::RED_WIRE,
                ..Tile::default()
            },
        );
        world.set_tile(
            3,
            3,
            Tile {
                flags: Tile::BLUE_WIRE,
                ..Tile::default()
            },
        );
        assert_eq!(signal_component(&world, (2, 3)), vec![(2, 3)]);
    }

    #[test]
    fn a_two_color_tile_does_not_bridge_colors() {
        let mut world = World::new(10, 10).unwrap();
        world.set_tile(
            2,
            3,
            Tile {
                flags: Tile::RED_WIRE,
                ..Tile::default()
            },
        );
        world.set_tile(
            3,
            3,
            Tile {
                flags: Tile::RED_WIRE | Tile::BLUE_WIRE,
                ..Tile::default()
            },
        );
        world.set_tile(
            4,
            3,
            Tile {
                flags: Tile::BLUE_WIRE,
                ..Tile::default()
            },
        );
        assert_eq!(signal_component(&world, (2, 3)), vec![(2, 3), (3, 3)]);
    }

    #[test]
    fn timer_periods_are_known() {
        assert_eq!(timer_period(144), Some(1.0));
        assert_eq!(timer_period(145), Some(3.0));
        assert_eq!(timer_period(146), Some(5.0));
        assert_eq!(timer_period(1), None);
    }

    #[test]
    fn unwired_starts_have_no_signal() {
        let world = World::new(10, 10).unwrap();
        assert_eq!(signal_component(&world, (2, 3)).len(), 0);
    }
}
