//! Tile section of a Terraria world.
//!
//! Tiles are stored column by column (`x * height + y`). Each tile starts with
//! a flag byte, followed by up to three more flag bytes when their predecessor
//! says so. Block, framing, wall, paint and liquid data follow, and runs are
//! length-encoded. The grid is complete when `width * height` tiles have been
//! produced.

use crate::error::SaveError;
use crate::reader::ByteReader;
use crate::writer::ByteWriter;

/// Tiles above this count are refused before allocation.
const MAX_TILES: usize = 32_000_000;

/// Which liquid a tile holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LiquidKind {
    /// No liquid.
    #[default]
    None,
    /// Water.
    Water,
    /// Lava.
    Lava,
    /// Honey.
    Honey,
    /// Shimmer.
    Shimmer,
}

/// One world tile.
///
/// `flags` packs the second, third and fourth flag bytes as
/// `(flag2 << 16) | (flag3 << 8) | flag4`. Keeping the raw bits preserves
/// wires, slope, actuator, echo and illumination information that later layers
/// decode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tile {
    block: u16,
    wall: u16,
    frame_x: i16,
    frame_y: i16,
    liquid: u8,
    liquid_kind: LiquidKind,
    block_paint: u8,
    wall_paint: u8,
    wall_extra: u8,
    flags: u32,
}

impl Tile {
    /// Block (tile type) id, zero when inactive.
    #[must_use]
    pub fn block(&self) -> u16 {
        self.block
    }

    /// Wall id, zero when absent.
    #[must_use]
    pub fn wall(&self) -> u16 {
        self.wall
    }

    /// Horizontal frame coordinate for frame-important blocks.
    #[must_use]
    pub fn frame_x(&self) -> i16 {
        self.frame_x
    }

    /// Vertical frame coordinate for frame-important blocks.
    #[must_use]
    pub fn frame_y(&self) -> i16 {
        self.frame_y
    }

    /// Liquid amount, 0–255.
    #[must_use]
    pub fn liquid(&self) -> u8 {
        self.liquid
    }

    /// Liquid type.
    #[must_use]
    pub fn liquid_kind(&self) -> LiquidKind {
        self.liquid_kind
    }

    /// Block paint id, zero when unpainted.
    #[must_use]
    pub fn block_paint(&self) -> u8 {
        self.block_paint
    }

    /// Wall paint id, zero when unpainted.
    #[must_use]
    pub fn wall_paint(&self) -> u8 {
        self.wall_paint
    }

    /// Extra byte stored with an extended wall id.
    #[must_use]
    pub fn wall_extra(&self) -> u8 {
        self.wall_extra
    }

    /// Raw packed flag bytes (`flag2 << 16 | flag3 << 8 | flag4`).
    #[must_use]
    pub fn flags(&self) -> u32 {
        self.flags
    }
}

/// Complete tile grid of a world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileGrid {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl TileGrid {
    /// Decodes a tile section for a world of `width` by `height` tiles.
    ///
    /// `tile_frame_important` is the bitset from the file header: one bit per
    /// block type, least significant bit first.
    pub(crate) fn decode(
        section: &[u8],
        width: i32,
        height: i32,
        tile_frame_important: &[u8],
    ) -> Result<Self, SaveError> {
        if width <= 0 || height <= 0 {
            return Err(SaveError::InvalidDimensions { width, height });
        }
        let width = width as usize;
        let height = height as usize;
        let total = width
            .checked_mul(height)
            .ok_or(SaveError::TooManyTiles(usize::MAX))?;
        if total > MAX_TILES {
            return Err(SaveError::TooManyTiles(total));
        }
        let mut r = ByteReader::new(section);
        let mut tiles = Vec::with_capacity(total);
        while tiles.len() < total {
            let b1 = r.u8()?;
            let mut b2 = 0u8;
            let mut b3 = 0u8;
            let mut b4 = 0u8;
            if b1 & 0x01 != 0 {
                b2 = r.u8()?;
                if b2 & 0x01 != 0 {
                    b3 = r.u8()?;
                    if b3 & 0x01 != 0 {
                        b4 = r.u8()?;
                    }
                }
            }
            let mut tile = Tile {
                flags: (u32::from(b2) << 16) | (u32::from(b3) << 8) | u32::from(b4),
                ..Tile::default()
            };

            if b1 & 0x02 != 0 {
                tile.block = if b1 & 0x20 != 0 {
                    r.u16()?
                } else {
                    u16::from(r.u8()?)
                };
                if is_tile_frame_important(tile.block, tile_frame_important) {
                    tile.frame_x = r.i16()?;
                    tile.frame_y = r.i16()?;
                }
                if b3 & 0x08 != 0 {
                    tile.block_paint = r.u8()?;
                }
            }
            if b1 & 0x04 != 0 {
                tile.wall = u16::from(r.u8()?);
                if b3 & 0x10 != 0 {
                    tile.wall_paint = r.u8()?;
                }
            }
            let liquid_type = (b1 & 0x18) >> 3;
            if liquid_type != 0 {
                tile.liquid = r.u8()?;
                tile.liquid_kind = if b3 & 0x80 != 0 {
                    LiquidKind::Shimmer
                } else {
                    match liquid_type {
                        1 => LiquidKind::Water,
                        2 => LiquidKind::Lava,
                        3 => LiquidKind::Honey,
                        _ => LiquidKind::None,
                    }
                };
            }
            if b3 & 0x40 != 0 {
                tile.wall_extra = r.u8()?;
                tile.wall = tile.wall.wrapping_add(256);
            }

            let mut repeat = 1usize;
            match b1 & 0xc0 {
                0x40 => repeat = usize::from(r.u8()?) + 1,
                0x80 => {
                    let run = r.i16()?;
                    if run < 0 {
                        return Err(SaveError::InvalidTileRun(run));
                    }
                    repeat = usize::try_from(run).unwrap_or(usize::MAX) + 1;
                }
                _ => {}
            }
            if tiles.len().saturating_add(repeat) > total {
                return Err(SaveError::TileRepeatOverflow {
                    decoded: tiles.len(),
                    repeat,
                    total,
                });
            }
            tiles.extend(std::iter::repeat_n(tile, repeat));
        }
        if r.remaining() != 0 {
            return Err(SaveError::TrailingTileData(r.remaining()));
        }
        Ok(Self {
            width,
            height,
            tiles,
        })
    }

    /// Encodes the grid back into the tile section.
    ///
    /// `tile_frame_important` must match the bitset used when decoding.
    #[must_use]
    pub fn to_bytes(&self, tile_frame_important: &[u8]) -> Vec<u8> {
        let mut w = ByteWriter::new();
        let mut index = 0usize;
        while index < self.tiles.len() {
            let tile = self.tiles[index];
            let mut run = 1usize;
            // Runs never cross a column: the game repeats them along Y only.
            let rows_left = self.height - index % self.height;
            let max_run = rows_left.min(32_768);
            while run < max_run && self.tiles[index + run] == tile {
                run += 1;
            }
            // These blocks have special runtime handling and are not run-length
            // encoded by the game's own saver.
            if matches!(tile.block, 423 | 520) {
                run = 1;
            }
            write_tile(&mut w, &tile, run, tile_frame_important);
            index += run;
        }
        w.into_inner()
    }

    /// Grid width in tiles.
    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Grid height in tiles.
    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }

    /// All tiles in column-major order (`x * height + y`).
    #[must_use]
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    /// Tile at `(x, y)`, if inside the grid.
    #[must_use]
    pub fn tile(&self, x: usize, y: usize) -> Option<&Tile> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.tiles.get(x * self.height + y)
    }
}

fn write_tile(w: &mut ByteWriter, tile: &Tile, run: usize, tile_frame_important: &[u8]) {
    let mut b1 = 0u8;
    let mut b2 = ((tile.flags >> 16) & 0xff) as u8 & !0x01;
    let mut b3 = ((tile.flags >> 8) & 0xff) as u8 & !0x01;
    let b4 = (tile.flags & 0xff) as u8;

    if tile.block != 0 {
        b1 |= 0x02;
        if tile.block > 255 {
            b1 |= 0x20;
        }
    }
    if tile.wall != 0 {
        b1 |= 0x04;
        if tile.wall > 255 {
            b3 |= 0x40;
        }
    }
    if tile.liquid != 0 {
        match tile.liquid_kind {
            LiquidKind::Water => b1 |= 0x08,
            LiquidKind::Lava => b1 |= 0x10,
            LiquidKind::Honey => b1 |= 0x18,
            LiquidKind::Shimmer => {
                b1 |= 0x08;
                b3 |= 0x80;
            }
            LiquidKind::None => {}
        }
    }
    if tile.block_paint != 0 {
        b3 |= 0x08;
    }
    if tile.wall_paint != 0 {
        b3 |= 0x10;
    }

    let extra = run - 1;
    if extra > 0 {
        if extra <= 255 {
            b1 |= 0x40;
        } else {
            b1 |= 0x80;
        }
    }
    if b4 != 0 {
        b3 |= 0x01;
    }
    if b3 != 0 {
        b2 |= 0x01;
    }
    if b2 != 0 {
        b1 |= 0x01;
    }

    w.u8(b1);
    if b1 & 0x01 != 0 {
        w.u8(b2);
        if b2 & 0x01 != 0 {
            w.u8(b3);
            if b3 & 0x01 != 0 {
                w.u8(b4);
            }
        }
    }

    if tile.block != 0 {
        if tile.block > 255 {
            w.u16(tile.block);
        } else {
            w.u8(tile.block as u8);
        }
        if is_tile_frame_important(tile.block, tile_frame_important) {
            w.i16(tile.frame_x);
            w.i16(tile.frame_y);
        }
        if tile.block_paint != 0 {
            w.u8(tile.block_paint);
        }
    }
    if tile.wall != 0 {
        w.u8(tile.wall as u8);
        if tile.wall_paint != 0 {
            w.u8(tile.wall_paint);
        }
    }
    if tile.liquid != 0 {
        w.u8(tile.liquid);
    }
    if b3 & 0x40 != 0 {
        w.u8(tile.wall_extra);
    }
    if extra > 0 {
        if extra <= 255 {
            w.u8(extra as u8);
        } else {
            w.i16(extra as i16);
        }
    }
}

fn is_tile_frame_important(block: u16, bitset: &[u8]) -> bool {
    bitset
        .get(usize::from(block) / 8)
        .is_some_and(|byte| byte & (1 << (block % 8)) != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_byte_rle_repeats_a_tile() {
        let grid = TileGrid::decode(&[0x40, 2], 1, 3, &[]).unwrap();
        assert_eq!(grid.tiles().len(), 3);
    }

    #[test]
    fn two_byte_rle_repeats_a_block() {
        let grid = TileGrid::decode(&[0x82, 1, 2, 0], 3, 1, &[]).unwrap();
        assert_eq!(grid.tiles().len(), 3);
        assert!(grid.tiles().iter().all(|tile| tile.block() == 1));
    }

    #[test]
    fn frame_important_block_reads_its_frame() {
        let grid = TileGrid::decode(&[0x02, 5, 10, 0, 0xec, 0xff], 1, 1, &[0b0010_0000]).unwrap();
        let tile = grid.tile(0, 0).unwrap();
        assert_eq!(tile.block(), 5);
        assert_eq!(tile.frame_x(), 10);
        assert_eq!(tile.frame_y(), -20);
    }

    #[test]
    fn extended_wall_byte_follows_liquid() {
        let grid = TileGrid::decode(&[0x0d, 0x01, 0x40, 200, 100, 7], 1, 1, &[]).unwrap();
        let tile = grid.tile(0, 0).unwrap();
        assert_eq!(tile.wall(), 456);
        assert_eq!(tile.wall_extra(), 7);
        assert_eq!(tile.liquid(), 100);
    }

    #[test]
    fn extended_block_id_is_little_endian_u16() {
        let grid = TileGrid::decode(&[0x22, 0x02, 0x01], 1, 1, &[]).unwrap();
        assert_eq!(grid.tile(0, 0).unwrap().block(), 0x0102);
    }

    #[test]
    fn encodes_a_one_byte_run() {
        let grid = TileGrid {
            width: 1,
            height: 3,
            tiles: vec![Tile::default(); 3],
        };
        assert_eq!(grid.to_bytes(&[]), [0x40, 2]);
    }

    #[test]
    fn encodes_a_two_byte_run() {
        let grid = TileGrid {
            width: 1,
            height: 300,
            tiles: vec![Tile::default(); 300],
        };
        assert_eq!(grid.to_bytes(&[]), [0x80, 0x2b, 0x01]);
    }

    #[test]
    fn encodes_a_block_without_a_run() {
        let grid = TileGrid {
            width: 1,
            height: 1,
            tiles: vec![Tile {
                block: 1,
                ..Tile::default()
            }],
        };
        assert_eq!(grid.to_bytes(&[]), [0x02, 1]);
    }
}
