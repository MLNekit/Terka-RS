//! Fishing power, bite math and water body measurement.
//!
//! Describes the original's fishing formulas from `docs/specs/fishing.md`.
//! The bobber state machine and item integration build on these pieces.

// Power sums are small integers converted to f32; world sizes are bounded.
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_sign_loss)]

use std::collections::VecDeque;

use terraria_core::LiquidKind;
use terraria_core::time::day_fraction;
use terraria_world::world::World;

/// Largest water body counted, in tiles.
pub const MAX_WATER_TILES: usize = 4096;
/// Smallest fishable water body, in tiles.
pub const MIN_WATER_TILES: usize = 75;
/// Smallest fishable honey body, in tiles.
pub const MIN_HONEY_TILES: usize = 50;
/// Water tiles at which the size penalty disappears.
pub const OPTIMAL_WATER_TILES: usize = 300;
/// Honey tiles at which the size penalty disappears.
pub const OPTIMAL_HONEY_TILES: usize = 200;
/// Catch counter value that starts the bite check.
pub const BITE_THRESHOLD: f32 = 660.0;

/// Fishing rod and gear power.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FishingGear {
    /// Rod power.
    pub rod: u32,
    /// Bait power.
    pub bait: u32,
    /// Sum of item and potion bonuses.
    pub item_bonus: u32,
    /// Chum Bucket bonus (0, 11, 17 or 20).
    pub chum: u32,
}

/// World state that scales fishing power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishingContext {
    /// Cycle time in seconds.
    pub time: f32,
    /// Whether it is raining.
    pub raining: bool,
    /// Whether the sky is cloudy.
    pub cloudy: bool,
    /// Moon phase.
    pub moon: MoonPhase,
    /// Whether a Blood Moon is up.
    pub blood_moon: bool,
    /// Connected liquid tiles around the bobber.
    pub water_tiles: usize,
    /// Liquid under the bobber.
    pub liquid: LiquidKind,
}

/// Moon phase, in the original's eight-night cycle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MoonPhase {
    /// Full moon.
    #[default]
    Full,
    /// Waxing or waning gibbous.
    Gibbous,
    /// First or third quarter.
    Quarter,
    /// Waxing or waning crescent.
    Crescent,
    /// New moon.
    New,
}

impl MoonPhase {
    /// Phase of `day` in the eight-night cycle.
    #[must_use]
    pub fn of_day(day: u32) -> Self {
        match day % 8 {
            0 => Self::Full,
            1 | 7 => Self::Gibbous,
            2 | 6 => Self::Quarter,
            3 | 5 => Self::Crescent,
            _ => Self::New,
        }
    }

    /// Fishing power multiplier of the phase.
    #[must_use]
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Full => 1.1,
            Self::Gibbous => 1.05,
            Self::Quarter => 1.0,
            Self::Crescent => 0.95,
            Self::New => 0.9,
        }
    }
}

/// Clock hour (`4.5` is 4:30) for our compressed cycle.
///
/// Our cycle is symmetric while the original's day is longer than its night,
/// so the day spans 4:30–19:30 and the night 19:30–4:30.
#[must_use]
pub fn clock_hour(time: f32) -> f32 {
    let fraction = day_fraction(time);
    if fraction < 0.5 {
        4.5 + fraction * 30.0
    } else {
        (19.5 + (fraction - 0.5) * 18.0).rem_euclid(24.0)
    }
}

/// Time-of-day multiplier of fishing power.
#[must_use]
pub fn time_multiplier(hour: f32) -> f32 {
    let hour = hour.rem_euclid(24.0);
    if (4.5..6.0).contains(&hour) || (18.0..19.5).contains(&hour) {
        1.3
    } else if (9.0..15.0).contains(&hour) || hour >= 21.3 || hour < 2.7 {
        0.8
    } else {
        1.0
    }
}

/// Weather multiplier: cloudy and rain stack.
#[must_use]
pub fn weather_multiplier(raining: bool, cloudy: bool) -> f32 {
    let mut multiplier = 1.0;
    if cloudy {
        multiplier *= 1.1;
    }
    if raining {
        multiplier *= 1.2;
    }
    multiplier
}

/// Whether a body this size can be fished at all.
///
/// Shimmer and lava cancel fishing in the original; Ocean water needs more
/// tiles but the Ocean biome is not modelled.
#[must_use]
pub fn can_fish(tiles: usize, liquid: LiquidKind) -> bool {
    match liquid {
        LiquidKind::Water => tiles >= MIN_WATER_TILES,
        LiquidKind::Honey => tiles >= MIN_HONEY_TILES,
        _ => false,
    }
}

/// Size multiplier: a linear penalty from the minimum to the optimum.
#[must_use]
pub fn size_factor(tiles: usize, liquid: LiquidKind) -> f32 {
    let optimal = match liquid {
        LiquidKind::Honey => OPTIMAL_HONEY_TILES,
        _ => OPTIMAL_WATER_TILES,
    };
    (tiles as f32 / optimal as f32).min(1.0)
}

/// Fishing power for a rod, bait and world state.
///
/// Time, weather and moon scale the gear power; the Chum Bucket bonus is
/// added unscaled but still suffers the water size penalty.
#[must_use]
pub fn fishing_power(gear: FishingGear, context: FishingContext) -> u32 {
    if !can_fish(context.water_tiles, context.liquid) {
        return 0;
    }
    let base = (gear.rod + gear.bait + gear.item_bonus) as f32;
    let moon = if context.blood_moon {
        1.1
    } else {
        context.moon.multiplier()
    };
    let multiplier = time_multiplier(clock_hour(context.time))
        * weather_multiplier(context.raining, context.cloudy)
        * moon;
    let size = size_factor(context.water_tiles, context.liquid);
    (base * multiplier * size + gear.chum as f32 * size)
        .round()
        .max(0.0) as u32
}

/// Average catch-counter gain per tick.
#[must_use]
pub fn catch_counter_gain(fishing_power: u32) -> f32 {
    2.5 + 23.0 * fishing_power as f32 / 600.0
}

/// Percent chance of a bite once the counter passes [`BITE_THRESHOLD`].
///
/// The wiki notes it reaches 100% at FP 123; the formula gives 99% there and
/// 100% at FP 125, so the clamp keeps the documented ceiling.
#[must_use]
pub fn bite_chance(fishing_power: u32) -> f32 {
    75.0_f32.midpoint(fishing_power as f32).min(100.0)
}

/// Initial reel window in ticks: `FP + 91..240`.
#[must_use]
pub fn reel_time(fishing_power: u32, roll: u32) -> f32 {
    fishing_power as f32 + 91.0 + (roll % 150) as f32
}

/// Chance the bait is consumed on a successful reel.
#[must_use]
pub fn bait_loss_chance(bait_power: u32, tackle_box: bool) -> f32 {
    let base = if tackle_box { 2.0 } else { 1.0 };
    1.0 / (base + bait_power as f32 / 6.0)
}

/// Chance the line snaps while reeling.
#[must_use]
pub fn line_break_chance(high_test_fishing_line: bool) -> f32 {
    if high_test_fishing_line { 0.0 } else { 1.0 / 7.0 }
}

/// Connected liquid tiles of the kind at `(x, y)`.
///
/// A flood fill approximates the original's top-row width times depth; the
/// result is capped at [`MAX_WATER_TILES`].
#[must_use]
pub fn water_body_tiles(world: &World, x: usize, y: usize) -> usize {
    let Some(start) = world.tile(x, y) else {
        return 0;
    };
    if start.liquid == 0 || start.liquid_kind == LiquidKind::None {
        return 0;
    }
    let kind = start.liquid_kind;
    let (width, height) = (world.width(), world.height());
    let mut seen = vec![false; width * height];
    let mut queue = VecDeque::from([(x, y)]);
    seen[y * width + x] = true;
    let mut count = 0;
    while let Some((cx, cy)) = queue.pop_front() {
        count += 1;
        if count >= MAX_WATER_TILES {
            break;
        }
        let neighbours = [
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
        ];
        for (nx, ny) in neighbours {
            if nx >= width || ny >= height {
                continue;
            }
            let index = ny * width + nx;
            if seen[index] {
                continue;
            }
            seen[index] = true;
            let Some(tile) = world.tile(nx, ny) else {
                continue;
            };
            if tile.liquid > 0 && tile.liquid_kind == kind {
                queue.push_back((nx, ny));
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::Tile;
    use terraria_core::time::DAY_LENGTH;

    fn context() -> FishingContext {
        FishingContext {
            time: DAY_LENGTH / 4.0,
            raining: false,
            cloudy: false,
            moon: MoonPhase::Full,
            blood_moon: false,
            water_tiles: OPTIMAL_WATER_TILES,
            liquid: LiquidKind::Water,
        }
    }

    #[test]
    fn the_clock_maps_day_and_night() {
        assert!((clock_hour(0.0) - 4.5).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH / 4.0) - 12.0).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH / 2.0) - 19.5).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH * 0.75) - 0.0).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH) - 4.5).abs() < 0.001);
    }

    #[test]
    fn time_multipliers_follow_the_windows() {
        assert!((time_multiplier(5.0) - 1.3).abs() < 0.001);
        assert!((time_multiplier(19.0) - 1.3).abs() < 0.001);
        assert!((time_multiplier(10.0) - 0.8).abs() < 0.001);
        assert!((time_multiplier(22.0) - 0.8).abs() < 0.001);
        assert!((time_multiplier(1.0) - 0.8).abs() < 0.001);
        assert!((time_multiplier(8.0) - 1.0).abs() < 0.001);
        assert!((time_multiplier(16.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn weather_multipliers_stack() {
        assert!((weather_multiplier(false, false) - 1.0).abs() < 0.001);
        assert!((weather_multiplier(true, false) - 1.2).abs() < 0.001);
        assert!((weather_multiplier(false, true) - 1.1).abs() < 0.001);
        assert!((weather_multiplier(true, true) - 1.32).abs() < 0.001);
    }

    #[test]
    fn moon_phases_cycle_every_eight_nights() {
        assert_eq!(MoonPhase::of_day(0), MoonPhase::Full);
        assert_eq!(MoonPhase::of_day(1), MoonPhase::Gibbous);
        assert_eq!(MoonPhase::of_day(2), MoonPhase::Quarter);
        assert_eq!(MoonPhase::of_day(3), MoonPhase::Crescent);
        assert_eq!(MoonPhase::of_day(4), MoonPhase::New);
        assert_eq!(MoonPhase::of_day(7), MoonPhase::Gibbous);
        assert_eq!(MoonPhase::of_day(8), MoonPhase::Full);
        assert!((MoonPhase::Full.multiplier() - 1.1).abs() < 0.001);
        assert!((MoonPhase::Gibbous.multiplier() - 1.05).abs() < 0.001);
        assert!((MoonPhase::Quarter.multiplier() - 1.0).abs() < 0.001);
        assert!((MoonPhase::Crescent.multiplier() - 0.95).abs() < 0.001);
        assert!((MoonPhase::New.multiplier() - 0.9).abs() < 0.001);
    }

    #[test]
    fn small_bodies_are_penalized() {
        assert!(!can_fish(MIN_WATER_TILES - 1, LiquidKind::Water));
        assert!(can_fish(MIN_WATER_TILES, LiquidKind::Water));
        assert!(!can_fish(MIN_HONEY_TILES - 1, LiquidKind::Honey));
        assert!(can_fish(MIN_HONEY_TILES, LiquidKind::Honey));
        assert!(!can_fish(1000, LiquidKind::Shimmer));
        assert!(!can_fish(1000, LiquidKind::Lava));
        assert!((size_factor(75, LiquidKind::Water) - 0.25).abs() < 0.001);
        assert!((size_factor(300, LiquidKind::Water) - 1.0).abs() < 0.001);
        assert!((size_factor(600, LiquidKind::Water) - 1.0).abs() < 0.001);
        assert!((size_factor(50, LiquidKind::Honey) - 0.25).abs() < 0.001);
        assert!((size_factor(200, LiquidKind::Honey) - 1.0).abs() < 0.001);
    }

    #[test]
    fn fishing_power_combines_gear_and_world() {
        let gear = FishingGear {
            rod: 100,
            bait: 25,
            ..FishingGear::default()
        };
        // Noon: x0.8; full moon: x1.1; 125 * 0.88 = 110.
        assert_eq!(fishing_power(gear, context()), 110);
        // The Chum Bucket bonus is added unscaled.
        let chummed = FishingGear {
            chum: 11,
            ..gear
        };
        assert_eq!(fishing_power(chummed, context()), 121);
        // A Blood Moon replaces the phase multiplier.
        let blood = FishingContext {
            moon: MoonPhase::New,
            blood_moon: true,
            ..context()
        };
        assert_eq!(fishing_power(gear, blood), 110);
        // Too little water gives no power at all.
        let dry = FishingContext {
            water_tiles: 10,
            ..context()
        };
        assert_eq!(fishing_power(gear, dry), 0);
    }

    #[test]
    fn the_catch_counter_grows_with_power() {
        assert!((catch_counter_gain(0) - 2.5).abs() < 0.001);
        assert!((catch_counter_gain(600) - 25.5).abs() < 0.001);
        assert!((catch_counter_gain(123) - 7.215).abs() < 0.001);
    }

    #[test]
    fn bite_chance_reaches_certainty() {
        assert!((bite_chance(0) - 37.5).abs() < 0.001);
        assert!((bite_chance(123) - 99.0).abs() < 0.001);
        assert!((bite_chance(125) - 100.0).abs() < 0.001);
        assert!((bite_chance(400) - 100.0).abs() < 0.001);
    }

    #[test]
    fn reel_window_and_consumption() {
        assert!((reel_time(50, 0) - 141.0).abs() < 0.001);
        assert!((reel_time(50, 149) - 290.0).abs() < 0.001);
        assert!((bait_loss_chance(0, false) - 1.0).abs() < 0.001);
        assert!((bait_loss_chance(6, false) - 0.5).abs() < 0.001);
        assert!((bait_loss_chance(6, true) - 1.0 / 3.0).abs() < 0.001);
        assert!((line_break_chance(false) - 1.0 / 7.0).abs() < 0.001);
        assert!((line_break_chance(true)).abs() < 0.001);
    }

    #[test]
    fn water_bodies_are_counted_by_flood_fill() {
        let mut world = World::new(20, 10).unwrap();
        for x in 5..10 {
            for y in 5..8 {
                world.set_tile(
                    x,
                    y,
                    Tile {
                        liquid: 255,
                        liquid_kind: LiquidKind::Water,
                        ..Tile::default()
                    },
                );
            }
        }
        assert_eq!(water_body_tiles(&world, 5, 5), 15);
        // Out of the pool there is no liquid.
        assert_eq!(water_body_tiles(&world, 0, 0), 0);
        // A separate kind is not connected.
        world.set_tile(
            15,
            5,
            Tile {
                liquid: 255,
                liquid_kind: LiquidKind::Honey,
                ..Tile::default()
            },
        );
        assert_eq!(water_body_tiles(&world, 15, 5), 1);
    }
}
