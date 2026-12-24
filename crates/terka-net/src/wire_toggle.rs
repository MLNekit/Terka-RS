//! Wire toggle request (extension message).
//!
//! The client asks to flip a lever; the server validates the tile and fires
//! its wire component.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Extension message id for a wire toggle.
pub const WIRE_TOGGLE: u8 = 239;

/// Wire toggle failures.
#[derive(Debug, Error)]
pub enum WireToggleError {
    /// The frame carries another message.
    #[error("expected Wire Toggle ({WIRE_TOGGLE}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
}

/// A request to flip the lever at a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WireToggle {
    /// Tile X.
    pub x: u16,
    /// Tile Y.
    pub y: u16,
}

impl WireToggle {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, WireToggleError> {
        if frame.id != WIRE_TOGGLE {
            return Err(WireToggleError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let toggle = Self {
            x: reader.u16()?,
            y: reader.u16()?,
        };
        reader.finish()?;
        Ok(toggle)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u16(self.x);
        writer.u16(self.y);
        Frame::new(WIRE_TOGGLE, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_roundtrip() {
        let toggle = WireToggle { x: 12, y: 34 };
        assert_eq!(WireToggle::parse(&toggle.to_frame()).unwrap(), toggle);
    }

    #[test]
    fn wrong_message_and_truncation_are_rejected() {
        assert!(matches!(
            WireToggle::parse(&Frame::new(13, vec![])),
            Err(WireToggleError::UnexpectedMessage(13))
        ));
        assert!(WireToggle::parse(&Frame::new(WIRE_TOGGLE, vec![1, 0])).is_err());
        assert!(WireToggle::parse(&Frame::new(WIRE_TOGGLE, vec![0; 5])).is_err());
    }
}
