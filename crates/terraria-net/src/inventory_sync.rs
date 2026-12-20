//! Inventory synchronization (extension message).
//!
//! Sends one player's full inventory: every slot plus the selected hotbar
//! slot. Slot `(0, 0)` is empty.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for inventory synchronization.
pub const INVENTORY_SYNC: u8 = 248;
/// Upper bound on slots in one message.
pub const MAX_INVENTORY_SLOTS: usize = 100;

/// Inventory sync failures.
#[derive(Debug, Error)]
pub enum InventorySyncError {
    /// The frame carries another message.
    #[error("expected Inventory Sync ({INVENTORY_SYNC}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// More slots than [`MAX_INVENTORY_SLOTS`].
    #[error("{0} inventory slots exceed the limit")]
    TooManySlots(usize),
    /// A slot has a stack without an item.
    #[error("inventory slot {index} has stack {stack} but no item")]
    InvalidSlot {
        /// Slot index.
        index: usize,
        /// Offending stack size.
        stack: u16,
    },
    /// The selected slot does not exist.
    #[error("selected slot {0} is out of range")]
    InvalidSelection(u8),
}

/// One inventory slot; `stack == 0` is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InventoryItem {
    /// Item type id.
    pub item: u16,
    /// Stack size.
    pub stack: u16,
}

impl InventoryItem {
    /// An empty slot.
    pub const EMPTY: Self = Self { item: 0, stack: 0 };

    /// Whether the slot holds nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stack == 0
    }
}

/// Full inventory of one player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventorySync {
    /// Player slot.
    pub slot: u8,
    /// Monotonic sequence number of this inventory state.
    pub sequence: u32,
    /// Selected hotbar slot.
    pub selected: u8,
    /// Slots in order.
    pub items: Vec<InventoryItem>,
}

impl InventorySync {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, InventorySyncError> {
        if frame.id != INVENTORY_SYNC {
            return Err(InventorySyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let slot = reader.u8()?;
        let sequence = reader.u32()?;
        let selected = reader.u8()?;
        let count = usize::from(reader.u8()?);
        if count > MAX_INVENTORY_SLOTS {
            return Err(InventorySyncError::TooManySlots(count));
        }
        if count == 0 || usize::from(selected) >= count {
            return Err(InventorySyncError::InvalidSelection(selected));
        }
        let mut items = Vec::with_capacity(count);
        for index in 0..count {
            let item = InventoryItem {
                item: reader.u16()?,
                stack: reader.u16()?,
            };
            if item.item == 0 && item.stack != 0 {
                return Err(InventorySyncError::InvalidSlot {
                    index,
                    stack: item.stack,
                });
            }
            items.push(item);
        }
        reader.finish()?;
        Ok(Self {
            slot,
            sequence,
            selected,
            items,
        })
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Result<Frame, InventorySyncError> {
        if self.items.len() > MAX_INVENTORY_SLOTS {
            return Err(InventorySyncError::TooManySlots(self.items.len()));
        }
        if self.items.is_empty() || usize::from(self.selected) >= self.items.len() {
            return Err(InventorySyncError::InvalidSelection(self.selected));
        }
        let mut writer = PacketWriter::new();
        writer.u8(self.slot);
        writer.u32(self.sequence);
        writer.u8(self.selected);
        writer.u8(self.items.len() as u8);
        for item in &self.items {
            writer.u16(item.item);
            writer.u16(item.stack);
        }
        Ok(Frame::new(INVENTORY_SYNC, writer.into_inner()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inventory() -> InventorySync {
        InventorySync {
            slot: 2,
            sequence: 9,
            selected: 1,
            items: vec![
                InventoryItem { item: 1, stack: 1 },
                InventoryItem::EMPTY,
                InventoryItem {
                    item: 300,
                    stack: 999,
                },
            ],
        }
    }

    #[test]
    fn inventory_roundtrips() {
        let sync = inventory();
        assert_eq!(
            InventorySync::parse(&sync.to_frame().unwrap()).unwrap(),
            sync
        );
    }

    #[test]
    fn empty_or_misplaced_selection_is_rejected() {
        let mut sync = inventory();
        sync.selected = 3;
        assert!(matches!(
            sync.to_frame(),
            Err(InventorySyncError::InvalidSelection(3))
        ));
        sync.selected = 0;
        sync.items.clear();
        assert!(matches!(
            sync.to_frame(),
            Err(InventorySyncError::InvalidSelection(0))
        ));
    }

    #[test]
    fn a_stack_without_an_item_is_rejected() {
        let mut frame = inventory().to_frame().unwrap();
        // Header: slot(1) + sequence(4) + selected(1) + count(1); slot 1
        // starts after slot 0's four bytes.
        frame.payload[11] = 0;
        frame.payload[12] = 0;
        frame.payload[13] = 4;
        frame.payload[14] = 0;
        assert!(matches!(
            InventorySync::parse(&frame),
            Err(InventorySyncError::InvalidSlot { index: 1, stack: 4 })
        ));
    }

    #[test]
    fn too_many_slots_are_rejected() {
        let sync = InventorySync {
            slot: 0,
            sequence: 0,
            selected: 0,
            items: vec![InventoryItem::EMPTY; MAX_INVENTORY_SLOTS + 1],
        };
        assert!(matches!(
            sync.to_frame(),
            Err(InventorySyncError::TooManySlots(_))
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(INVENTORY_SYNC, vec![0; 2]);
        assert!(InventorySync::parse(&frame).is_err());
    }
}
