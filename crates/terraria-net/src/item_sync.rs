//! Item drop message (id 21) and pickup request.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id.
pub const ITEM_DROP: u8 = 21;
/// Extension message id for a pickup request.
pub const ITEM_PICKUP: u8 = 253;

/// Item sync parsing failures.
#[derive(Debug, Error)]
pub enum ItemSyncError {
    /// The frame carries another message.
    #[error("expected Item Drop (21), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
}

/// Synchronized item drop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemSync {
    /// Item slot id.
    pub item_id: i16,
    /// Position X.
    pub x: f32,
    /// Position Y.
    pub y: f32,
    /// Velocity X.
    pub vx: f32,
    /// Velocity Y.
    pub vy: f32,
    /// Stack size.
    pub stack: i16,
    /// Prefix/modifier.
    pub prefix: u8,
    /// No-delay flag.
    pub no_delay: u8,
    /// Item type id.
    pub net_id: i16,
}

impl ItemSync {
    /// Parses message 21.
    pub fn parse(frame: &Frame) -> Result<Self, ItemSyncError> {
        if frame.id != ITEM_DROP {
            return Err(ItemSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let sync = Self {
            item_id: reader.i16()?,
            x: reader.f32()?,
            y: reader.f32()?,
            vx: reader.f32()?,
            vy: reader.f32()?,
            stack: reader.i16()?,
            prefix: reader.u8()?,
            no_delay: reader.u8()?,
            net_id: reader.i16()?,
        };
        reader.finish()?;
        Ok(sync)
    }

    /// Serializes message 21.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.i16(self.item_id);
        writer.f32(self.x);
        writer.f32(self.y);
        writer.f32(self.vx);
        writer.f32(self.vy);
        writer.i16(self.stack);
        writer.u8(self.prefix);
        writer.u8(self.no_delay);
        writer.i16(self.net_id);
        Frame::new(ITEM_DROP, writer.into_inner())
    }
}

/// A client's request to remove a picked-up item drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemPickup {
    /// Stable server item id.
    pub item_id: i16,
}

impl ItemPickup {
    /// Parses the pickup request.
    pub fn parse(frame: &Frame) -> Result<Self, ItemSyncError> {
        if frame.id != ITEM_PICKUP {
            return Err(ItemSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let pickup = Self {
            item_id: reader.i16()?,
        };
        reader.finish()?;
        Ok(pickup)
    }

    /// Serializes the pickup request.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.i16(self.item_id);
        Frame::new(ITEM_PICKUP, writer.into_inner())
    }
}
