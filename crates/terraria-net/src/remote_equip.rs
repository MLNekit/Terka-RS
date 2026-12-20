//! Remote equipment broadcast (extension message).
//!
//! The server relays one player's equipped item ids to the other clients so
//! they can label remote players. Zero means an empty slot.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Extension message id for another player's equipment.
pub const REMOTE_EQUIP: u8 = 238;

/// Remote equip failures.
#[derive(Debug, Error)]
pub enum RemoteEquipError {
    /// The frame carries another message.
    #[error("expected Remote Equip ({REMOTE_EQUIP}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
}

/// Equipment of one player, as relayed to the others.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RemoteEquip {
    /// Player slot.
    pub slot: u8,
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

impl RemoteEquip {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, RemoteEquipError> {
        if frame.id != REMOTE_EQUIP {
            return Err(RemoteEquipError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let equip = Self {
            slot: reader.u8()?,
            head: reader.u16()?,
            chest: reader.u16()?,
            legs: reader.u16()?,
            accessory1: reader.u16()?,
            accessory2: reader.u16()?,
        };
        reader.finish()?;
        Ok(equip)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u8(self.slot);
        for item in [
            self.head,
            self.chest,
            self.legs,
            self.accessory1,
            self.accessory2,
        ] {
            writer.u16(item);
        }
        Frame::new(REMOTE_EQUIP, writer.into_inner())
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

    /// Whether nothing is equipped.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        (0..5).all(|index| self.item(index) == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equip() -> RemoteEquip {
        RemoteEquip {
            slot: 2,
            head: 26,
            chest: 27,
            legs: 28,
            accessory1: 36,
            accessory2: 0,
        }
    }

    #[test]
    fn equipment_roundtrips() {
        let equip = equip();
        assert_eq!(RemoteEquip::parse(&equip.to_frame()).unwrap(), equip);
        assert_eq!(equip.item(0), 26);
        assert_eq!(equip.item(4), 0);
        assert!(!equip.is_empty());
        assert!(RemoteEquip::default().is_empty());
    }

    #[test]
    fn wrong_message_and_truncation_are_rejected() {
        assert!(matches!(
            RemoteEquip::parse(&Frame::new(13, vec![])),
            Err(RemoteEquipError::UnexpectedMessage(13))
        ));
        assert!(RemoteEquip::parse(&Frame::new(REMOTE_EQUIP, vec![0; 5])).is_err());
        assert!(RemoteEquip::parse(&Frame::new(REMOTE_EQUIP, vec![0; 12])).is_err());
    }
}
