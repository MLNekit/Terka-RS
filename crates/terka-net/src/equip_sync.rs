//! Player equipment sync (extension message).
//!
//! The client sends the item ids currently equipped; the server validates
//! them against the shared armor and accessory tables before applying them to
//! its player.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Extension message id for equipped items.
pub const EQUIP_SYNC: u8 = 240;
/// Number of equipped item slots: three armor pieces and two accessories.
pub const EQUIP_SLOTS: usize = 5;

/// Equip sync failures.
#[derive(Debug, Error)]
pub enum EquipSyncError {
    /// The frame carries another message.
    #[error("expected Equip Sync ({EQUIP_SYNC}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
}

/// Equipped item ids, zero when a slot is empty.
///
/// Index order: head, chest, legs, accessory 1, accessory 2.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EquipSync {
    /// Helmet.
    pub head: u16,
    /// Chest piece.
    pub chest: u16,
    /// Legs.
    pub legs: u16,
    /// First accessory.
    pub accessory1: u16,
    /// Second accessory.
    pub accessory2: u16,
}

impl EquipSync {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, EquipSyncError> {
        if frame.id != EQUIP_SYNC {
            return Err(EquipSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let sync = Self {
            head: reader.u16()?,
            chest: reader.u16()?,
            legs: reader.u16()?,
            accessory1: reader.u16()?,
            accessory2: reader.u16()?,
        };
        reader.finish()?;
        Ok(sync)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        for item in [
            self.head,
            self.chest,
            self.legs,
            self.accessory1,
            self.accessory2,
        ] {
            writer.u16(item);
        }
        Frame::new(EQUIP_SYNC, writer.into_inner())
    }

    /// Item id for a slot index (0 head, 1 chest, 2 legs, 3-4 accessories).
    #[must_use]
    pub fn item(&self, index: usize) -> u16 {
        match index {
            0 => self.head,
            1 => self.chest,
            2 => self.legs,
            3 => self.accessory1,
            _ => self.accessory2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equipment_roundtrips() {
        let sync = EquipSync {
            head: 26,
            chest: 27,
            legs: 28,
            accessory1: 36,
            accessory2: 0,
        };
        assert_eq!(EquipSync::parse(&sync.to_frame()).unwrap(), sync);
        assert_eq!(sync.item(0), 26);
        assert_eq!(sync.item(3), 36);
        assert_eq!(sync.item(4), 0);
    }

    #[test]
    fn wrong_message_and_truncation_are_rejected() {
        assert!(matches!(
            EquipSync::parse(&Frame::new(13, vec![])),
            Err(EquipSyncError::UnexpectedMessage(13))
        ));
        assert!(EquipSync::parse(&Frame::new(EQUIP_SYNC, vec![1, 0])).is_err());
        assert!(EquipSync::parse(&Frame::new(EQUIP_SYNC, vec![0; 9])).is_err());
    }
}
