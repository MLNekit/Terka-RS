//! Player session slots and reconnect grace handling.
//!
//! Time is passed in by the caller (`f64` seconds), so tests are deterministic
//! and a server loop can drive it from any clock.

/// Player state kept across a short disconnect.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerState {
    /// Player name.
    pub name: String,
    /// Position X.
    pub x: f32,
    /// Position Y.
    pub y: f32,
    /// Current life.
    pub life: i32,
}

/// Result of acquiring a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connected {
    /// Assigned slot.
    pub slot: u8,
    /// Whether a disconnected session was restored.
    pub reconnected: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SlotState {
    Free,
    Connected,
    Disconnected { at: f64 },
}

/// Fixed set of player slots with a reconnect grace period.
#[derive(Debug, Clone)]
pub struct SessionRegistry {
    slots: Vec<SlotState>,
    players: Vec<Option<PlayerState>>,
    grace_seconds: f64,
}

impl SessionRegistry {
    /// Creates up to 255 slots. Larger requests are capped by the `u8` slot id.
    #[must_use]
    pub fn new(max_slots: usize, grace_seconds: f64) -> Self {
        let count = max_slots.min(255);
        Self {
            slots: vec![SlotState::Free; count],
            players: vec![None; count],
            grace_seconds: grace_seconds.max(0.0),
        }
    }

    /// Number of slots.
    #[must_use]
    pub fn max_slots(&self) -> usize {
        self.slots.len()
    }

    /// Grace period in seconds.
    #[must_use]
    pub fn grace_seconds(&self) -> f64 {
        self.grace_seconds
    }

    /// Acquires the first available slot.
    ///
    /// A slot disconnected within the grace period keeps its player state and
    /// reports `reconnected = true`. An expired slot is cleared first.
    pub fn connect(&mut self, now: f64) -> Option<Connected> {
        for index in 0..self.slots.len() {
            match self.slots[index] {
                SlotState::Connected => {}
                SlotState::Free => {
                    self.slots[index] = SlotState::Connected;
                    self.players[index] = None;
                    return Some(Connected {
                        slot: index as u8,
                        reconnected: false,
                    });
                }
                SlotState::Disconnected { at } => {
                    let reconnected = now - at <= self.grace_seconds;
                    self.slots[index] = SlotState::Connected;
                    if !reconnected {
                        self.players[index] = None;
                    }
                    return Some(Connected {
                        slot: index as u8,
                        reconnected,
                    });
                }
            }
        }
        None
    }

    /// Marks a connected slot as disconnected.
    pub fn disconnect(&mut self, slot: u8, now: f64) -> bool {
        let Some(state) = self.slots.get_mut(usize::from(slot)) else {
            return false;
        };
        if *state != SlotState::Connected {
            return false;
        }
        *state = SlotState::Disconnected { at: now };
        true
    }

    /// Clears sessions whose grace period elapsed.
    pub fn expire(&mut self, now: f64) {
        for index in 0..self.slots.len() {
            if let SlotState::Disconnected { at } = self.slots[index]
                && now - at > self.grace_seconds
            {
                self.slots[index] = SlotState::Free;
                self.players[index] = None;
            }
        }
    }

    /// Whether a slot is currently connected.
    #[must_use]
    pub fn is_connected(&self, slot: u8) -> bool {
        self.slots.get(usize::from(slot)) == Some(&SlotState::Connected)
    }

    /// Stores player state for a connected slot.
    pub fn set_player(&mut self, slot: u8, state: PlayerState) -> bool {
        if !self.is_connected(slot) {
            return false;
        }
        self.players[usize::from(slot)] = Some(state);
        true
    }

    /// Player state for a slot, if any.
    #[must_use]
    pub fn player(&self, slot: u8) -> Option<&PlayerState> {
        self.players.get(usize::from(slot))?.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> PlayerState {
        PlayerState {
            name: "Tester".to_owned(),
            x: 10.0,
            y: 20.0,
            life: 100,
        }
    }

    #[test]
    fn reconnect_within_grace_restores_the_player() {
        let mut registry = SessionRegistry::new(2, 5.0);
        let first = registry.connect(0.0).unwrap();
        assert!(!first.reconnected);
        registry.set_player(first.slot, state());
        assert!(registry.disconnect(first.slot, 10.0));
        let second = registry.connect(12.0).unwrap();
        assert_eq!(second.slot, first.slot);
        assert!(second.reconnected);
        assert_eq!(registry.player(second.slot), Some(&state()));
    }

    #[test]
    fn reconnect_after_grace_starts_clean() {
        let mut registry = SessionRegistry::new(1, 5.0);
        let first = registry.connect(0.0).unwrap();
        registry.set_player(first.slot, state());
        registry.disconnect(first.slot, 10.0);
        let second = registry.connect(16.0).unwrap();
        assert_eq!(second.slot, first.slot);
        assert!(!second.reconnected);
        assert!(registry.player(second.slot).is_none());
    }

    #[test]
    fn slots_are_exhausted() {
        let mut registry = SessionRegistry::new(2, 5.0);
        assert!(registry.connect(0.0).is_some());
        assert!(registry.connect(0.0).is_some());
        assert!(registry.connect(0.0).is_none());
    }

    #[test]
    fn disconnected_slots_reject_player_updates() {
        let mut registry = SessionRegistry::new(1, 5.0);
        let slot = registry.connect(0.0).unwrap().slot;
        registry.disconnect(slot, 1.0);
        assert!(!registry.set_player(slot, state()));
    }

    #[test]
    fn expire_clears_old_state() {
        let mut registry = SessionRegistry::new(1, 5.0);
        let slot = registry.connect(0.0).unwrap().slot;
        registry.set_player(slot, state());
        registry.disconnect(slot, 10.0);
        registry.expire(16.0);
        assert!(registry.player(slot).is_none());
        assert!(!registry.is_connected(slot));
    }
}
