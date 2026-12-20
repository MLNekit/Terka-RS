//! Day/night cycle shared by client and server.

/// Length of a full day/night cycle in seconds.
pub const DAY_LENGTH: f32 = 120.0;

/// Fraction of the cycle in `0.0..1.0` (0 = dawn, 0.25 = noon, 0.5 = dusk).
#[must_use]
pub fn day_fraction(time: f32) -> f32 {
    if !time.is_finite() {
        return 0.0;
    }
    time.rem_euclid(DAY_LENGTH) / DAY_LENGTH
}

/// Whether `time` is in the night half of the cycle.
#[must_use]
pub fn is_night(time: f32) -> bool {
    day_fraction(time) >= 0.5
}

/// Day phase length in Terraria ticks (15 minutes at 60 ticks per second).
const SAVE_DAY_TICKS: f32 = 54_000.0;
/// Night phase length in Terraria ticks (9 minutes).
const SAVE_NIGHT_TICKS: f32 = 32_400.0;

/// Converts a saved Terraria time (`Main.time` ticks plus the day flag) to our
/// cycle seconds.
///
/// Terraria's day is longer than its night; our cycle is symmetric, so each
/// phase is mapped onto its half.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn from_save(time_ticks: f64, day: bool) -> f32 {
    let ticks = if time_ticks.is_finite() {
        time_ticks.clamp(0.0, f64::from(f32::MAX)) as f32
    } else {
        0.0
    };
    let fraction = if day {
        (ticks / SAVE_DAY_TICKS).clamp(0.0, 1.0) * 0.5
    } else {
        0.5 + (ticks / SAVE_NIGHT_TICKS).clamp(0.0, 1.0) * 0.5
    };
    fraction * DAY_LENGTH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_times_map_onto_the_cycle() {
        assert!((from_save(0.0, true) - 0.0).abs() < 0.001);
        assert!((from_save(27_000.0, true) - DAY_LENGTH / 4.0).abs() < 0.001);
        assert!((from_save(54_000.0, true) - DAY_LENGTH / 2.0).abs() < 0.001);
        assert!((from_save(0.0, false) - DAY_LENGTH / 2.0).abs() < 0.001);
        assert!((from_save(16_200.0, false) - DAY_LENGTH * 0.75).abs() < 0.001);
        // Out-of-range and non-finite values clamp instead of wrapping.
        assert!((from_save(f64::NAN, false) - DAY_LENGTH / 2.0).abs() < 0.001);
        assert!((from_save(1.0e9, true) - DAY_LENGTH / 2.0).abs() < 0.001);
    }

    #[test]
    fn fractions_run_from_dawn_to_dusk() {
        assert!((day_fraction(0.0) - 0.0).abs() < 0.001);
        assert!((day_fraction(DAY_LENGTH / 4.0) - 0.25).abs() < 0.001);
        assert!((day_fraction(DAY_LENGTH / 2.0) - 0.5).abs() < 0.001);
        assert!((day_fraction(DAY_LENGTH) - 0.0).abs() < 0.001);
    }

    #[test]
    fn night_is_the_second_half() {
        assert!(!is_night(0.0));
        assert!(!is_night(DAY_LENGTH * 0.49));
        assert!(is_night(DAY_LENGTH * 0.5));
        assert!(is_night(DAY_LENGTH * 0.75));
        assert!(!is_night(DAY_LENGTH));
    }

    #[test]
    fn negative_and_non_finite_times_are_handled() {
        assert!((day_fraction(-DAY_LENGTH / 4.0) - 0.75).abs() < 0.001);
        assert_eq!(day_fraction(f32::NAN), 0.0);
        assert_eq!(day_fraction(f32::INFINITY), 0.0);
    }
}
