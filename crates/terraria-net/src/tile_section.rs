//! Tile section message (id 10).
//!
//! This slice parses the section header, validates dimensions, decompresses
//! the tile payload when requested and preserves the original stored bytes for
//! lossless writing. Interpreting the tiles (and the chest/sign/entity lists
//! that follow them) is the next layer.

use std::io::Read;

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id.
pub const TILE_SECTION: u8 = 10;
/// Upper bound on tiles in one section.
const MAX_TILES: usize = 32_000_000;
/// Upper bound on the decompressed tile payload.
const MAX_DECOMPRESSED: usize = 64 << 20;

/// Tile section parsing failures.
#[derive(Debug, Error)]
pub enum TileSectionError {
    /// The frame carries another message.
    #[error("expected Tile Section (10), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// zlib decoding failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Width or height is not positive.
    #[error("invalid tile section dimensions {width}x{height}")]
    InvalidDimensions {
        /// Width in tiles.
        width: i16,
        /// Height in tiles.
        height: i16,
    },
    /// The section exceeds a safety limit.
    #[error("tile section of {0} exceeds the safety limit")]
    TooLarge(usize),
}

/// A tile section with its header and decompressed tile bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSection {
    /// Whether the stored payload was zlib-compressed.
    pub compressed: bool,
    /// First tile column.
    pub start_x: i32,
    /// First tile row.
    pub start_y: i32,
    /// Section width in tiles.
    pub width: i16,
    /// Section height in tiles.
    pub height: i16,
    tile_data: Vec<u8>,
    stored_payload: Vec<u8>,
}

impl TileSection {
    /// Decompressed tile bytes (or the raw bytes when not compressed).
    #[must_use]
    pub fn tile_data(&self) -> &[u8] {
        &self.tile_data
    }

    /// Parses message 10.
    pub fn parse(frame: &Frame) -> Result<Self, TileSectionError> {
        if frame.id != TILE_SECTION {
            return Err(TileSectionError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let compressed = reader.u8()? != 0;
        let start_x = reader.i32()?;
        let start_y = reader.i32()?;
        let width = reader.i16()?;
        let height = reader.i16()?;
        if width <= 0 || height <= 0 {
            return Err(TileSectionError::InvalidDimensions { width, height });
        }
        let tiles = (width as usize)
            .checked_mul(height as usize)
            .ok_or(TileSectionError::TooLarge(usize::MAX))?;
        if tiles > MAX_TILES {
            return Err(TileSectionError::TooLarge(tiles));
        }
        let stored_payload = reader.take(reader.remaining())?.to_vec();
        let tile_data = if compressed {
            decompress(&stored_payload)?
        } else {
            stored_payload.clone()
        };
        Ok(Self {
            compressed,
            start_x,
            start_y,
            width,
            height,
            tile_data,
            stored_payload,
        })
    }

    /// Serializes the section, writing the original stored payload unchanged.
    pub fn to_frame(&self) -> Result<Frame, TileSectionError> {
        let mut writer = PacketWriter::new();
        writer.u8(u8::from(self.compressed));
        writer.i32(self.start_x);
        writer.i32(self.start_y);
        writer.i16(self.width);
        writer.i16(self.height);
        writer.bytes(&self.stored_payload);
        Ok(Frame::new(TILE_SECTION, writer.into_inner()))
    }
}

fn decompress(stored: &[u8]) -> Result<Vec<u8>, TileSectionError> {
    let decoder = flate2::read::ZlibDecoder::new(stored);
    let mut out = Vec::new();
    decoder
        .take((MAX_DECOMPRESSED + 1) as u64)
        .read_to_end(&mut out)?;
    if out.len() > MAX_DECOMPRESSED {
        return Err(TileSectionError::TooLarge(out.len()));
    }
    Ok(out)
}
