//! Fishing synchronization (extension message).
//!
//! A client casts at a world position with a rod and bait; the server owns
//! the bobber and replies with bite, catch and loss events. A reel request
//! pulls a biting fish in.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for fishing synchronization.
pub const FISHING_SYNC: u8 = 237;
/// Kind: cast a bobber (client to server).
pub const FISHING_CAST: u8 = 0;
/// Kind: reel in now (client to server).
pub const FISHING_REEL: u8 = 1;
/// Kind: a fish started biting (server to client).
pub const FISHING_BITE: u8 = 2;
/// Kind: a catch was landed; `item` is the reward (server to client).
pub const FISHING_CAUGHT: u8 = 3;
/// Kind: the bite was missed or the line snapped (server to client).
pub const FISHING_LOST: u8 = 4;

/// Fishing sync failures.
#[derive(Debug, Error)]
pub enum FishingSyncError {
    /// The frame carries another message.
    #[error("expected Fishing Sync ({FISHING_SYNC}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The kind byte is unknown.
    #[error("invalid fishing sync kind {0}")]
    InvalidKind(u8),
    /// A cast without a rod.
    #[error("cast has no rod")]
    NoRod,
    /// Position is not finite.
    #[error("fishing position is not finite")]
    InvalidPosition,
}

/// Fishing message: cast, reel or a bobber event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishingSync {
    /// One of [`FISHING_CAST`], [`FISHING_REEL`], [`FISHING_BITE`],
    /// [`FISHING_CAUGHT`] or [`FISHING_LOST`].
    pub kind: u8,
    /// Rod item on a cast, caught item on a catch.
    pub item: u16,
    /// Bait item on a cast.
    pub bait: u16,
    /// Bobber position X.
    pub x: f32,
    /// Bobber position Y.
    pub y: f32,
}

impl FishingSync {
    /// A cast at `position` with `rod` and `bait`.
    #[must_use]
    pub fn cast(rod: u16, bait: u16, position: (f32, f32)) -> Self {
        Self {
            kind: FISHING_CAST,
            item: rod,
            bait,
            x: position.0,
            y: position.1,
        }
    }

    /// A request to reel in now.
    #[must_use]
    pub fn reel() -> Self {
        Self {
            kind: FISHING_REEL,
            item: 0,
            bait: 0,
            x: 0.0,
            y: 0.0,
        }
    }

    /// An event of `kind` carrying a caught `item`.
    #[must_use]
    pub fn event(kind: u8, item: u16) -> Self {
        Self {
            kind,
            item,
            bait: 0,
            x: 0.0,
            y: 0.0,
        }
    }

    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, FishingSyncError> {
        if frame.id != FISHING_SYNC {
            return Err(FishingSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let kind = reader.u8()?;
        if kind > FISHING_LOST {
            return Err(FishingSyncError::InvalidKind(kind));
        }
        let item = reader.u16()?;
        let bait = reader.u16()?;
        let x = reader.f32()?;
        let y = reader.f32()?;
        if !x.is_finite() || !y.is_finite() {
            return Err(FishingSyncError::InvalidPosition);
        }
        if kind == FISHING_CAST && item == 0 {
            return Err(FishingSyncError::NoRod);
        }
        reader.finish()?;
        Ok(Self {
            kind,
            item,
            bait,
            x,
            y,
        })
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Result<Frame, FishingSyncError> {
        if self.kind > FISHING_LOST {
            return Err(FishingSyncError::InvalidKind(self.kind));
        }
        if !self.x.is_finite() || !self.y.is_finite() {
            return Err(FishingSyncError::InvalidPosition);
        }
        if self.kind == FISHING_CAST && self.item == 0 {
            return Err(FishingSyncError::NoRod);
        }
        let mut writer = PacketWriter::new();
        writer.u8(self.kind);
        writer.u16(self.item);
        writer.u16(self.bait);
        writer.f32(self.x);
        writer.f32(self.y);
        Ok(Frame::new(FISHING_SYNC, writer.into_inner()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cast_roundtrips() {
        let sync = FishingSync::cast(130, 131, (120.5, 240.0));
        assert_eq!(FishingSync::parse(&sync.to_frame().unwrap()).unwrap(), sync);
    }

    #[test]
    fn reel_and_events_roundtrip() {
        for sync in [
            FishingSync::reel(),
            FishingSync::event(FISHING_BITE, 0),
            FishingSync::event(FISHING_CAUGHT, 132),
            FishingSync::event(FISHING_LOST, 0),
        ] {
            assert_eq!(FishingSync::parse(&sync.to_frame().unwrap()).unwrap(), sync);
        }
    }

    #[test]
    fn a_cast_needs_a_rod() {
        let sync = FishingSync::cast(0, 131, (0.0, 0.0));
        assert!(matches!(
            sync.to_frame(),
            Err(FishingSyncError::NoRod)
        ));
    }

    #[test]
    fn unknown_kinds_and_positions_are_rejected() {
        let mut sync = FishingSync::reel();
        sync.kind = 9;
        assert!(matches!(
            sync.to_frame(),
            Err(FishingSyncError::InvalidKind(9))
        ));
        let sync = FishingSync::cast(130, 0, (f32::NAN, 0.0));
        assert!(matches!(
            sync.to_frame(),
            Err(FishingSyncError::InvalidPosition)
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(FISHING_SYNC, vec![0; 4]);
        assert!(FishingSync::parse(&frame).is_err());
    }
}
