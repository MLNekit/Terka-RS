//! World event status (extension message).
//!
//! The server owns events; clients only display the current wave and
//! progress. A kind of `EVENT_NONE` clears the display.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Extension message id for event status.
pub const EVENT_STATUS: u8 = 241;
/// No event is running.
pub const EVENT_NONE: u8 = 0;
/// Goblin invasion.
pub const EVENT_GOBLIN_INVASION: u8 = 1;
/// Blood moon.
pub const EVENT_BLOOD_MOON: u8 = 2;
/// Solar eclipse.
pub const EVENT_SOLAR_ECLIPSE: u8 = 3;
/// Pumpkin Moon.
pub const EVENT_PUMPKIN_MOON: u8 = 4;
/// Frost Moon.
pub const EVENT_FROST_MOON: u8 = 5;
/// Pirate Invasion.
pub const EVENT_PIRATE_INVASION: u8 = 6;
/// Martian Madness.
pub const EVENT_MARTIAN_MADNESS: u8 = 7;
/// Highest wave the protocol accepts.
const MAX_WAVE: u8 = 20;

/// Event status parsing failures.
#[derive(Debug, Error)]
pub enum EventStatusError {
    /// The frame carries another message.
    #[error("expected Event Status ({EVENT_STATUS}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// Fields do not describe a known event.
    #[error("invalid event status")]
    Invalid,
}

/// Current event state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EventStatus {
    /// Event kind.
    pub kind: u8,
    /// Current wave.
    pub wave: u8,
    /// Kills needed for the wave.
    pub required: u16,
    /// Kills in the wave so far.
    pub kills: u16,
}

impl EventStatus {
    /// Status with no event running.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Goblin invasion status.
    #[must_use]
    pub fn invasion(wave: u8, required: u16, kills: u16) -> Self {
        Self {
            kind: EVENT_GOBLIN_INVASION,
            wave,
            required,
            kills,
        }
    }

    /// Blood moon status.
    #[must_use]
    pub fn blood_moon() -> Self {
        Self {
            kind: EVENT_BLOOD_MOON,
            ..Self::default()
        }
    }

    /// Solar eclipse status.
    #[must_use]
    pub fn solar_eclipse() -> Self {
        Self {
            kind: EVENT_SOLAR_ECLIPSE,
            ..Self::default()
        }
    }

    /// Pumpkin Moon status.
    #[must_use]
    pub fn pumpkin_moon(wave: u8, required: u16, kills: u16) -> Self {
        Self {
            kind: EVENT_PUMPKIN_MOON,
            wave,
            required,
            kills,
        }
    }

    /// Frost Moon status.
    #[must_use]
    pub fn frost_moon(wave: u8, required: u16, kills: u16) -> Self {
        Self {
            kind: EVENT_FROST_MOON,
            wave,
            required,
            kills,
        }
    }

    /// Pirate Invasion status.
    #[must_use]
    pub fn pirate_invasion(wave: u8, required: u16, kills: u16) -> Self {
        Self {
            kind: EVENT_PIRATE_INVASION,
            wave,
            required,
            kills,
        }
    }

    /// Martian Madness status.
    #[must_use]
    pub fn martian_madness(wave: u8, required: u16, kills: u16) -> Self {
        Self {
            kind: EVENT_MARTIAN_MADNESS,
            wave,
            required,
            kills,
        }
    }

    /// Parses the message, rejecting fields no known event allows.
    pub fn parse(frame: &Frame) -> Result<Self, EventStatusError> {
        if frame.id != EVENT_STATUS {
            return Err(EventStatusError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let status = Self {
            kind: reader.u8()?,
            wave: reader.u8()?,
            required: reader.u16()?,
            kills: reader.u16()?,
        };
        reader.finish()?;
        status.validate()?;
        Ok(status)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u8(self.kind);
        writer.u8(self.wave);
        writer.u16(self.required);
        writer.u16(self.kills);
        Frame::new(EVENT_STATUS, writer.into_inner())
    }

    fn validate(self) -> Result<(), EventStatusError> {
        let valid = match self.kind {
            EVENT_NONE | EVENT_BLOOD_MOON | EVENT_SOLAR_ECLIPSE => {
                self.wave == 0 && self.required == 0 && self.kills == 0
            }
            EVENT_GOBLIN_INVASION
            | EVENT_PUMPKIN_MOON
            | EVENT_FROST_MOON
            | EVENT_PIRATE_INVASION
            | EVENT_MARTIAN_MADNESS => {
                (1..=MAX_WAVE).contains(&self.wave) && self.kills <= self.required
            }
            _ => false,
        };
        if valid {
            Ok(())
        } else {
            Err(EventStatusError::Invalid)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_roundtrip() {
        for status in [
            EventStatus::none(),
            EventStatus::invasion(2, 7, 3),
            EventStatus::blood_moon(),
            EventStatus::solar_eclipse(),
            EventStatus::pumpkin_moon(3, 12, 4),
            EventStatus::frost_moon(2, 9, 9),
            EventStatus::pirate_invasion(4, 15, 1),
            EventStatus::martian_madness(1, 5, 0),
        ] {
            assert_eq!(EventStatus::parse(&status.to_frame()).unwrap(), status);
        }
    }

    #[test]
    fn inconsistent_fields_are_rejected() {
        for status in [
            EventStatus {
                kind: EVENT_NONE,
                wave: 1,
                ..EventStatus::none()
            },
            EventStatus {
                kind: 9,
                ..EventStatus::none()
            },
            EventStatus {
                required: 3,
                kills: 4,
                ..EventStatus::invasion(1, 3, 4)
            },
            EventStatus::invasion(0, 3, 0),
            EventStatus {
                wave: 1,
                ..EventStatus::blood_moon()
            },
        ] {
            assert!(matches!(
                EventStatus::parse(&status.to_frame()),
                Err(EventStatusError::Invalid)
            ));
        }
    }

    #[test]
    fn wrong_message_and_truncation_are_rejected() {
        assert!(matches!(
            EventStatus::parse(&Frame::new(13, vec![])),
            Err(EventStatusError::UnexpectedMessage(13))
        ));
        assert!(EventStatus::parse(&Frame::new(EVENT_STATUS, vec![1, 1])).is_err());
    }
}
