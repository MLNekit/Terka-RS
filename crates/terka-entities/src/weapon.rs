//! Weapon use cooldown.

use crate::item::{ItemDefinition, WeaponStats};

/// Tracks the cooldown between weapon uses.
#[derive(Debug, Clone, Copy, Default)]
pub struct WeaponUse {
    cooldown: f32,
}

impl WeaponUse {
    /// Creates a ready-to-use weapon state.
    #[must_use]
    pub fn new() -> Self {
        Self { cooldown: 0.0 }
    }

    /// Advances the cooldown.
    pub fn update(&mut self, dt: f32) {
        self.cooldown = (self.cooldown - dt.max(0.0)).max(0.0);
    }

    /// Remaining cooldown in seconds.
    #[must_use]
    pub fn cooldown(&self) -> f32 {
        self.cooldown
    }

    /// Uses `item` if it is a weapon and the cooldown elapsed.
    pub fn try_use(&mut self, item: &ItemDefinition) -> Option<WeaponStats> {
        if self.cooldown > 0.0 {
            return None;
        }
        let weapon = item.weapon?;
        self.cooldown = weapon.use_time.max(0.0);
        Some(weapon)
    }
}
