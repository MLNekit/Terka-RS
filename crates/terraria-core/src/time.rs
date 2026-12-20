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

#[cfg(test)]
mod tests {
    use super::*;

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
