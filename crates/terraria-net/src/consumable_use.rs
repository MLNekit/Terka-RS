//! Consumable use request (extension message).
//!
//! The client only asks; the server re-checks the item against the
//! authoritative inventory and applies the shared effect table from
//! `terraria_entities::item`.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for a consumable use request.
pub const CONSUMABLE_USE: u8 = 242;

/// Consumable request failures.
#[derive(Debug, Error)]
pub enum ConsumableUseError {
    /// The frame carries another message.
    #[error("expected Consumable Use ({CONSUMABLE_USE}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The item id is zero.
    #[error("consumable item id must not be zero")]
    ZeroItem,
}

/// A request to use one consumable item from the inventory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsumableUse {
    /// Item used.
    pub item: u16,
}

impl ConsumableUse {
    /// Parses the message, rejecting a zero item.
    pub fn parse(frame: &Frame) -> Result<Self, ConsumableUseError> {
        if frame.id != CONSUMABLE_USE {
            return Err(ConsumableUseError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let request = Self {
            item: reader.u16()?,
        };
        reader.finish()?;
        if request.item == 0 {
            return Err(ConsumableUseError::ZeroItem);
        }
        Ok(request)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u16(self.item);
        Frame::new(CONSUMABLE_USE, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_roundtrips() {
        let request = ConsumableUse { item: 16 };
        assert_eq!(ConsumableUse::parse(&request.to_frame()).unwrap(), request);
    }

    #[test]
    fn zero_items_are_rejected() {
        let request = ConsumableUse { item: 0 };
        assert!(matches!(
            ConsumableUse::parse(&request.to_frame()),
            Err(ConsumableUseError::ZeroItem)
        ));
    }

    #[test]
    fn wrong_message_and_truncation_are_rejected() {
        assert!(matches!(
            ConsumableUse::parse(&Frame::new(13, vec![])),
            Err(ConsumableUseError::UnexpectedMessage(13))
        ));
        assert!(ConsumableUse::parse(&Frame::new(CONSUMABLE_USE, vec![1])).is_err());
        assert!(ConsumableUse::parse(&Frame::new(CONSUMABLE_USE, vec![1, 0, 9])).is_err());
    }
}
