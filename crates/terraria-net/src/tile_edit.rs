//! Tile edit synchronization (extension message).
//!
//! Carries the final state of one edited tile (mining or placing) so every
//! client can apply the same result.

use thiserror::Error;

use terraria_core::LiquidKind;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for a tile edit.
pub const TILE_EDIT: u8 = 249;

/// Tile edit failures.
#[derive(Debug, Error)]
pub enum TileEditError {
    /// The frame carries another message.
    #[error("expected Tile Edit ({TILE_EDIT}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// Coordinates are negative.
    #[error("invalid tile position ({0}, {1})")]
    InvalidPosition(i16, i16),
    /// The liquid kind byte is unknown.
    #[error("invalid liquid kind {0}")]
    InvalidLiquidKind(u8),
    /// A block is present without the active flag.
    #[error("block {0} is set but the tile is not active")]
    InactiveBlock(u16),
    /// Unknown wire bits.
    #[error("invalid wire bits {0}")]
    InvalidWire(u8),
}

/// Final state of one edited tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileEdit {
    /// Tile X.
    pub x: i16,
    /// Tile Y.
    pub y: i16,
    /// Whether a block occupies the tile.
    pub active: bool,
    /// Block id.
    pub block: u16,
    /// Wall id.
    pub wall: u16,
    /// Liquid amount.
    pub liquid: u8,
    /// Liquid type.
    pub liquid_kind: LiquidKind,
    /// Wire bits: `1` red, `2` blue, `4` green, `8` yellow.
    pub wire: u8,
    /// Horizontal texture frame (doors, furniture, platforms).
    pub frame_x: i16,
    /// Vertical texture frame.
    pub frame_y: i16,
}

fn liquid_byte(kind: LiquidKind) -> u8 {
    match kind {
        LiquidKind::None => 0,
        LiquidKind::Water => 1,
        LiquidKind::Lava => 2,
        LiquidKind::Honey => 3,
        LiquidKind::Shimmer => 4,
    }
}

fn liquid_from(byte: u8) -> Result<LiquidKind, TileEditError> {
    Ok(match byte {
        0 => LiquidKind::None,
        1 => LiquidKind::Water,
        2 => LiquidKind::Lava,
        3 => LiquidKind::Honey,
        4 => LiquidKind::Shimmer,
        other => return Err(TileEditError::InvalidLiquidKind(other)),
    })
}

impl TileEdit {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, TileEditError> {
        if frame.id != TILE_EDIT {
            return Err(TileEditError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let x = reader.i16()?;
        let y = reader.i16()?;
        let flags = reader.u8()?;
        let block = reader.u16()?;
        let wall = reader.u16()?;
        let liquid = reader.u8()?;
        let liquid_kind = liquid_from(reader.u8()?)?;
        let wire = reader.u8()?;
        let frame_x = reader.i16()?;
        let frame_y = reader.i16()?;
        reader.finish()?;
        if x < 0 || y < 0 {
            return Err(TileEditError::InvalidPosition(x, y));
        }
        if wire & !0b1111 != 0 {
            return Err(TileEditError::InvalidWire(wire));
        }
        let active = flags & 1 != 0;
        if !active && block != 0 {
            return Err(TileEditError::InactiveBlock(block));
        }
        Ok(Self {
            x,
            y,
            active,
            block,
            wall,
            liquid,
            liquid_kind,
            wire,
            frame_x,
            frame_y,
        })
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.i16(self.x);
        writer.i16(self.y);
        writer.u8(u8::from(self.active));
        writer.u16(self.block);
        writer.u16(self.wall);
        writer.u8(self.liquid);
        writer.u8(liquid_byte(self.liquid_kind));
        writer.u8(self.wire);
        writer.i16(self.frame_x);
        writer.i16(self.frame_y);
        Frame::new(TILE_EDIT, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit() -> TileEdit {
        TileEdit {
            x: 12,
            y: 34,
            active: true,
            block: 300,
            wall: 7,
            liquid: 120,
            liquid_kind: LiquidKind::Water,
            wire: 0b0101,
            frame_x: 18,
            frame_y: 36,
        }
    }

    #[test]
    fn edit_roundtrips() {
        let edit = edit();
        assert_eq!(TileEdit::parse(&edit.to_frame()).unwrap(), edit);
    }

    #[test]
    fn all_liquid_kinds_roundtrip() {
        for kind in [
            LiquidKind::None,
            LiquidKind::Water,
            LiquidKind::Lava,
            LiquidKind::Honey,
            LiquidKind::Shimmer,
        ] {
            let edit = TileEdit {
                liquid_kind: kind,
                ..edit()
            };
            assert_eq!(TileEdit::parse(&edit.to_frame()).unwrap(), edit);
        }
    }

    #[test]
    fn negative_positions_are_rejected() {
        let frame = TileEdit { x: -1, ..edit() }.to_frame();
        assert!(matches!(
            TileEdit::parse(&frame),
            Err(TileEditError::InvalidPosition(-1, 34))
        ));
    }

    #[test]
    fn inactive_blocks_are_rejected() {
        let frame = TileEdit {
            active: false,
            ..edit()
        }
        .to_frame();
        assert!(matches!(
            TileEdit::parse(&frame),
            Err(TileEditError::InactiveBlock(300))
        ));
    }

    #[test]
    fn unknown_liquid_kinds_are_rejected() {
        let mut frame = edit().to_frame();
        // The liquid kind byte sits before wire, frame_x and frame_y.
        let index = frame.payload.len() - 6;
        frame.payload[index] = 9;
        assert!(matches!(
            TileEdit::parse(&frame),
            Err(TileEditError::InvalidLiquidKind(9))
        ));
    }

    #[test]
    fn unknown_wire_bits_are_rejected() {
        let mut frame = edit().to_frame();
        // The wire byte sits before frame_x and frame_y.
        let index = frame.payload.len() - 5;
        frame.payload[index] = 0b1_0000;
        assert!(matches!(
            TileEdit::parse(&frame),
            Err(TileEditError::InvalidWire(0b1_0000))
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(TILE_EDIT, vec![0; 3]);
        assert!(TileEdit::parse(&frame).is_err());
    }
}
