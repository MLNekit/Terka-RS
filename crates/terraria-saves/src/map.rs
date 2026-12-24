//! Terraria `.map` minimap saves.
//!
//! Format source: the public "Map File Format" documentation of the
//! `terraria-map-dump` project, based on reverse engineering. A map stores one
//! entry per world tile: a classification (tile, wall, liquid, background), a
//! palette index, a paint index and a light level. Tile data is raw-deflate
//! compressed and run-length encoded.
//!
//! No real 1.4.6.2 sample has been verified yet, so the parser is written
//! against the documented layout and tested with synthetic files.

use std::io::{Read, Write};

use thiserror::Error;

use crate::error::SaveError;
use crate::reader::ByteReader;
use crate::writer::ByteWriter;

/// Magic string in the file header.
pub const MAP_MAGIC: &[u8; 7] = b"relogic";
/// File type byte for maps.
pub const MAP_FILE_TYPE: u8 = 1;
/// Upper bound on map tiles (a large world has about 20 million).
pub const MAX_MAP_TILES: usize = 64_000_000;

/// Map read/write failures.
#[derive(Debug, Error)]
pub enum MapError {
    /// Bounds-checked reading failed.
    #[error(transparent)]
    Save(#[from] SaveError),
    /// Deflate decoding or encoding failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The magic string is missing.
    #[error("not a Terraria map file")]
    InvalidMagic,
    /// The file type byte is not a map.
    #[error("unsupported map file type {0}")]
    UnsupportedFileType(u8),
    /// Width or height is zero or too large.
    #[error("invalid map dimensions {width}x{height}")]
    InvalidDimensions {
        /// Width in tiles.
        width: u32,
        /// Height in tiles.
        height: u32,
    },
    /// Width × height exceeds [`MAX_MAP_TILES`].
    #[error("map of {0} tiles exceeds the safety limit")]
    TooManyTiles(usize),
    /// The tile stream produced more tiles than the header promised.
    #[error("map data holds more than {0} tiles")]
    TooManyTilesDecoded(usize),
    /// The tile stream ended before the promised count.
    #[error("map has {found} tiles, expected {expected}")]
    TileCount {
        /// Expected total.
        expected: usize,
        /// Decoded total.
        found: usize,
    },
    /// Palette option bytes do not match the multiple-option bitsets.
    #[error("map palette has {found} option bytes, expected {expected}")]
    InvalidPalette {
        /// Expected count.
        expected: usize,
        /// Stored count.
        found: usize,
    },
}

/// What one map entry depicts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapClassification {
    /// Nothing explored yet.
    Unknown,
    /// A tile.
    Tile,
    /// A wall.
    Wall,
    /// Water.
    Water,
    /// Lava.
    Lava,
    /// Honey.
    Honey,
    /// Sky above the surface, hell below.
    SkyOrHell,
    /// Dirt above the rock layer, rock below.
    DirtOrRock,
}

impl MapClassification {
    fn from_bits(bits: u8) -> Self {
        match bits {
            1 => Self::Tile,
            2 => Self::Wall,
            3 => Self::Water,
            4 => Self::Lava,
            5 => Self::Honey,
            6 => Self::SkyOrHell,
            7 => Self::DirtOrRock,
            _ => Self::Unknown,
        }
    }

    fn bits(self) -> u8 {
        match self {
            Self::Unknown => 0,
            Self::Tile => 1,
            Self::Wall => 2,
            Self::Water => 3,
            Self::Lava => 4,
            Self::Honey => 5,
            Self::SkyOrHell => 6,
            Self::DirtOrRock => 7,
        }
    }

    /// Whether the entry carries a tile/wall type id.
    fn has_type(self) -> bool {
        matches!(self, Self::Tile | Self::Wall | Self::DirtOrRock)
    }
}

/// One explored map cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapTile {
    /// What the cell depicts.
    pub classification: MapClassification,
    /// Tile, wall or background type id when the classification carries one.
    pub tile_type: u16,
    /// Raw stored paint byte (the paint id shifted left by one).
    pub paint: u8,
    /// Light level, 0–255.
    pub light: u8,
}

impl MapTile {
    /// Paint id as the game uses it.
    #[must_use]
    pub fn paint_id(&self) -> u8 {
        self.paint >> 1
    }
}

/// Palette metadata needed to write a map back unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MapPalette {
    /// Number of tile ids.
    pub tile_count: u16,
    /// Number of wall ids.
    pub wall_count: u16,
    /// Number of liquid entries.
    pub liquid_count: u16,
    /// Number of sky shades.
    pub sky_count: u16,
    /// Number of dirt background shades.
    pub dirt_count: u16,
    /// Number of rock background shades.
    pub rock_count: u16,
    /// Bitset of tile ids with several palette options.
    pub tile_multiple: Vec<u8>,
    /// Bitset of wall ids with several palette options.
    pub wall_multiple: Vec<u8>,
    /// Option count for each set bit in `tile_multiple`, in order.
    pub tile_options: Vec<u8>,
    /// Option count for each set bit in `wall_multiple`, in order.
    pub wall_options: Vec<u8>,
}

impl MapPalette {
    fn tile_multiple_len(&self) -> usize {
        usize::from(self.tile_count).div_ceil(8)
    }

    fn wall_multiple_len(&self) -> usize {
        usize::from(self.wall_count).div_ceil(8)
    }

    /// Number of tile ids that have several options.
    fn expected_tile_options(&self) -> usize {
        count_bits(&self.tile_multiple, usize::from(self.tile_count))
    }

    /// Number of wall ids that have several options.
    fn expected_wall_options(&self) -> usize {
        count_bits(&self.wall_multiple, usize::from(self.wall_count))
    }
}

fn count_bits(bitset: &[u8], limit: usize) -> usize {
    (0..limit)
        .filter(|index| {
            bitset
                .get(index / 8)
                .is_some_and(|byte| byte & (1 << (index % 8)) != 0)
        })
        .count()
}

/// A parsed `.map` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapFile {
    /// Save format version.
    pub version: i32,
    /// Save revision.
    pub revision: u32,
    /// Favorite flag stored in the header.
    pub favorite: u64,
    /// World name.
    pub world_name: String,
    /// Numeric world id.
    pub world_id: i32,
    /// Map width in tiles.
    pub width: usize,
    /// Map height in tiles.
    pub height: usize,
    /// Palette metadata.
    pub palette: MapPalette,
    /// One entry per tile, left to right then top to bottom.
    pub tiles: Vec<MapTile>,
}

impl MapFile {
    /// Parses a `.map` file.
    pub fn parse(bytes: &[u8]) -> Result<Self, MapError> {
        let mut reader = ByteReader::new(bytes);
        let version = reader.i32()?;
        if reader.take(7)? != MAP_MAGIC {
            return Err(MapError::InvalidMagic);
        }
        let file_type = reader.u8()?;
        if file_type != MAP_FILE_TYPE {
            return Err(MapError::UnsupportedFileType(file_type));
        }
        let revision = reader.u32()?;
        let favorite = reader.u64()?;
        let world_name = reader.string()?;
        let world_id = reader.i32()?;
        // The file stores height before width.
        let height = reader.u32()?;
        let width = reader.u32()?;
        let (Ok(height_usize), Ok(width_usize)) = (usize::try_from(height), usize::try_from(width))
        else {
            return Err(MapError::InvalidDimensions { width, height });
        };
        if width_usize == 0 || height_usize == 0 {
            return Err(MapError::InvalidDimensions { width, height });
        }
        let total = width_usize
            .checked_mul(height_usize)
            .ok_or(MapError::TooManyTiles(usize::MAX))?;
        if total > MAX_MAP_TILES {
            return Err(MapError::TooManyTiles(total));
        }
        let tile_count = reader.u16()?;
        let wall_count = reader.u16()?;
        let liquid_count = reader.u16()?;
        let sky_count = reader.u16()?;
        let dirt_count = reader.u16()?;
        let rock_count = reader.u16()?;
        let mut palette = MapPalette {
            tile_count,
            wall_count,
            liquid_count,
            sky_count,
            dirt_count,
            rock_count,
            tile_multiple: Vec::new(),
            wall_multiple: Vec::new(),
            tile_options: Vec::new(),
            wall_options: Vec::new(),
        };
        palette.tile_multiple = reader.take(palette.tile_multiple_len())?.to_vec();
        palette.wall_multiple = reader.take(palette.wall_multiple_len())?.to_vec();
        for _ in 0..palette.expected_tile_options() {
            palette.tile_options.push(reader.u8()?);
        }
        for _ in 0..palette.expected_wall_options() {
            palette.wall_options.push(reader.u8()?);
        }

        let compressed = reader.take(reader.remaining())?;
        let limit = total.saturating_mul(8).saturating_add(1024);
        let mut decoder = flate2::read::DeflateDecoder::new(compressed);
        let mut data = Vec::new();
        decoder
            .by_ref()
            .take(limit as u64 + 1)
            .read_to_end(&mut data)?;
        if data.len() > limit {
            return Err(MapError::TooManyTilesDecoded(total));
        }
        let tiles = decode_tiles(&data, total)?;
        Ok(Self {
            version,
            revision,
            favorite,
            world_name,
            world_id,
            width: width_usize,
            height: height_usize,
            palette,
            tiles,
        })
    }

    /// Serializes the map.
    pub fn write(&self) -> Result<Vec<u8>, MapError> {
        let tile_total = self
            .width
            .checked_mul(self.height)
            .ok_or(MapError::TooManyTiles(usize::MAX))?;
        if tile_total == 0 {
            return Err(MapError::InvalidDimensions {
                width: self.width.min(u32::MAX as usize) as u32,
                height: self.height.min(u32::MAX as usize) as u32,
            });
        }
        if tile_total > MAX_MAP_TILES {
            return Err(MapError::TooManyTiles(tile_total));
        }
        if self.tiles.len() != tile_total {
            return Err(MapError::TileCount {
                expected: tile_total,
                found: self.tiles.len(),
            });
        }
        let palette = &self.palette;
        if palette.tile_multiple.len() != palette.tile_multiple_len()
            || palette.wall_multiple.len() != palette.wall_multiple_len()
            || palette.tile_options.len() != palette.expected_tile_options()
            || palette.wall_options.len() != palette.expected_wall_options()
        {
            return Err(MapError::InvalidPalette {
                expected: palette.expected_tile_options() + palette.expected_wall_options(),
                found: palette.tile_options.len() + palette.wall_options.len(),
            });
        }
        let width = u32::try_from(self.width).map_err(|_| MapError::InvalidDimensions {
            width: u32::MAX,
            height: 0,
        })?;
        let height = u32::try_from(self.height).map_err(|_| MapError::InvalidDimensions {
            width: 0,
            height: u32::MAX,
        })?;

        let mut writer = ByteWriter::new();
        writer.i32(self.version);
        writer.bytes(MAP_MAGIC);
        writer.u8(MAP_FILE_TYPE);
        writer.u32(self.revision);
        writer.u64(self.favorite);
        writer.string(&self.world_name);
        writer.i32(self.world_id);
        writer.u32(height);
        writer.u32(width);
        writer.u16(palette.tile_count);
        writer.u16(palette.wall_count);
        writer.u16(palette.liquid_count);
        writer.u16(palette.sky_count);
        writer.u16(palette.dirt_count);
        writer.u16(palette.rock_count);
        writer.bytes(&palette.tile_multiple);
        writer.bytes(&palette.wall_multiple);
        writer.bytes(&palette.tile_options);
        writer.bytes(&palette.wall_options);

        let data = encode_tiles(&self.tiles);
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&data)?;
        writer.bytes(&encoder.finish()?);
        Ok(writer.into_inner())
    }

    /// Map entry at `(x, y)`, or `None` outside the map.
    #[must_use]
    pub fn tile(&self, x: usize, y: usize) -> Option<&MapTile> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.tiles.get(y * self.width + x)
    }
}

fn decode_tiles(data: &[u8], total: usize) -> Result<Vec<MapTile>, MapError> {
    let mut reader = ByteReader::new(data);
    let mut tiles = Vec::with_capacity(total.min(1 << 20));
    while tiles.len() < total {
        let flags = reader.u8()?;
        let paint = if flags & 0x01 != 0 { reader.u8()? } else { 0 };
        let classification = MapClassification::from_bits((flags & 0x0E) >> 1);
        let word_type = flags & 0x10 != 0;
        let light_saved = flags & 0x20 != 0;
        let rle_byte = flags & 0x40 != 0;
        let rle_word = flags & 0x80 != 0;
        let tile_type = if classification.has_type() {
            if word_type {
                reader.u16()?
            } else {
                u16::from(reader.u8()?)
            }
        } else {
            0
        };
        let light = if light_saved {
            reader.u8()?
        } else if classification == MapClassification::Unknown {
            0
        } else {
            255
        };
        let repeats = if rle_byte {
            u16::from(reader.u8()?)
        } else if rle_word {
            reader.u16()?
        } else {
            0
        };
        let extra_lights = if repeats > 0 && light_saved {
            let mut lights = Vec::with_capacity(usize::from(repeats));
            for _ in 0..repeats {
                lights.push(reader.u8()?);
            }
            Some(lights)
        } else {
            None
        };
        let tile = MapTile {
            classification,
            tile_type,
            paint,
            light,
        };
        tiles.push(tile);
        for index in 0..usize::from(repeats) {
            let mut duplicate = tile;
            if let Some(lights) = &extra_lights {
                duplicate.light = lights[index];
            }
            tiles.push(duplicate);
        }
        if tiles.len() > total {
            return Err(MapError::TooManyTilesDecoded(total));
        }
    }
    Ok(tiles)
}

fn encode_tiles(tiles: &[MapTile]) -> Vec<u8> {
    let mut writer = ByteWriter::new();
    for tile in tiles {
        let mut flags = tile.classification.bits() << 1;
        if tile.paint != 0 {
            flags |= 0x01;
        }
        if tile.classification.has_type() && tile.tile_type > 255 {
            flags |= 0x10;
        }
        if tile.light != 255
            && !(tile.classification == MapClassification::Unknown && tile.light == 0)
        {
            flags |= 0x20;
        }
        writer.u8(flags);
        if tile.paint != 0 {
            writer.u8(tile.paint);
        }
        if tile.classification.has_type() {
            if tile.tile_type > 255 {
                writer.u16(tile.tile_type);
            } else {
                writer.u8(tile.tile_type as u8);
            }
        }
        if flags & 0x20 != 0 {
            writer.u8(tile.light);
        }
    }
    writer.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> MapPalette {
        MapPalette {
            tile_count: 4,
            wall_count: 2,
            liquid_count: 3,
            sky_count: 4,
            dirt_count: 4,
            rock_count: 4,
            tile_multiple: vec![0b0000_0101],
            wall_multiple: vec![0b0000_0010],
            tile_options: vec![3, 2],
            wall_options: vec![2],
        }
    }

    fn map() -> MapFile {
        let tiles = vec![
            MapTile {
                classification: MapClassification::Tile,
                tile_type: 300,
                paint: 0,
                light: 200,
            },
            MapTile {
                classification: MapClassification::Wall,
                tile_type: 7,
                paint: 6,
                light: 255,
            },
            MapTile {
                classification: MapClassification::Water,
                tile_type: 0,
                paint: 0,
                light: 80,
            },
            MapTile {
                classification: MapClassification::Unknown,
                tile_type: 0,
                paint: 0,
                light: 0,
            },
            MapTile {
                classification: MapClassification::SkyOrHell,
                tile_type: 0,
                paint: 0,
                light: 255,
            },
            MapTile {
                classification: MapClassification::DirtOrRock,
                tile_type: 25,
                paint: 0,
                light: 255,
            },
        ];
        MapFile {
            version: 0xBC,
            revision: 3,
            favorite: 0,
            world_name: "Test World".to_string(),
            world_id: 42,
            width: 3,
            height: 2,
            palette: palette(),
            tiles,
        }
    }

    #[test]
    fn a_map_roundtrips() {
        let map = map();
        let bytes = map.write().unwrap();
        let parsed = MapFile::parse(&bytes).unwrap();
        assert_eq!(parsed, map);
        assert_eq!(
            parsed.tile(2, 1).unwrap().classification,
            MapClassification::DirtOrRock
        );
    }

    #[test]
    fn header_fields_are_preserved() {
        let mut map = map();
        map.revision = 17;
        map.favorite = 0x1234_5678_9abc;
        map.world_name = "Another world".to_string();
        map.world_id = -5;
        let parsed = MapFile::parse(&map.write().unwrap()).unwrap();
        assert_eq!(parsed.revision, 17);
        assert_eq!(parsed.favorite, 0x1234_5678_9abc);
        assert_eq!(parsed.world_name, "Another world");
        assert_eq!(parsed.world_id, -5);
        assert_eq!(parsed.version, 0xBC);
    }

    #[test]
    fn rle_expands_duplicates_with_their_lights() {
        // Tile, light saved, RLE byte, 3 repeats with their own lights.
        let data = [0x62, 1, 100, 3, 50, 60, 70];
        let tiles = decode_tiles(&data, 4).unwrap();
        assert_eq!(tiles.len(), 4);
        assert!(
            tiles
                .iter()
                .all(|tile| tile.classification == MapClassification::Tile)
        );
        assert_eq!(
            tiles.iter().map(|tile| tile.light).collect::<Vec<_>>(),
            [100, 50, 60, 70]
        );
    }

    #[test]
    fn truncated_tile_data_is_an_error() {
        // Promises a 4-byte stack but the frame ends after the flags.
        let data = [0x42];
        assert!(decode_tiles(&data, 1).is_err());
    }

    #[test]
    fn too_many_decoded_tiles_are_rejected() {
        // One structure with 10 repeats in a map of 3 tiles.
        let data = [0x42, 1, 10];
        assert!(matches!(
            decode_tiles(&data, 3),
            Err(MapError::TooManyTilesDecoded(3))
        ));
    }

    #[test]
    fn wrong_magic_is_rejected() {
        let mut bytes = map().write().unwrap();
        bytes[4] = b'x';
        assert!(matches!(
            MapFile::parse(&bytes),
            Err(MapError::InvalidMagic)
        ));
    }

    #[test]
    fn wrong_file_type_is_rejected() {
        let mut bytes = map().write().unwrap();
        bytes[11] = 2;
        assert!(matches!(
            MapFile::parse(&bytes),
            Err(MapError::UnsupportedFileType(2))
        ));
    }

    #[test]
    fn zero_dimensions_are_rejected() {
        let mut bytes = map().write().unwrap();
        // Height follows the world id: version(4) + magic(7) + type(1) + revision(4)
        // + favorite(8) + name(1 + 10) + world id(4).
        let offset = 4 + 7 + 1 + 4 + 8 + 1 + "Test World".len() + 4;
        bytes[offset..offset + 4].copy_from_slice(&0u32.to_le_bytes());
        assert!(matches!(
            MapFile::parse(&bytes),
            Err(MapError::InvalidDimensions { .. })
        ));
    }

    #[test]
    fn palette_padding_bits_are_ignored() {
        let mut palette = MapPalette {
            tile_count: 3,
            wall_count: 0,
            ..MapPalette::default()
        };
        palette.tile_multiple = vec![0b0000_0111];
        assert_eq!(palette.expected_tile_options(), 3);
        palette.tile_options = vec![1, 1, 1];
        let map = MapFile {
            version: 1,
            revision: 0,
            favorite: 0,
            world_name: "P".to_string(),
            world_id: 0,
            width: 1,
            height: 1,
            palette,
            tiles: vec![MapTile {
                classification: MapClassification::Unknown,
                tile_type: 0,
                paint: 0,
                light: 0,
            }],
        };
        let parsed = MapFile::parse(&map.write().unwrap()).unwrap();
        assert_eq!(parsed.palette, map.palette);
    }

    #[test]
    fn inconsistent_palette_is_rejected_on_write() {
        let mut map = map();
        map.palette.tile_options.pop();
        assert!(matches!(map.write(), Err(MapError::InvalidPalette { .. })));
    }

    #[test]
    fn tile_count_must_match_dimensions() {
        let mut map = map();
        map.tiles.pop();
        assert!(matches!(map.write(), Err(MapError::TileCount { .. })));
    }
}
