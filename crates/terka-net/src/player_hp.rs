//! Player HP message (id 16).

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id.
pub const PLAYER_HP: u8 = 16;

/// HP parsing failures.
#[derive(Debug, Error)]
pub enum PlayerHpError {
    /// The frame carries another message.
    #[error("expected Player HP (16), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
}

/// Synchronized player health.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerHp {
    /// Player slot.
    pub slot: u8,
    /// Current life.
    pub hp: i16,
    /// Maximum life.
    pub max_hp: i16,
}

impl PlayerHp {
    /// Parses message 16.
    pub fn parse(frame: &Frame) -> Result<Self, PlayerHpError> {
        if frame.id != PLAYER_HP {
            return Err(PlayerHpError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let hp = Self {
            slot: reader.u8()?,
            hp: reader.i16()?,
            max_hp: reader.i16()?,
        };
        reader.finish()?;
        Ok(hp)
    }

    /// Serializes message 16.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.u8(self.slot);
        writer.i16(self.hp);
        writer.i16(self.max_hp);
        Frame::new(PLAYER_HP, writer.into_inner())
    }
}
