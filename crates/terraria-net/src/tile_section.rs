//! Tile section message (id 10).
//!
//! Layout: `bool compressed`, `i32 startX`, `i32 startY`, `i16 width`,
//! `i16 height`, then a tile stream (deflate-compressed when requested),
//! chests, signs and tile entities. The tile stream uses run-length encoding
//! over rows; each run carries two to four flag bytes, block/frame/wall/
//! liquid data and a repeat count.
//!
//! Tile entities are kept as raw bytes for now; their count is parsed.
//! The original stored payload is retained so writing is byte-exact.

use std::io::{Read, Write};

use terraria_core::{LiquidKind, Tile};
use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};
use crate::tile_entity::{TileEntity, TileEntityError};

/// Message id.
pub const TILE_SECTION: u8 = 10;
/// Upper bound on tiles in one section.
const MAX_TILES: usize = 32_000_000;
/// Upper bound on the decompressed tile payload.
const MAX_DECOMPRESSED: usize = 64 << 20;
/// Upper bound on chests or signs in one section.
const MAX_RECORDS: i16 = 10_000;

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
    /// The tile list does not match width × height.
    #[error("tile section has {found} tiles, expected {expected}")]
    TileCount {
        /// Expected total.
        expected: usize,
        /// Provided count.
        found: usize,
    },
    /// A run repeats past the end of the section.
    #[error("tile run at {decoded} of {total} repeats {run} times")]
    RunOverflow {
        /// Tiles already decoded.
        decoded: usize,
        /// Run length.
        run: usize,
        /// Expected total.
        total: usize,
    },
    /// A negative RLE count.
    #[error("negative tile run {0}")]
    NegativeRun(i16),
    /// A chest/sign count is negative or implausible.
    #[error("invalid record count {0}")]
    InvalidRecordCount(i16),
    /// More chests or signs than the `i16` count field can express.
    #[error("{0} records do not fit the i16 count field")]
    TooManyRecords(usize),
}

/// One decoded network tile.
// Independent tile flags, not states of one machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SectionTile {
    /// Whether a block occupies the tile. Tile type 0 (Dirt) is active.
    pub active: bool,
    /// Block id.
    pub block: u16,
    /// Wall id, zero when absent.
    pub wall: u16,
    /// Frame X for frame-important blocks.
    pub frame_x: i16,
    /// Frame Y for frame-important blocks.
    pub frame_y: i16,
    /// Liquid amount.
    pub liquid: u8,
    /// Liquid type.
    pub liquid_kind: LiquidKind,
    /// Block paint.
    pub block_color: u8,
    /// Wall paint.
    pub wall_color: u8,
    /// Block coating bits: [`COATING_ECHO`], [`COATING_ILLUMINANT`].
    pub block_coating: u8,
    /// Wall coating bits: [`COATING_ECHO`], [`COATING_ILLUMINANT`].
    pub wall_coating: u8,
    /// Wire bits: 1 red, 2 blue, 4 green, 8 yellow.
    pub wires: u8,
    /// Slope type 1–4; zero for solid.
    pub slope: u8,
    /// Half block.
    pub half_block: bool,
    /// Actuator present.
    pub actuator: bool,
    /// Actuated (inactive) block.
    pub inactive: bool,
}

impl SectionTile {
    /// Whether a block is present.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active || self.block != 0
    }

    /// Builds a network tile from a world tile, preserving paint, coating,
    /// wires, block shape, actuator and actuated state.
    #[must_use]
    pub fn from_tile(tile: &Tile) -> Self {
        let shape = ((tile.flags >> BLOCK_SHAPE_SHIFT) & 0x7) as u8;
        let (half_block, slope) = match shape {
            0 => (false, 0),
            1 => (true, 0),
            other => (false, other - 1),
        };
        Self {
            active: tile.is_active(),
            block: tile.block,
            wall: full_wall(tile.wall, tile.wall_extra),
            frame_x: tile.frame_x,
            frame_y: tile.frame_y,
            liquid: tile.liquid,
            liquid_kind: tile.liquid_kind,
            block_color: tile.block_paint,
            wall_color: tile.wall_paint,
            block_coating: coating_bits(tile.flags, BLOCK_ECHO_BIT, BLOCK_ILLUMINANT_BIT),
            wall_coating: coating_bits(tile.flags, WALL_ECHO_BIT, WALL_ILLUMINANT_BIT),
            wires: wire_bits(tile.flags),
            slope,
            half_block,
            actuator: tile.flags & ACTUATOR_BIT != 0,
            inactive: tile.flags & ACTUATED_BIT != 0,
        }
    }

    /// Core tile view with the fields shared by the world model.
    ///
    /// Paint, coating, wires, block shape, actuator and actuated state are
    /// packed back into the save flag word.
    #[must_use]
    pub fn as_tile(&self) -> Tile {
        let shape = if self.half_block {
            1
        } else if self.slope > 0 {
            self.slope.min(4) + 1
        } else {
            0
        };
        let mut flags = u32::from(shape) << BLOCK_SHAPE_SHIFT;
        if self.wires & 1 != 0 {
            flags |= RED_WIRE_BIT;
        }
        if self.wires & 2 != 0 {
            flags |= BLUE_WIRE_BIT;
        }
        if self.wires & 4 != 0 {
            flags |= GREEN_WIRE_BIT;
        }
        if self.wires & 8 != 0 {
            flags |= YELLOW_WIRE_BIT;
        }
        if self.actuator {
            flags |= ACTUATOR_BIT;
        }
        if self.inactive {
            flags |= ACTUATED_BIT;
        }
        let (wall, wall_extra) = wall_fields(self.wall);
        if wall > 255 {
            flags |= WALL_HIGH_BIT;
        }
        if self.block_coating & COATING_ECHO != 0 {
            flags |= BLOCK_ECHO_BIT;
        }
        if self.wall_coating & COATING_ECHO != 0 {
            flags |= WALL_ECHO_BIT;
        }
        if self.block_coating & COATING_ILLUMINANT != 0 {
            flags |= BLOCK_ILLUMINANT_BIT;
        }
        if self.wall_coating & COATING_ILLUMINANT != 0 {
            flags |= WALL_ILLUMINANT_BIT;
        }
        Tile {
            active: self.is_active(),
            block: self.block,
            wall,
            frame_x: self.frame_x,
            frame_y: self.frame_y,
            liquid: self.liquid,
            liquid_kind: self.liquid_kind,
            block_paint: self.block_color,
            wall_paint: self.wall_color,
            wall_extra,
            flags,
        }
    }
}

// Flag-word bits documented in the public Terraria world file format. The
// stored word is `flag2 << 16 | flag3 << 8 | flag4`, so a bit of the second
// flag byte n sits at 16 + n.
/// Red wire (documented bit 9).
const RED_WIRE_BIT: u32 = 1 << 17;
/// Blue wire (documented bit 10).
const BLUE_WIRE_BIT: u32 = 1 << 18;
/// Green wire (documented bit 11).
const GREEN_WIRE_BIT: u32 = 1 << 19;
/// Yellow wire (documented bit 21).
const YELLOW_WIRE_BIT: u32 = 1 << 13;
/// Actuator present (documented bit 17).
const ACTUATOR_BIT: u32 = 1 << 9;
/// Block is actuated (documented bit 18).
const ACTUATED_BIT: u32 = 1 << 10;
/// First of the three block-shape bits (documented bits 12-14).
const BLOCK_SHAPE_SHIFT: u32 = 20;
/// Wall id field is an `int16` (documented bit 22).
const WALL_HIGH_BIT: u32 = 1 << 14;
// Coating lives in the fourth flag byte (documented bits 25-28), which is the
// low byte of the stored word.
/// Block has echo coating (documented bit 25).
const BLOCK_ECHO_BIT: u32 = 1 << 1;
/// Wall has echo coating (documented bit 26).
const WALL_ECHO_BIT: u32 = 1 << 2;
/// Block has illuminant coating (documented bit 27).
const BLOCK_ILLUMINANT_BIT: u32 = 1 << 3;
/// Wall has illuminant coating (documented bit 28).
const WALL_ILLUMINANT_BIT: u32 = 1 << 4;

/// Coating bit: echo (invisible) coating.
pub const COATING_ECHO: u8 = 1;
/// Coating bit: illuminant (fullbright) coating.
pub const COATING_ILLUMINANT: u8 = 2;

/// Full wall id from the save model's fields.
///
/// The world save stores the low byte in `wall` and, when the id exceeds
/// 255, the high byte in `wall_extra`; `wall` then also carries a 256
/// marker. Both fields are needed to rebuild the id.
fn full_wall(wall: u16, wall_extra: u8) -> u16 {
    if wall_extra != 0 {
        (u16::from(wall_extra) << 8) | u16::from(wall as u8)
    } else {
        wall
    }
}

/// Save-model `(wall, wall_extra)` for a full wall id.
fn wall_fields(wall: u16) -> (u16, u8) {
    if wall > 255 {
        (u16::from(wall as u8) + 256, (wall >> 8) as u8)
    } else {
        (wall, 0)
    }
}

fn coating_bits(flags: u32, echo: u32, illuminant: u32) -> u8 {
    let mut bits = 0;
    if flags & echo != 0 {
        bits |= COATING_ECHO;
    }
    if flags & illuminant != 0 {
        bits |= COATING_ILLUMINANT;
    }
    bits
}

fn wire_bits(flags: u32) -> u8 {
    let mut wires = 0;
    if flags & RED_WIRE_BIT != 0 {
        wires |= 1;
    }
    if flags & BLUE_WIRE_BIT != 0 {
        wires |= 2;
    }
    if flags & GREEN_WIRE_BIT != 0 {
        wires |= 4;
    }
    if flags & YELLOW_WIRE_BIT != 0 {
        wires |= 8;
    }
    wires
}

/// Chest reference carried by a tile section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionChest {
    /// Chest id.
    pub id: i16,
    /// Tile X.
    pub x: i16,
    /// Tile Y.
    pub y: i16,
    /// Chest name.
    pub name: String,
}

/// Sign reference carried by a tile section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionSign {
    /// Sign id.
    pub id: i16,
    /// Tile X.
    pub x: i16,
    /// Tile Y.
    pub y: i16,
    /// Sign text.
    pub text: String,
}

/// A parsed tile section.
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
    /// Decoded tiles in row-major order.
    pub tiles: Vec<SectionTile>,
    /// Chests referenced by the section.
    pub chests: Vec<SectionChest>,
    /// Signs referenced by the section.
    pub signs: Vec<SectionSign>,
    /// Number of tile entities that follow.
    pub tile_entity_count: i16,
    tile_entity_data: Vec<u8>,
    frame_important: Vec<u8>,
    stored_payload: Vec<u8>,
}

impl TileSection {
    /// Raw tile-entity bytes after the count.
    #[must_use]
    pub fn tile_entity_data(&self) -> &[u8] {
        &self.tile_entity_data
    }

    /// Original stored payload (compressed or not).
    #[must_use]
    pub fn stored_payload(&self) -> &[u8] {
        &self.stored_payload
    }

    /// Parses the tile-entity tail with the world format version.
    pub fn tile_entities(&self, version: i32) -> Result<Vec<TileEntity>, TileEntityError> {
        TileEntity::parse_all(&self.tile_entity_data, self.tile_entity_count, version)
    }

    /// Builds a section from tiles, ready to serialize with
    /// [`TileSection::to_frame`].
    ///
    /// `frame_important` is the block bitset (LSB first) that decides which
    /// blocks carry frame coordinates; it must match the parser's bitset.
    pub fn new(
        start_x: i32,
        start_y: i32,
        width: i16,
        height: i16,
        tiles: Vec<SectionTile>,
        frame_important: &[u8],
    ) -> Result<Self, TileSectionError> {
        if width <= 0 || height <= 0 {
            return Err(TileSectionError::InvalidDimensions { width, height });
        }
        let total = (width as usize)
            .checked_mul(height as usize)
            .ok_or(TileSectionError::TooLarge(usize::MAX))?;
        if total > MAX_TILES {
            return Err(TileSectionError::TooLarge(total));
        }
        if tiles.len() != total {
            return Err(TileSectionError::TileCount {
                expected: total,
                found: tiles.len(),
            });
        }
        let mut section = Self {
            compressed: false,
            start_x,
            start_y,
            width,
            height,
            tiles,
            chests: Vec::new(),
            signs: Vec::new(),
            tile_entity_count: 0,
            tile_entity_data: Vec::new(),
            frame_important: frame_important.to_vec(),
            stored_payload: Vec::new(),
        };
        section.rebuild()?;
        Ok(section)
    }

    /// Parses message 10.
    ///
    /// `frame_important` is the block bitset (LSB first) used to know which
    /// block types carry frame coordinates.
    pub fn parse(frame: &Frame, frame_important: &[u8]) -> Result<Self, TileSectionError> {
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
        let total = (width as usize)
            .checked_mul(height as usize)
            .ok_or(TileSectionError::TooLarge(usize::MAX))?;
        if total > MAX_TILES {
            return Err(TileSectionError::TooLarge(total));
        }
        let stored_payload = reader.take(reader.remaining())?.to_vec();
        let data = if compressed {
            decompress(&stored_payload)?
        } else {
            stored_payload.clone()
        };
        let frame_important = frame_important.to_vec();
        let mut tiles_reader = PacketReader::new(&data);
        let mut tiles = Vec::with_capacity(total);
        while tiles.len() < total {
            let tile = read_tile(&mut tiles_reader, &frame_important)?;
            let repeats = match tile.flags_rle {
                0x40 => usize::from(tiles_reader.u8()?),
                0x80 => {
                    let count = tiles_reader.i16()?;
                    if count < 0 {
                        return Err(TileSectionError::NegativeRun(count));
                    }
                    count as usize
                }
                _ => 0,
            };
            let run = repeats + 1;
            if tiles.len().saturating_add(run) > total {
                return Err(TileSectionError::RunOverflow {
                    decoded: tiles.len(),
                    run,
                    total,
                });
            }
            tiles.extend(std::iter::repeat_n(tile.tile, run));
        }

        let chest_count = read_record_count(&mut tiles_reader)?;
        let mut chests = Vec::with_capacity(chest_count);
        for _ in 0..chest_count {
            chests.push(SectionChest {
                id: tiles_reader.i16()?,
                x: tiles_reader.i16()?,
                y: tiles_reader.i16()?,
                name: tiles_reader.string()?,
            });
        }
        let sign_count = read_record_count(&mut tiles_reader)?;
        let mut signs = Vec::with_capacity(sign_count);
        for _ in 0..sign_count {
            signs.push(SectionSign {
                id: tiles_reader.i16()?,
                x: tiles_reader.i16()?,
                y: tiles_reader.i16()?,
                text: tiles_reader.string()?,
            });
        }
        let tile_entity_count = tiles_reader.i16()?;
        if tile_entity_count < 0 {
            return Err(TileSectionError::InvalidRecordCount(tile_entity_count));
        }
        let tile_entity_data = tiles_reader.take(tiles_reader.remaining())?.to_vec();
        Ok(Self {
            compressed,
            start_x,
            start_y,
            width,
            height,
            tiles,
            chests,
            signs,
            tile_entity_count,
            tile_entity_data,
            frame_important,
            stored_payload,
        })
    }

    /// Encodes the section from the parsed model into the uncompressed payload.
    pub fn encode(&self) -> Result<Vec<u8>, TileSectionError> {
        let mut writer = PacketWriter::new();
        let mut index = 0;
        while index < self.tiles.len() {
            let tile = self.tiles[index];
            let mut run = 1;
            while index + run < self.tiles.len() && self.tiles[index + run] == tile && run < 32_768
            {
                run += 1;
            }
            write_tile_run(&mut writer, &tile, run, &self.frame_important);
            index += run;
        }
        let chest_count = i16::try_from(self.chests.len())
            .map_err(|_| TileSectionError::TooManyRecords(self.chests.len()))?;
        writer.i16(chest_count);
        for chest in &self.chests {
            writer.i16(chest.id);
            writer.i16(chest.x);
            writer.i16(chest.y);
            writer.string(&chest.name);
        }
        let sign_count = i16::try_from(self.signs.len())
            .map_err(|_| TileSectionError::TooManyRecords(self.signs.len()))?;
        writer.i16(sign_count);
        for sign in &self.signs {
            writer.i16(sign.id);
            writer.i16(sign.x);
            writer.i16(sign.y);
            writer.string(&sign.text);
        }
        writer.i16(self.tile_entity_count);
        writer.bytes(&self.tile_entity_data);
        Ok(writer.into_inner())
    }

    /// Re-encodes the stored payload from the model, preserving compression.
    pub fn rebuild(&mut self) -> Result<(), TileSectionError> {
        let encoded = self.encode()?;
        self.stored_payload = if self.compressed {
            compress(&encoded)?
        } else {
            encoded
        };
        Ok(())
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

struct DecodedTile {
    tile: SectionTile,
    flags_rle: u8,
}

fn read_tile(
    reader: &mut PacketReader<'_>,
    frame_important: &[u8],
) -> Result<DecodedTile, TileSectionError> {
    let b1 = reader.u8()?;
    let mut b2 = 0u8;
    let mut b3 = 0u8;
    let mut b4 = 0u8;
    if b1 & 1 != 0 {
        b2 = reader.u8()?;
        if b2 & 1 != 0 {
            b3 = reader.u8()?;
            if b3 & 1 != 0 {
                b4 = reader.u8()?;
            }
        }
    }
    let mut tile = SectionTile::default();
    if b1 & 2 != 0 {
        tile.active = true;
        let low = reader.u8()?;
        tile.block = if b1 & 32 != 0 {
            u16::from(low) | (u16::from(reader.u8()?) << 8)
        } else {
            u16::from(low)
        };
        if is_frame_important(frame_important, tile.block) {
            tile.frame_x = reader.i16()?;
            tile.frame_y = reader.i16()?;
        }
        if b3 & 8 != 0 {
            tile.block_color = reader.u8()?;
        }
    }
    if b1 & 4 != 0 {
        tile.wall = u16::from(reader.u8()?);
        if b3 & 16 != 0 {
            tile.wall_color = reader.u8()?;
        }
    }
    tile.liquid_kind = match (b1 & 0b1_1000) >> 3 {
        1 => LiquidKind::Water,
        2 => LiquidKind::Lava,
        3 => LiquidKind::Honey,
        _ => LiquidKind::None,
    };
    if tile.liquid_kind != LiquidKind::None {
        tile.liquid = reader.u8()?;
    }
    if b3 & 64 != 0 {
        tile.wall |= u16::from(reader.u8()?) << 8;
    }
    if b4 & 2 != 0 {
        tile.block_coating |= COATING_ECHO;
    }
    if b4 & 4 != 0 {
        tile.wall_coating |= COATING_ECHO;
    }
    if b4 & 8 != 0 {
        tile.block_coating |= COATING_ILLUMINANT;
    }
    if b4 & 16 != 0 {
        tile.wall_coating |= COATING_ILLUMINANT;
    }
    tile.actuator = b3 & 2 != 0;
    tile.inactive = b3 & 4 != 0;
    tile.wires = (b2 & 0b1110) >> 1;
    if b3 & 32 != 0 {
        tile.wires |= 8;
    }
    let slope = (b2 & 0x70) >> 4;
    if slope == 1 {
        tile.half_block = true;
    } else if slope > 1 {
        tile.slope = slope - 1;
    }
    Ok(DecodedTile {
        tile,
        flags_rle: b1 & 0xc0,
    })
}

/// Packs one tile's flag bytes, including the "next byte present" chain.
fn tile_flag_bytes(tile: &SectionTile, repeats: usize) -> (u8, u8, u8, u8) {
    let mut b1 = 0u8;
    let mut b2 = 0u8;
    let mut b3 = 0u8;
    let mut b4 = 0u8;

    if tile.is_active() {
        b1 |= 2;
        if tile.block > 255 {
            b1 |= 32;
        }
    }
    if tile.wall != 0 {
        b1 |= 4;
        if tile.wall > 255 {
            b3 |= 64;
        }
    }
    match tile.liquid_kind {
        LiquidKind::Water | LiquidKind::Shimmer => b1 |= 8,
        LiquidKind::Lava => b1 |= 16,
        LiquidKind::Honey => b1 |= 0b1_1000,
        LiquidKind::None => {}
    }
    b2 |= (tile.wires & 0b111) << 1;
    if tile.wires & 8 != 0 {
        b3 |= 32;
    }
    if tile.half_block {
        b2 |= 1 << 4;
    } else if tile.slope > 0 {
        b2 |= (tile.slope.min(4) + 1) << 4;
    }
    if tile.actuator {
        b3 |= 2;
    }
    if tile.inactive {
        b3 |= 4;
    }
    if tile.block_color != 0 {
        b3 |= 8;
    }
    if tile.wall_color != 0 {
        b3 |= 16;
    }
    if tile.block_coating & COATING_ECHO != 0 {
        b4 |= 2;
    }
    if tile.wall_coating & COATING_ECHO != 0 {
        b4 |= 4;
    }
    if tile.block_coating & COATING_ILLUMINANT != 0 {
        b4 |= 8;
    }
    if tile.wall_coating & COATING_ILLUMINANT != 0 {
        b4 |= 16;
    }
    if repeats > 0 {
        if repeats <= 255 {
            b1 |= 0x40;
        } else {
            b1 |= 0x80;
        }
    }
    if b4 != 0 {
        b3 |= 1;
    }
    if b3 != 0 {
        b2 |= 1;
    }
    if b2 != 0 {
        b1 |= 1;
    }
    (b1, b2, b3, b4)
}

fn write_tile_run(
    writer: &mut PacketWriter,
    tile: &SectionTile,
    run: usize,
    frame_important: &[u8],
) {
    let repeats = run - 1;
    let (b1, b2, b3, b4) = tile_flag_bytes(tile, repeats);

    writer.u8(b1);
    if b1 & 1 != 0 {
        writer.u8(b2);
        if b2 & 1 != 0 {
            writer.u8(b3);
            if b3 & 1 != 0 {
                writer.u8(b4);
            }
        }
    }
    if tile.is_active() {
        writer.u8(tile.block as u8);
        if tile.block > 255 {
            writer.u8((tile.block >> 8) as u8);
        }
        if is_frame_important(frame_important, tile.block) {
            writer.i16(tile.frame_x);
            writer.i16(tile.frame_y);
        }
        if tile.block_color != 0 {
            writer.u8(tile.block_color);
        }
    }
    if tile.wall != 0 {
        writer.u8(tile.wall as u8);
        if tile.wall_color != 0 {
            writer.u8(tile.wall_color);
        }
    }
    if tile.liquid_kind != LiquidKind::None {
        writer.u8(tile.liquid);
    }
    if tile.wall > 255 {
        writer.u8((tile.wall >> 8) as u8);
    }
    if repeats > 0 {
        if repeats <= 255 {
            writer.u8(repeats as u8);
        } else {
            writer.i16(repeats as i16);
        }
    }
}

fn read_record_count(reader: &mut PacketReader<'_>) -> Result<usize, TileSectionError> {
    let count = reader.i16()?;
    if !(0..=MAX_RECORDS).contains(&count) {
        return Err(TileSectionError::InvalidRecordCount(count));
    }
    Ok(count as usize)
}

fn is_frame_important(bitset: &[u8], block: u16) -> bool {
    bitset
        .get(usize::from(block) / 8)
        .is_some_and(|byte| byte & (1 << (block % 8)) != 0)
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

fn compress(data: &[u8]) -> Result<Vec<u8>, TileSectionError> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data)?;
    Ok(encoder.finish()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_built_section_roundtrips_through_frames() {
        // Bit 1 set: block 1 carries frame coordinates.
        let frame_important = [0b0000_0010];
        let tiles = vec![
            SectionTile {
                active: true,
                block: 1,
                frame_x: 36,
                frame_y: 18,
                ..SectionTile::default()
            },
            SectionTile::default(),
            SectionTile {
                wall: 3,
                liquid: 120,
                liquid_kind: LiquidKind::Water,
                ..SectionTile::default()
            },
            SectionTile {
                active: true,
                block: 300,
                block_color: 2,
                block_coating: COATING_ECHO | COATING_ILLUMINANT,
                // Extended wall id exercises the high wall byte.
                wall: 700,
                wall_color: 7,
                wall_coating: COATING_ILLUMINANT,
                ..SectionTile::default()
            },
        ];
        let mut section = TileSection::new(4, 8, 2, 2, tiles.clone(), &frame_important).unwrap();
        section.chests.push(SectionChest {
            id: 0,
            x: 4,
            y: 8,
            name: "Loot".into(),
        });
        section.rebuild().unwrap();
        let frame = section.to_frame().unwrap();
        let parsed = TileSection::parse(&frame, &frame_important).unwrap();
        assert_eq!(parsed.tiles, tiles);
        assert_eq!(parsed.chests, section.chests);
    }

    #[test]
    fn a_built_section_rejects_a_wrong_tile_count() {
        let err = TileSection::new(0, 0, 2, 2, vec![SectionTile::default()], &[]).unwrap_err();
        assert!(matches!(
            err,
            TileSectionError::TileCount {
                expected: 4,
                found: 1
            }
        ));
    }
}

#[cfg(test)]
mod state_tests {
    use super::*;
    use terraria_core::Tile;

    #[test]
    fn tile_state_survives_the_wire_mapping() {
        let tile = Tile {
            active: true,
            block: 1,
            wall: 3,
            liquid: 50,
            liquid_kind: LiquidKind::Water,
            flags: (1 << 17) | (1 << 18) | (1 << 13) | (1 << 9) | (1 << 10) | (2 << 20),
            ..Tile::default()
        };
        let section = SectionTile::from_tile(&tile);
        assert_eq!(section.wires, 0b1011);
        assert_eq!(section.slope, 1);
        assert!(!section.half_block);
        assert!(section.actuator);
        assert!(section.inactive);
        let back = section.as_tile();
        assert_eq!(back.flags, tile.flags);
        assert_eq!(back.block, tile.block);
        assert_eq!(back.liquid, tile.liquid);
    }

    #[test]
    fn coatings_survive_the_wire_mapping() {
        // Documented bits 25-28: block echo, wall echo, block illuminant,
        // wall illuminant.
        let tile = Tile {
            active: true,
            block: 1,
            wall: 3,
            flags: (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4),
            ..Tile::default()
        };
        let section = SectionTile::from_tile(&tile);
        assert_eq!(section.block_coating, COATING_ECHO | COATING_ILLUMINANT);
        assert_eq!(section.wall_coating, COATING_ECHO | COATING_ILLUMINANT);
        assert_eq!(section.as_tile().flags, tile.flags);
    }

    #[test]
    fn extended_walls_survive_the_wire_mapping() {
        // Save model: low byte 200, high byte 7, marker in `wall`.
        let tile = Tile {
            active: true,
            block: 1,
            wall: 456,
            wall_extra: 7,
            flags: 1 << 14,
            ..Tile::default()
        };
        let section = SectionTile::from_tile(&tile);
        assert_eq!(section.wall, 0x07c8);
        let back = section.as_tile();
        assert_eq!(back.wall, tile.wall);
        assert_eq!(back.wall_extra, tile.wall_extra);
        assert_eq!(back.flags, tile.flags);

        let plain = Tile {
            active: true,
            block: 1,
            wall: 5,
            ..Tile::default()
        };
        let back = SectionTile::from_tile(&plain).as_tile();
        assert_eq!((back.wall, back.wall_extra), (5, 0));
    }

    #[test]
    fn half_blocks_use_shape_one() {
        let tile = Tile {
            active: true,
            block: 1,
            flags: 1 << 20,
            ..Tile::default()
        };
        let section = SectionTile::from_tile(&tile);
        assert!(section.half_block);
        assert_eq!(section.slope, 0);
        assert_eq!(section.as_tile().flags, tile.flags);
    }
}
