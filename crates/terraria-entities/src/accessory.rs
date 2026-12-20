//! Accessories and their passive effects.

/// Number of accessory slots a player has.
pub const ACCESSORY_SLOTS: usize = 2;

/// Passive effects one accessory grants.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AccessoryStats {
    /// Extra defense.
    pub defense: i32,
    /// Extra maximum horizontal speed in pixels per second.
    pub move_speed: f32,
    /// Life restored per second.
    pub regen_per_second: f32,
}

/// Accessory values by item id.
///
/// 35-37 are the shackle, band of regeneration and hermes boots from the
/// client item registry.
#[must_use]
pub fn accessory_stats(item: u16) -> Option<AccessoryStats> {
    Some(match item {
        35 => AccessoryStats {
            defense: 1,
            ..AccessoryStats::default()
        },
        36 => AccessoryStats {
            regen_per_second: 0.5,
            ..AccessoryStats::default()
        },
        37 => AccessoryStats {
            move_speed: 40.0,
            ..AccessoryStats::default()
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_accessories_have_effects() {
        assert_eq!(accessory_stats(35).unwrap().defense, 1);
        assert!(accessory_stats(36).unwrap().regen_per_second > 0.0);
        assert!(accessory_stats(37).unwrap().move_speed > 0.0);
        assert_eq!(accessory_stats(3), None);
    }
}
