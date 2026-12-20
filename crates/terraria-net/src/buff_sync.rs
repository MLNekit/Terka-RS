//! Player buff synchronization (extension message).
//!
//! The server is authoritative for buff and debuff timers: it sends the full
//! active list of a player slot whenever the list changes by a whole second.
//! Clients replace their local list with the received one, so a missed
//! message never leaves a stale buff behind.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Extension message id for player buffs.
pub const BUFF_SYNC: u8 = 243;

/// Longest buff the protocol accepts, in seconds.
const MAX_REMAINING: f32 = 60.0;

/// Buff sync parsing failures.
#[derive(Debug, Error)]
pub enum BuffSyncError {
    /// The frame carries another message.
    #[error("expected Buff Sync ({BUFF_SYNC}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// A remaining time is not a finite value in range.
    #[error("invalid buff time {0}")]
    InvalidTime(f32),
}

/// One active buff.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuffEntry {
    /// Buff id (`terraria_entities::buffs::BuffKind::id`).
    pub kind: u8,
    /// Remaining seconds.
    pub remaining: f32,
}

/// Full active buff list of one player slot.
#[derive(Debug, Clone, PartialEq)]
pub struct BuffSync {
    /// Player slot.
    pub slot: u8,
    /// Active buffs.
    pub buffs: Vec<BuffEntry>,
}

impl BuffSync {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, BuffSyncError> {
        if frame.id != BUFF_SYNC {
            return Err(BuffSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let slot = reader.u8()?;
        let count = reader.u8()?;
        let mut buffs = Vec::with_capacity(usize::from(count));
        for _ in 0..count {
            let kind = reader.u8()?;
            let remaining = reader.f32()?;
            if !remaining.is_finite() || !(0.0..=MAX_REMAINING).contains(&remaining) {
                return Err(BuffSyncError::InvalidTime(remaining));
            }
            buffs.push(BuffEntry { kind, remaining });
        }
        reader.finish()?;
        Ok(Self { slot, buffs })
    }

    /// Serializes the message.
    ///
    /// # Panics
    ///
    /// Panics when there are more than 255 buffs, which the game never has.
    pub fn to_frame(&self) -> Frame {
        let count = u8::try_from(self.buffs.len()).expect("too many buffs");
        let mut writer = PacketWriter::new();
        writer.u8(self.slot);
        writer.u8(count);
        for buff in &self.buffs {
            writer.u8(buff.kind);
            writer.f32(buff.remaining);
        }
        Frame::new(BUFF_SYNC, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffs_roundtrip() {
        let sync = BuffSync {
            slot: 3,
            buffs: vec![
                BuffEntry {
                    kind: 1,
                    remaining: 4.5,
                },
                BuffEntry {
                    kind: 3,
                    remaining: 12.0,
                },
            ],
        };
        assert_eq!(BuffSync::parse(&sync.to_frame()).unwrap(), sync);
    }

    #[test]
    fn empty_list_roundtrips() {
        let sync = BuffSync {
            slot: 0,
            buffs: Vec::new(),
        };
        assert_eq!(BuffSync::parse(&sync.to_frame()).unwrap(), sync);
    }

    #[test]
    fn invalid_times_are_rejected() {
        for remaining in [-1.0, f32::NAN, f32::INFINITY, 61.0] {
            let sync = BuffSync {
                slot: 0,
                buffs: vec![BuffEntry { kind: 1, remaining }],
            };
            assert!(matches!(
                BuffSync::parse(&sync.to_frame()),
                Err(BuffSyncError::InvalidTime(_))
            ));
        }
    }

    #[test]
    fn wrong_message_and_truncation_are_rejected() {
        assert!(matches!(
            BuffSync::parse(&Frame::new(13, vec![])),
            Err(BuffSyncError::UnexpectedMessage(13))
        ));
        // One buff announced but no entry bytes.
        assert!(BuffSync::parse(&Frame::new(BUFF_SYNC, vec![0, 1])).is_err());
        // Trailing bytes after the list.
        assert!(BuffSync::parse(&Frame::new(BUFF_SYNC, vec![0, 0, 9])).is_err());
    }
}
