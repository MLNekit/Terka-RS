//! Town NPC state: housing bounds and passive behavior.

use terraria_core::Rect;

/// State of a friendly town NPC.
#[derive(Debug, Clone, Copy)]
pub struct TownState {
    /// Interior bounds of the house, when assigned.
    pub home: Option<Rect>,
    /// Seconds until the next direction change.
    pub wander: f32,
    /// Seconds until the next defensive attack.
    pub attack: f32,
}

impl TownState {
    /// Whether the NPC is inside its house bounds.
    #[must_use]
    pub fn inside(&self, x: f32, width: f32) -> bool {
        self.home.is_none_or(|home| {
            x >= home.x && x + width <= home.x + home.width
        })
    }
}
