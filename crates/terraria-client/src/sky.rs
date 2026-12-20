//! Sky color over the day/night cycle.

use terraria_core::time::day_fraction;

/// Daytime sky.
const DAY: [f32; 3] = [0.42, 0.65, 0.95];
/// Night sky.
const NIGHT: [f32; 3] = [0.02, 0.03, 0.09];

/// Sky color for a world time in seconds.
///
/// Brightness peaks at noon and bottoms out at midnight, smoothly in between.
#[must_use]
pub fn sky_color(time: f32) -> [f32; 3] {
    let fraction = day_fraction(time);
    let wave = (fraction * std::f32::consts::TAU).sin();
    let brightness = (wave * 0.5 + 0.5).clamp(0.0, 1.0);
    [
        NIGHT[0] + (DAY[0] - NIGHT[0]) * brightness,
        NIGHT[1] + (DAY[1] - NIGHT[1]) * brightness,
        NIGHT[2] + (DAY[2] - NIGHT[2]) * brightness,
    ]
}

/// Zenith (top) and horizon (bottom) colors for the sky.
///
/// The horizon is the flat [`sky_color`]; the zenith is a darker, bluer
/// version of it.
#[must_use]
pub fn sky_gradient(time: f32) -> ([f32; 3], [f32; 3]) {
    let horizon = sky_color(time);
    let zenith = [
        (horizon[0] * 0.55).clamp(0.0, 1.0),
        (horizon[1] * 0.6).clamp(0.0, 1.0),
        (horizon[2] * 0.8).clamp(0.0, 1.0),
    ];
    (zenith, horizon)
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::time::DAY_LENGTH;

    #[test]
    fn noon_is_brighter_than_midnight() {
        let noon = sky_color(DAY_LENGTH * 0.25);
        let midnight = sky_color(DAY_LENGTH * 0.75);
        assert!(noon[2] > midnight[2] + 0.5);
        assert!(noon[0] > midnight[0]);
    }

    #[test]
    fn colors_stay_in_range() {
        for step in 0..=100u8 {
            let color = sky_color(DAY_LENGTH * f32::from(step) / 100.0);
            for channel in color {
                assert!((0.0..=1.0).contains(&channel), "{channel}");
            }
        }
    }

    #[test]
    fn the_zenith_is_darker_than_the_horizon() {
        let time = DAY_LENGTH * 0.25;
        let (zenith, horizon) = sky_gradient(time);
        for (top, bottom) in zenith.iter().zip(horizon) {
            assert!(top < &bottom, "{zenith:?} vs {horizon:?}");
        }
        assert_eq!(horizon, sky_color(time));
    }

    #[test]
    fn the_cycle_repeats() {
        let start = sky_color(0.0);
        let next = sky_color(DAY_LENGTH);
        for (a, b) in start.iter().zip(next) {
            assert!((a - b).abs() < 0.001);
        }
    }
}
