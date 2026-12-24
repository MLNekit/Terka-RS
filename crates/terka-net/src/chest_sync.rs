//! Chest contents synchronization (extension message).
//!
//! A client opens a chest by sending a request; the server answers with the
//! full contents. Clients send the full contents back after moving an item.
//! Slot `(0, 0)` is empty.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for chest synchronization.
pub const CHEST_SYNC: u8 = 254;
/// Kind: ask the server for a chest's contents.
pub const CHEST_REQUEST: u8 = 0;
/// Kind: full contents of a chest.
pub const CHEST_CONTENTS: u8 = 1;
/// Kind: the chest no longer exists.
pub const CHEST_REMOVE: u8 = 2;
/// Upper bound on slots in one message.
pub const MAX_CHEST_SLOTS: usize = 64;

/// Chest sync failures.
#[derive(Debug, Error)]
pub enum ChestSyncError {
    /// The frame carries another message.
    #[error("expected Chest Sync ({CHEST_SYNC}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The kind byte is unknown.
    #[error("invalid chest sync kind {0}")]
    InvalidKind(u8),
    /// More slots than [`MAX_CHEST_SLOTS`].
    #[error("{0} chest slots exceed the limit")]
    TooManySlots(usize),
    /// A slot has a stack without an item.
    #[error("chest slot {index} has stack {stack} but no item")]
    InvalidSlot {
        /// Slot index.
        index: usize,
        /// Offending stack size.
        stack: u16,
    },
}

/// One chest slot; `stack == 0` is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChestSlot {
    /// Item type id.
    pub item: u16,
    /// Stack size.
    pub stack: u16,
}

impl ChestSlot {
    /// An empty slot.
    pub const EMPTY: Self = Self { item: 0, stack: 0 };

    /// Whether the slot holds nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stack == 0
    }
}

/// Full or requested contents of one chest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestSync {
    /// Chest tile X.
    pub x: i16,
    /// Chest tile Y.
    pub y: i16,
    /// [`CHEST_REQUEST`] or [`CHEST_CONTENTS`].
    pub kind: u8,
    /// Slot contents in order; empty for a request.
    pub slots: Vec<ChestSlot>,
}

impl ChestSync {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, ChestSyncError> {
        if frame.id != CHEST_SYNC {
            return Err(ChestSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let x = reader.i16()?;
        let y = reader.i16()?;
        let kind = reader.u8()?;
        if kind != CHEST_REQUEST && kind != CHEST_CONTENTS && kind != CHEST_REMOVE {
            return Err(ChestSyncError::InvalidKind(kind));
        }
        let count = usize::from(reader.u8()?);
        if count > MAX_CHEST_SLOTS {
            return Err(ChestSyncError::TooManySlots(count));
        }
        let mut slots = Vec::with_capacity(count);
        for index in 0..count {
            let slot = ChestSlot {
                item: reader.u16()?,
                stack: reader.u16()?,
            };
            if slot.item == 0 && slot.stack != 0 {
                return Err(ChestSyncError::InvalidSlot {
                    index,
                    stack: slot.stack,
                });
            }
            slots.push(slot);
        }
        reader.finish()?;
        Ok(Self { x, y, kind, slots })
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Result<Frame, ChestSyncError> {
        if self.kind != CHEST_REQUEST && self.kind != CHEST_CONTENTS && self.kind != CHEST_REMOVE {
            return Err(ChestSyncError::InvalidKind(self.kind));
        }
        if self.slots.len() > MAX_CHEST_SLOTS {
            return Err(ChestSyncError::TooManySlots(self.slots.len()));
        }
        let mut writer = PacketWriter::new();
        writer.i16(self.x);
        writer.i16(self.y);
        writer.u8(self.kind);
        writer.u8(self.slots.len() as u8);
        for slot in &self.slots {
            writer.u16(slot.item);
            writer.u16(slot.stack);
        }
        Ok(Frame::new(CHEST_SYNC, writer.into_inner()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contents() -> ChestSync {
        ChestSync {
            x: 10,
            y: 20,
            kind: CHEST_CONTENTS,
            slots: vec![
                ChestSlot { item: 2, stack: 5 },
                ChestSlot::EMPTY,
                ChestSlot {
                    item: 9,
                    stack: 100,
                },
            ],
        }
    }

    #[test]
    fn contents_roundtrip() {
        let sync = contents();
        assert_eq!(ChestSync::parse(&sync.to_frame().unwrap()).unwrap(), sync);
    }

    #[test]
    fn request_has_no_slots() {
        let sync = ChestSync {
            x: 1,
            y: 2,
            kind: CHEST_REQUEST,
            slots: Vec::new(),
        };
        let parsed = ChestSync::parse(&sync.to_frame().unwrap()).unwrap();
        assert_eq!(parsed, sync);
    }

    #[test]
    fn removal_roundtrips() {
        let sync = ChestSync {
            x: 3,
            y: 4,
            kind: CHEST_REMOVE,
            slots: Vec::new(),
        };
        let parsed = ChestSync::parse(&sync.to_frame().unwrap()).unwrap();
        assert_eq!(parsed, sync);
    }

    #[test]
    fn unknown_kinds_are_rejected() {
        let mut sync = contents();
        sync.kind = 7;
        assert!(matches!(
            sync.to_frame(),
            Err(ChestSyncError::InvalidKind(7))
        ));
        let mut frame = contents().to_frame().unwrap();
        frame.payload[4] = 7;
        assert!(matches!(
            ChestSync::parse(&frame),
            Err(ChestSyncError::InvalidKind(7))
        ));
    }

    #[test]
    fn a_stack_without_an_item_is_rejected() {
        let mut frame = contents().to_frame().unwrap();
        // Slots start after x(2) + y(2) + kind(1) + count(1).
        frame.payload[6] = 0;
        frame.payload[7] = 0;
        frame.payload[8] = 5;
        frame.payload[9] = 0;
        assert!(matches!(
            ChestSync::parse(&frame),
            Err(ChestSyncError::InvalidSlot { index: 0, stack: 5 })
        ));
    }

    #[test]
    fn too_many_slots_are_rejected() {
        let sync = ChestSync {
            x: 0,
            y: 0,
            kind: CHEST_CONTENTS,
            slots: vec![ChestSlot::EMPTY; MAX_CHEST_SLOTS + 1],
        };
        assert!(matches!(
            sync.to_frame(),
            Err(ChestSyncError::TooManySlots(_))
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(CHEST_SYNC, vec![0; 4]);
        assert!(ChestSync::parse(&frame).is_err());
    }
}
