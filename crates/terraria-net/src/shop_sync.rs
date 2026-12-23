//! Town shop synchronization (extension message).
//!
//! A client opens a shop by sending the NPC's network id; the server answers
//! with the rows it offers. A buy request names one row.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for shop synchronization.
pub const SHOP_SYNC: u8 = 255;
/// Kind: ask the server for a shop (client to server).
pub const SHOP_OPEN: u8 = 0;
/// Kind: rows a shop offers (server to client).
pub const SHOP_CONTENTS: u8 = 1;
/// Kind: buy one row (client to server).
pub const SHOP_BUY: u8 = 2;
/// Kind: the shop was closed.
pub const SHOP_CLOSE: u8 = 3;
/// Upper bound on rows in one message.
pub const MAX_SHOP_ROWS: usize = 64;

/// Shop sync failures.
#[derive(Debug, Error)]
pub enum ShopSyncError {
    /// The frame carries another message.
    #[error("expected Shop Sync ({SHOP_SYNC}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The kind byte is unknown.
    #[error("invalid shop sync kind {0}")]
    InvalidKind(u8),
    /// More rows than [`MAX_SHOP_ROWS`].
    #[error("{0} shop rows exceed the limit")]
    TooManyRows(usize),
    /// A row has a price without an item.
    #[error("shop row {index} has price {price} but no item")]
    InvalidRow {
        /// Row index.
        index: usize,
        /// Offending price.
        price: u32,
    },
}

/// One shop row on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopRow {
    /// Item sold.
    pub item: u16,
    /// Price in copper.
    pub price: u32,
}

/// Shop message: open/close/buy or the rows of a shop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopSync {
    /// Network id of the shop NPC.
    pub npc_id: i16,
    /// One of [`SHOP_OPEN`], [`SHOP_CONTENTS`], [`SHOP_BUY`], [`SHOP_CLOSE`].
    pub kind: u8,
    /// Row index for [`SHOP_BUY`].
    pub row: u16,
    /// Rows for [`SHOP_CONTENTS`].
    pub rows: Vec<ShopRow>,
}

impl ShopSync {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, ShopSyncError> {
        if frame.id != SHOP_SYNC {
            return Err(ShopSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let npc_id = reader.i16()?;
        let kind = reader.u8()?;
        if kind > SHOP_CLOSE {
            return Err(ShopSyncError::InvalidKind(kind));
        }
        let row = reader.u16()?;
        let count = usize::from(reader.u8()?);
        if count > MAX_SHOP_ROWS {
            return Err(ShopSyncError::TooManyRows(count));
        }
        let mut rows = Vec::with_capacity(count);
        for index in 0..count {
            let entry = ShopRow {
                item: reader.u16()?,
                price: reader.u32()?,
            };
            if entry.item == 0 && entry.price != 0 {
                return Err(ShopSyncError::InvalidRow {
                    index,
                    price: entry.price,
                });
            }
            rows.push(entry);
        }
        reader.finish()?;
        Ok(Self {
            npc_id,
            kind,
            row,
            rows,
        })
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Result<Frame, ShopSyncError> {
        if self.kind > SHOP_CLOSE {
            return Err(ShopSyncError::InvalidKind(self.kind));
        }
        if self.rows.len() > MAX_SHOP_ROWS {
            return Err(ShopSyncError::TooManyRows(self.rows.len()));
        }
        let mut writer = PacketWriter::new();
        writer.i16(self.npc_id);
        writer.u8(self.kind);
        writer.u16(self.row);
        writer.u8(self.rows.len() as u8);
        for entry in &self.rows {
            writer.u16(entry.item);
            writer.u32(entry.price);
        }
        Ok(Frame::new(SHOP_SYNC, writer.into_inner()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contents() -> ShopSync {
        ShopSync {
            npc_id: 7,
            kind: SHOP_CONTENTS,
            row: 0,
            rows: vec![
                ShopRow {
                    item: 123,
                    price: 20_000,
                },
                ShopRow {
                    item: 127,
                    price: 700_000,
                },
            ],
        }
    }

    #[test]
    fn contents_roundtrip() {
        let sync = contents();
        assert_eq!(ShopSync::parse(&sync.to_frame().unwrap()).unwrap(), sync);
    }

    #[test]
    fn open_and_close_roundtrip() {
        for kind in [SHOP_OPEN, SHOP_CLOSE] {
            let sync = ShopSync {
                npc_id: 3,
                kind,
                row: 0,
                rows: Vec::new(),
            };
            assert_eq!(ShopSync::parse(&sync.to_frame().unwrap()).unwrap(), sync);
        }
    }

    #[test]
    fn buy_names_its_row() {
        let sync = ShopSync {
            npc_id: 9,
            kind: SHOP_BUY,
            row: 4,
            rows: Vec::new(),
        };
        assert_eq!(ShopSync::parse(&sync.to_frame().unwrap()).unwrap(), sync);
    }

    #[test]
    fn unknown_kinds_are_rejected() {
        let mut sync = contents();
        sync.kind = 9;
        assert!(matches!(
            sync.to_frame(),
            Err(ShopSyncError::InvalidKind(9))
        ));
    }

    #[test]
    fn too_many_rows_are_rejected() {
        let sync = ShopSync {
            npc_id: 1,
            kind: SHOP_CONTENTS,
            row: 0,
            rows: vec![
                ShopRow {
                    item: 1,
                    price: 1,
                };
                MAX_SHOP_ROWS + 1
            ],
        };
        assert!(matches!(
            sync.to_frame(),
            Err(ShopSyncError::TooManyRows(_))
        ));
    }

    #[test]
    fn a_price_without_an_item_is_rejected() {
        let mut frame = contents().to_frame().unwrap();
        // Rows start after npc_id(2) + kind(1) + row(2) + count(1).
        frame.payload[6] = 0;
        frame.payload[7] = 0;
        assert!(matches!(
            ShopSync::parse(&frame),
            Err(ShopSyncError::InvalidRow { index: 0, price: 20_000 })
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(SHOP_SYNC, vec![0; 4]);
        assert!(ShopSync::parse(&frame).is_err());
    }
}
