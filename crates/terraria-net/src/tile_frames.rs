//! Tile frame-important bitset transfer (extension message).
//!
//! Tile Section parsing needs to know which block types carry frame
//! coordinates. This message sends that bitset ahead of the world sections so
//! frames survive the transfer.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for the frame-important bitset.
pub const TILE_FRAMES: u8 = 247;
/// Upper bound on bitset bytes.
pub const MAX_FRAME_BITSET: usize = 8192;

/// Frame bitset failures.
#[derive(Debug, Error)]
pub enum TileFramesError {
    /// The frame carries another message.
    #[error("expected Tile Frames ({TILE_FRAMES}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The bitset exceeds [`MAX_FRAME_BITSET`].
    #[error("{0} frame bitset bytes exceed the limit")]
    TooLarge(usize),
}

/// Block bitset (LSB first) marking frame-important tile types.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TileFrames {
    /// One bit per block type.
    pub tiles: Vec<u8>,
}

impl TileFrames {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, TileFramesError> {
        if frame.id != TILE_FRAMES {
            return Err(TileFramesError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let count = usize::from(reader.u16()?);
        if count > MAX_FRAME_BITSET {
            return Err(TileFramesError::TooLarge(count));
        }
        let tiles = reader.take(count)?.to_vec();
        reader.finish()?;
        Ok(Self { tiles })
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Result<Frame, TileFramesError> {
        if self.tiles.len() > MAX_FRAME_BITSET {
            return Err(TileFramesError::TooLarge(self.tiles.len()));
        }
        let mut writer = PacketWriter::new();
        writer.u16(self.tiles.len() as u16);
        writer.bytes(&self.tiles);
        Ok(Frame::new(TILE_FRAMES, writer.into_inner()))
    }

    /// Whether `block` carries frame coordinates.
    #[must_use]
    pub fn is_frame_important(&self, block: u16) -> bool {
        self.tiles
            .get(usize::from(block) / 8)
            .is_some_and(|byte| byte & (1 << (block % 8)) != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_roundtrip() {
        let frames = TileFrames {
            tiles: vec![0b0000_0100, 0],
        };
        let parsed = TileFrames::parse(&frames.to_frame().unwrap()).unwrap();
        assert_eq!(parsed, frames);
        assert!(parsed.is_frame_important(2));
        assert!(!parsed.is_frame_important(1));
        assert!(!parsed.is_frame_important(300));
    }

    #[test]
    fn oversized_bitsets_are_rejected() {
        let frames = TileFrames {
            tiles: vec![0; MAX_FRAME_BITSET + 1],
        };
        assert!(matches!(
            frames.to_frame(),
            Err(TileFramesError::TooLarge(_))
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(TILE_FRAMES, vec![5, 0, 1]);
        assert!(TileFrames::parse(&frame).is_err());
    }
}
