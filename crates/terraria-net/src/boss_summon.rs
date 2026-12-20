//! Boss summon requests (extension message).
//!
//! The client only asks; the server decides which boss an item summons and
//! where it may appear.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for a boss summon request.
pub const BOSS_SUMMON: u8 = 245;

/// Boss summon failures.
#[derive(Debug, Error)]
pub enum BossSummonError {
    /// The frame carries another message.
    #[error("expected Boss Summon ({BOSS_SUMMON}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// A field is zero or not finite.
    #[error("invalid boss summon field")]
    InvalidValue,
}

/// A request to summon a boss with an item at a position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossSummon {
    /// Item used.
    pub item: u16,
    /// Requested position X.
    pub x: f32,
    /// Requested position Y.
    pub y: f32,
}

impl BossSummon {
    /// Parses the message, rejecting a zero item and non-finite geometry.
    pub fn parse(frame: &Frame) -> Result<Self, BossSummonError> {
        if frame.id != BOSS_SUMMON {
            return Err(BossSummonError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let summon = Self {
            item: reader.u16()?,
            x: reader.f32()?,
            y: reader.f32()?,
        };
        reader.finish()?;
        if summon.item == 0 || !summon.x.is_finite() || !summon.y.is_finite() {
            return Err(BossSummonError::InvalidValue);
        }
        Ok(summon)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u16(self.item);
        writer.f32(self.x);
        writer.f32(self.y);
        Frame::new(BOSS_SUMMON, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summon() -> BossSummon {
        BossSummon {
            item: 15,
            x: 100.5,
            y: -20.0,
        }
    }

    #[test]
    fn summon_roundtrips() {
        let request = summon();
        assert_eq!(BossSummon::parse(&request.to_frame()).unwrap(), request);
    }

    #[test]
    fn zero_items_are_rejected() {
        let request = BossSummon {
            item: 0,
            ..summon()
        };
        assert!(matches!(
            BossSummon::parse(&request.to_frame()),
            Err(BossSummonError::InvalidValue)
        ));
    }

    #[test]
    fn non_finite_positions_are_rejected() {
        let request = BossSummon {
            x: f32::NAN,
            ..summon()
        };
        assert!(matches!(
            BossSummon::parse(&request.to_frame()),
            Err(BossSummonError::InvalidValue)
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(BOSS_SUMMON, vec![1, 0]);
        assert!(BossSummon::parse(&frame).is_err());
    }
}
