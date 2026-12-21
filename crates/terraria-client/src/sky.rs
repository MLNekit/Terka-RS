//! Sky color over the day/night cycle.

use terraria_core::time::day_fraction;

/// Daytime sky in display (sRGB) space, measured from a capture of the original.
const DAY: [f32; 3] = [0.42, 0.50, 0.72];
/// Night sky in display space, the median of a clean sky region in a midnight
/// capture of the original (1920x1080, spawn, `.cache/parity/reference`).
const NIGHT: [f32; 3] = [0.027, 0.035, 0.071];
/// Night ambient sky light as a fraction of daylight, measured from surface
/// tiles far from light sources in the same night capture.
const NIGHT_LIGHT: [f32; 3] = [0.075, 0.10, 0.11];
/// Linear tint of the parallax background at midnight: the per-channel ratio
/// between the night and day captures over the same background region.
const NIGHT_BACKGROUND: [f32; 3] = [0.0045, 0.0045, 0.0041];
/// Share of the cycle over which day fades into night.
const TWILIGHT: f32 = 0.05;

/// Converts a display-space color to linear framebuffer values.
fn linear(color: [f32; 3]) -> [f32; 3] {
    [color[0].powf(2.2), color[1].powf(2.2), color[2].powf(2.2)]
}

/// Display-space sky color before gamma handling.
///
/// The day phase is fully bright and the night phase fully dark, with a short
/// twilight fade at both boundaries.
fn display_color(time: f32) -> [f32; 3] {
    let brightness = brightness(time);
    [
        NIGHT[0] + (DAY[0] - NIGHT[0]) * brightness,
        NIGHT[1] + (DAY[1] - NIGHT[1]) * brightness,
        NIGHT[2] + (DAY[2] - NIGHT[2]) * brightness,
    ]
}

/// Brightness of the sky in `0.0..=1.0`: full during the day, fading through a
/// short twilight at both boundaries.
fn brightness(time: f32) -> f32 {
    let fraction = day_fraction(time);
    if fraction < 0.5 {
        (fraction / TWILIGHT).clamp(0.0, 1.0)
    } else {
        (1.0 - (fraction - 0.5) / TWILIGHT).clamp(0.0, 1.0)
    }
}

/// Sky light color fed into world lighting at `time`.
///
/// Emissive tiles (torches, lava) keep their own brightness; only the ambient
/// sky contribution scales with the cycle.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn sky_light(time: f32) -> [u8; 3] {
    let brightness = brightness(time);
    let channel = |night: f32| {
        ((night + (1.0 - night) * brightness) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        channel(NIGHT_LIGHT[0]),
        channel(NIGHT_LIGHT[1]),
        channel(NIGHT_LIGHT[2]),
    ]
}

/// Linear cloud tint at midnight, from the measured night capture.
const NIGHT_CLOUD: [f32; 3] = [0.0078, 0.0085, 0.0095];

/// Linear tint of the cloud layer at `time`.
#[must_use]
pub fn cloud_tint(time: f32) -> [f32; 4] {
    let brightness = brightness(time);
    [
        NIGHT_CLOUD[0] + (1.0 - NIGHT_CLOUD[0]) * brightness,
        NIGHT_CLOUD[1] + (1.0 - NIGHT_CLOUD[1]) * brightness,
        NIGHT_CLOUD[2] + (1.0 - NIGHT_CLOUD[2]) * brightness,
        1.0,
    ]
}

/// Opacity of the star field at `time`: fully visible at midnight, gone during
/// the day.
#[must_use]
pub fn star_alpha(time: f32) -> f32 {
    1.0 - brightness(time)
}

/// Linear tint multiplied into the parallax background layers at `time`.
///
/// The layers keep their daytime look at noon and dim to the measured night
/// tint at midnight.
#[must_use]
pub fn background_tint(time: f32) -> [f32; 3] {
    let brightness = brightness(time);
    [
        NIGHT_BACKGROUND[0] + (1.0 - NIGHT_BACKGROUND[0]) * brightness,
        NIGHT_BACKGROUND[1] + (1.0 - NIGHT_BACKGROUND[1]) * brightness,
        NIGHT_BACKGROUND[2] + (1.0 - NIGHT_BACKGROUND[2]) * brightness,
    ]
}

/// Sky color for a world time in seconds, in linear framebuffer space.
///
/// Brightness peaks at noon and bottoms out at midnight, smoothly in between.
#[must_use]
pub fn sky_color(time: f32) -> [f32; 3] {
    linear(display_color(time))
}

/// Zenith (top) and horizon (bottom) colors for the sky.
///
/// The horizon is the flat [`sky_color`]; the zenith is a darker, bluer
/// version of it.
#[must_use]
pub fn sky_gradient(time: f32) -> ([f32; 3], [f32; 3]) {
    let horizon = display_color(time);
    // The original's daytime sky is nearly flat; keep a slight darkening.
    let zenith = [horizon[0] * 0.92, horizon[1] * 0.94, horizon[2] * 0.98];
    (linear(zenith), linear(horizon))
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::time::DAY_LENGTH;

    #[test]
    fn noon_is_brighter_than_midnight() {
        let noon = sky_color(DAY_LENGTH * 0.25);
        let midnight = sky_color(DAY_LENGTH * 0.75);
        assert!(noon[2] > midnight[2] + 0.4);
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
        // Linear values of the measured display color 0.42/0.50/0.72.
        assert!((horizon[0] - 0.148).abs() < 0.01, "{horizon:?}");
        assert!((horizon[1] - 0.218).abs() < 0.01, "{horizon:?}");
        assert!((horizon[2] - 0.485).abs() < 0.01, "{horizon:?}");
    }

    #[test]
    fn midnight_matches_the_measured_night_sky() {
        let midnight = sky_color(DAY_LENGTH * 0.75);
        // Linear values of the measured display color 0.027/0.035/0.071.
        assert!((midnight[0] - 0.00035).abs() < 0.0005, "{midnight:?}");
        assert!((midnight[1] - 0.00063).abs() < 0.0005, "{midnight:?}");
        assert!((midnight[2] - 0.00298).abs() < 0.0005, "{midnight:?}");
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
