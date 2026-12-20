//! Player session slots and reconnect grace handling.
//!
//! Time is passed in by the caller (`f64` seconds), so tests are deterministic
//! and a server loop can drive it from any clock.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Custom extension message: client requests a session slot.
pub const SESSION_REQUEST: u8 = 250;
/// Custom extension message: server assigns a slot and token.
pub const SESSION_RESPONSE: u8 = 251;

/// Session message failures.
#[derive(Debug, Error)]
pub enum SessionMessageError {
    /// The frame carries another message.
    #[error("expected message {expected}, got {found}")]
    UnexpectedMessage {
        /// Expected id.
        expected: u8,
        /// Actual id.
        found: u8,
    },
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
}

/// Client session request; `None` means a fresh connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionRequest {
    /// Token from an earlier session.
    pub token: Option<u64>,
}

impl SessionRequest {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, SessionMessageError> {
        expect(frame, SESSION_REQUEST)?;
        let mut reader = PacketReader::new(&frame.payload);
        let token = if reader.u8()? != 0 {
            Some(reader.u64()?)
        } else {
            None
        };
        reader.finish()?;
        Ok(Self { token })
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u8(u8::from(self.token.is_some()));
        if let Some(token) = self.token {
            writer.u64(token);
        }
        Frame::new(SESSION_REQUEST, writer.into_inner())
    }
}

/// Server session result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionResponse {
    /// Assigned slot.
    pub slot: u8,
    /// Session token.
    pub token: u64,
    /// Whether an earlier session was restored.
    pub reconnected: bool,
}

impl SessionResponse {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, SessionMessageError> {
        expect(frame, SESSION_RESPONSE)?;
        let mut reader = PacketReader::new(&frame.payload);
        let response = Self {
            slot: reader.u8()?,
            token: reader.u64()?,
            reconnected: reader.u8()? != 0,
        };
        reader.finish()?;
        Ok(response)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u8(self.slot);
        writer.u64(self.token);
        writer.u8(u8::from(self.reconnected));
        Frame::new(SESSION_RESPONSE, writer.into_inner())
    }
}

fn expect(frame: &Frame, expected: u8) -> Result<(), SessionMessageError> {
    if frame.id != expected {
        return Err(SessionMessageError::UnexpectedMessage {
            expected,
            found: frame.id,
        });
    }
    Ok(())
}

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
    /// Last input sequence received from the client.
    pub sequence: u32,
    /// Last control bits received from the client.
    pub control: u8,
}

impl PlayerState {
    /// Creates a state with no input received yet.
    #[must_use]
    pub fn new(name: impl Into<String>, x: f32, y: f32, life: i32) -> Self {
        Self {
            name: name.into(),
            x,
            y,
            life,
            sequence: 0,
            control: 0,
        }
    }
}

/// Result of acquiring a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connected {
    /// Assigned slot.
    pub slot: u8,
    /// Session identity token.
    pub token: u64,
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
    tokens: Vec<Option<u64>>,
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
            tokens: vec![None; count],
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

    /// Acquires a free slot for a new connection.
    ///
    /// Slots disconnected within the grace period stay reserved for a
    /// reconnect and are not handed out here. Expired slots are cleared first.
    pub fn connect(&mut self, now: f64) -> Option<Connected> {
        self.expire(now);
        for index in 0..self.slots.len() {
            if self.slots[index] != SlotState::Free {
                continue;
            }
            self.slots[index] = SlotState::Connected;
            self.players[index] = None;
            // Fail closed if the OS CSPRNG is unavailable: no slot is issued.
            let token = getrandom::u64().ok()?;
            self.tokens[index] = Some(token);
            return Some(Connected {
                slot: index as u8,
                token,
                reconnected: false,
            });
        }
        None
    }

    /// Restores a reserved slot by session token.
    pub fn reconnect(&mut self, token: u64, now: f64) -> Option<Connected> {
        self.expire(now);
        for index in 0..self.slots.len() {
            if self.tokens[index] != Some(token)
                || !matches!(self.slots[index], SlotState::Disconnected { .. })
            {
                continue;
            }
            self.slots[index] = SlotState::Connected;
            return Some(Connected {
                slot: index as u8,
                token,
                reconnected: true,
            });
        }
        None
    }

    /// Session token for a slot, if one was issued.
    #[must_use]
    pub fn token(&self, slot: u8) -> Option<u64> {
        self.tokens.get(usize::from(slot)).copied().flatten()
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
                self.tokens[index] = None;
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

    /// Positions of connected players with known state.
    #[must_use]
    pub fn player_positions(&self) -> Vec<(f32, f32)> {
        self.slots
            .iter()
            .zip(self.players.iter())
            .filter(|(state, _)| **state == SlotState::Connected)
            .filter_map(|(_, player)| player.as_ref().map(|player| (player.x, player.y)))
            .collect()
    }

    /// Connected players with their slots and last known state.
    #[must_use]
    pub fn players(&self) -> Vec<(u8, PlayerState)> {
        self.slots
            .iter()
            .zip(self.players.iter())
            .enumerate()
            .filter(|(_, (state, _))| **state == SlotState::Connected)
            .filter_map(|(slot, (_, player))| {
                let slot = u8::try_from(slot).ok()?;
                player.clone().map(|player| (slot, player))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> PlayerState {
        PlayerState::new("Tester", 10.0, 20.0, 100)
    }

    #[test]
    fn reconnect_within_grace_restores_the_player() {
        let mut registry = SessionRegistry::new(2, 5.0);
        let first = registry.connect(0.0).unwrap();
        assert!(!first.reconnected);
        registry.set_player(first.slot, state());
        assert!(registry.disconnect(first.slot, 10.0));
        let second = registry.reconnect(first.token, 12.0).unwrap();
        assert_eq!(second.slot, first.slot);
        assert_eq!(second.token, first.token);
        assert!(second.reconnected);
        assert_eq!(registry.player(second.slot), Some(&state()));
    }

    #[test]
    fn a_new_connection_does_not_steal_a_reserved_slot() {
        let mut registry = SessionRegistry::new(2, 5.0);
        let first = registry.connect(0.0).unwrap();
        registry.disconnect(first.slot, 1.0);
        let fresh = registry.connect(2.0).unwrap();
        assert_ne!(fresh.slot, first.slot);
        assert!(!fresh.reconnected);
        let restored = registry.reconnect(first.token, 2.0).unwrap();
        assert_eq!(restored.slot, first.slot);
        assert!(restored.reconnected);
    }

    #[test]
    fn token_mismatch_is_rejected() {
        let mut registry = SessionRegistry::new(1, 5.0);
        let first = registry.connect(0.0).unwrap();
        registry.disconnect(first.slot, 1.0);
        assert!(
            registry
                .reconnect(first.token.wrapping_add(1), 2.0)
                .is_none()
        );
    }

    #[test]
    fn reconnect_after_grace_starts_clean() {
        let mut registry = SessionRegistry::new(1, 5.0);
        let first = registry.connect(0.0).unwrap();
        registry.set_player(first.slot, state());
        registry.disconnect(first.slot, 10.0);
        assert!(registry.reconnect(first.token, 16.0).is_none());
        let second = registry.connect(16.0).unwrap();
        assert_eq!(second.slot, first.slot);
        assert!(!second.reconnected);
        assert_eq!(registry.token(second.slot), Some(second.token));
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

    #[test]
    fn player_positions_lists_connected_state() {
        let mut registry = SessionRegistry::new(2, 5.0);
        let first = registry.connect(0.0).unwrap();
        let second = registry.connect(0.0).unwrap();
        registry.set_player(first.slot, state());
        registry.disconnect(second.slot, 1.0);
        assert_eq!(registry.player_positions(), vec![(10.0, 20.0)]);
    }

    #[test]
    fn session_messages_roundtrip() {
        for request in [
            SessionRequest { token: None },
            SessionRequest {
                token: Some(0x1234_5678_9abc_def0),
            },
        ] {
            assert_eq!(SessionRequest::parse(&request.to_frame()).unwrap(), request);
        }
        let response = SessionResponse {
            slot: 3,
            token: 42,
            reconnected: true,
        };
        assert_eq!(
            SessionResponse::parse(&response.to_frame()).unwrap(),
            response
        );
    }

    #[test]
    fn session_messages_reject_wrong_ids() {
        assert!(SessionRequest::parse(&Frame::new(1, vec![0])).is_err());
        assert!(SessionResponse::parse(&Frame::new(1, vec![0])).is_err());
    }
}
