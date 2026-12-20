//! Terraria `.wld` world files.
//!
//! Version 329 (Terraria 1.4.6.2) starts with a file-format header:
//! `i32` version, `relogic`, `u8` file type, `u32` revision, `u64` favorite,
//! `u16` section count, one `u32` offset per section, `i16` tile-frame-important
//! count and its bitset. The sections follow contiguously. The first section is
//! the world metadata; this crate parses its leading fields and preserves the
//! rest verbatim.
//!
//! Format knowledge was reconstructed from generated world files and public
//! XNA/Terraria format documentation; no original game source was used.

use crate::error::SaveError;
use crate::reader::ByteReader;
use crate::tile::TileGrid;
use crate::writer::ByteWriter;

const MAGIC: &[u8; 7] = b"relogic";
const WORLD_FILE_TYPE: u8 = 2;
/// First version this parser understands.
pub const SUPPORTED_VERSION: i32 = 329;
const MAX_SECTIONS: u16 = 64;
const MAX_WORLD_TILES: i32 = 100_000;

/// The fixed header that precedes the section table.
#[derive(Debug, Clone)]
pub struct FileFormatHeader {
    version: i32,
    file_type: u8,
    revision: u32,
    favorite: u64,
    section_pointers: Vec<u32>,
    tile_frame_important_count: i16,
    tile_frame_important: Vec<u8>,
}

impl FileFormatHeader {
    /// Save version (329 for Terraria 1.4.6.2).
    #[must_use]
    pub fn version(&self) -> i32 {
        self.version
    }

    /// Save file type (2 for a world).
    #[must_use]
    pub fn file_type(&self) -> u8 {
        self.file_type
    }

    /// Number of times the world was saved.
    #[must_use]
    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// Whether the world is marked as a favorite.
    #[must_use]
    pub fn is_favorite(&self) -> bool {
        self.favorite != 0
    }

    /// Absolute offsets of the sections, ascending.
    #[must_use]
    pub fn section_pointers(&self) -> &[u32] {
        &self.section_pointers
    }

    /// Number of tile types in the frame-important bitset.
    #[must_use]
    pub fn tile_frame_important_count(&self) -> i16 {
        self.tile_frame_important_count
    }

    /// Whether a tile type stores framing data.
    #[must_use]
    pub fn is_tile_frame_important(&self, tile_type: usize) -> bool {
        self.tile_frame_important
            .get(tile_type / 8)
            .is_some_and(|byte| byte & (1 << (tile_type % 8)) != 0)
    }
}

/// Leading metadata fields of the world-header section.
///
/// The rest of the section is kept in [`WorldFile::sections`] and written back
/// unchanged, so fields not modelled here are not lost.
#[derive(Debug, Clone)]
pub struct WorldInfo {
    name: String,
    seed: String,
    generator_version: u64,
    guid: [u8; 16],
    id: i32,
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    max_tiles_y: i32,
    max_tiles_x: i32,
}

impl WorldInfo {
    /// World name shown in menus.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Seed text used to generate the world.
    #[must_use]
    pub fn seed(&self) -> &str {
        &self.seed
    }

    /// World-generator version stamp.
    #[must_use]
    pub fn generator_version(&self) -> u64 {
        self.generator_version
    }

    /// Unique world GUID bytes.
    #[must_use]
    pub fn guid(&self) -> [u8; 16] {
        self.guid
    }

    /// Numeric world id.
    #[must_use]
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Left edge in tiles.
    #[must_use]
    pub fn left(&self) -> i32 {
        self.left
    }

    /// Right edge in tiles.
    #[must_use]
    pub fn right(&self) -> i32 {
        self.right
    }

    /// Top edge in tiles.
    #[must_use]
    pub fn top(&self) -> i32 {
        self.top
    }

    /// Bottom edge in tiles.
    #[must_use]
    pub fn bottom(&self) -> i32 {
        self.bottom
    }

    /// World width in tiles.
    #[must_use]
    pub fn max_tiles_x(&self) -> i32 {
        self.max_tiles_x
    }

    /// World height in tiles.
    #[must_use]
    pub fn max_tiles_y(&self) -> i32 {
        self.max_tiles_y
    }
}

/// A parsed world file with every section preserved.
#[derive(Debug, Clone)]
pub struct WorldFile {
    format_header: FileFormatHeader,
    info: WorldInfo,
    sections: Vec<Vec<u8>>,
}

impl WorldFile {
    /// Parses a `.wld` file.
    pub fn parse(data: &[u8]) -> Result<Self, SaveError> {
        let mut r = ByteReader::new(data);
        let version = r.i32()?;
        if version != SUPPORTED_VERSION {
            return Err(SaveError::UnsupportedVersion(version));
        }
        let magic = r.array::<7>()?;
        if &magic != MAGIC {
            return Err(SaveError::BadMagic(magic));
        }
        let file_type = r.u8()?;
        if file_type != WORLD_FILE_TYPE {
            return Err(SaveError::BadFileType(file_type));
        }
        let revision = r.u32()?;
        let favorite = r.u64()?;
        let section_count = r.u16()?;
        if section_count == 0 || section_count > MAX_SECTIONS {
            return Err(SaveError::InvalidSectionCount(section_count));
        }
        let mut section_pointers = Vec::with_capacity(usize::from(section_count));
        for _ in 0..section_count {
            section_pointers.push(r.u32()?);
        }
        let tile_frame_important_count = r.i16()?;
        if tile_frame_important_count < 0 {
            return Err(SaveError::InvalidTileFrameCount(tile_frame_important_count));
        }
        let bitset_len = (tile_frame_important_count as usize).div_ceil(8);
        let tile_frame_important = r.take(bitset_len)?.to_vec();

        let header_end = r.position();
        let first = section_pointers.first().copied().unwrap_or(0);
        if usize::try_from(first).unwrap_or(usize::MAX) != header_end {
            return Err(SaveError::InvalidPointers(
                "first section does not start at the end of the header",
            ));
        }
        let mut previous = 0u32;
        for (index, pointer) in section_pointers.iter().enumerate() {
            if index > 0 && *pointer <= previous {
                return Err(SaveError::InvalidPointers("pointers are not ascending"));
            }
            if usize::try_from(*pointer).unwrap_or(usize::MAX) > data.len() {
                return Err(SaveError::InvalidPointers(
                    "pointer is past the end of the file",
                ));
            }
            previous = *pointer;
        }

        let mut sections = Vec::with_capacity(usize::from(section_count));
        for (index, start) in section_pointers.iter().enumerate() {
            let start = usize::try_from(*start).unwrap_or(usize::MAX);
            let end = section_pointers.get(index + 1).map_or(data.len(), |next| {
                usize::try_from(*next).unwrap_or(usize::MAX)
            });
            let section = data
                .get(start..end)
                .ok_or(SaveError::InvalidPointers("section range is invalid"))?;
            sections.push(section.to_vec());
        }

        let info = parse_world_info(&sections[0])?;
        let format_header = FileFormatHeader {
            version,
            file_type,
            revision,
            favorite,
            section_pointers,
            tile_frame_important_count,
            tile_frame_important,
        };
        Ok(Self {
            format_header,
            info,
            sections,
        })
    }

    /// Serializes the file, recomputing section pointers from the current
    /// sections.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let section_count =
            u16::try_from(self.sections.len()).map_err(|_| SaveError::FileTooLarge)?;
        let bitset_len = self.format_header.tile_frame_important.len();
        let header_len =
            4 + MAGIC.len() + 1 + 4 + 8 + 2 + usize::from(section_count) * 4 + 2 + bitset_len;
        let mut pointers = Vec::with_capacity(self.sections.len());
        let mut offset = header_len;
        for section in &self.sections {
            let pointer = u32::try_from(offset).map_err(|_| SaveError::FileTooLarge)?;
            pointers.push(pointer);
            offset = offset
                .checked_add(section.len())
                .ok_or(SaveError::FileTooLarge)?;
        }
        u32::try_from(offset).map_err(|_| SaveError::FileTooLarge)?;

        let mut w = ByteWriter::new();
        w.i32(self.format_header.version);
        w.bytes(MAGIC);
        w.u8(self.format_header.file_type);
        w.u32(self.format_header.revision);
        w.u64(self.format_header.favorite);
        w.u16(section_count);
        for pointer in pointers {
            w.u32(pointer);
        }
        w.i16(self.format_header.tile_frame_important_count);
        w.bytes(&self.format_header.tile_frame_important);
        for section in &self.sections {
            w.bytes(section);
        }
        Ok(w.into_inner())
    }

    /// Fixed file-format header.
    #[must_use]
    pub fn format_header(&self) -> &FileFormatHeader {
        &self.format_header
    }

    /// Leading world metadata.
    #[must_use]
    pub fn info(&self) -> &WorldInfo {
        &self.info
    }

    /// Raw section payloads in file order.
    #[must_use]
    pub fn sections(&self) -> &[Vec<u8>] {
        &self.sections
    }

    /// Decodes the tile section into a complete grid.
    pub fn tiles(&self) -> Result<TileGrid, SaveError> {
        let section = self.sections.get(1).ok_or(SaveError::MissingSection(1))?;
        self.decode_tiles(section)
    }

    /// Decodes tile bytes using this world's dimensions and frame table.
    pub fn decode_tiles(&self, section: &[u8]) -> Result<TileGrid, SaveError> {
        TileGrid::decode(
            section,
            self.info.max_tiles_x,
            self.info.max_tiles_y,
            &self.format_header.tile_frame_important,
        )
    }

    /// Encodes a tile grid using this world's frame-important table.
    #[must_use]
    pub fn encode_tiles(&self, tiles: &TileGrid) -> Vec<u8> {
        tiles.to_bytes(&self.format_header.tile_frame_important)
    }

    /// Replaces the tile section with an encoded grid.
    pub fn set_tiles(&mut self, tiles: &TileGrid) -> Result<(), SaveError> {
        let expected_width = usize::try_from(self.info.max_tiles_x).unwrap_or(0);
        let expected_height = usize::try_from(self.info.max_tiles_y).unwrap_or(0);
        if tiles.width() != expected_width || tiles.height() != expected_height {
            return Err(SaveError::TileGridSizeMismatch {
                actual_width: tiles.width(),
                actual_height: tiles.height(),
                expected_width,
                expected_height,
            });
        }
        let encoded = self.encode_tiles(tiles);
        let section = self
            .sections
            .get_mut(1)
            .ok_or(SaveError::MissingSection(1))?;
        *section = encoded;
        Ok(())
    }
}

fn parse_world_info(section: &[u8]) -> Result<WorldInfo, SaveError> {
    let mut r = ByteReader::new(section);
    let name = r.string()?;
    let seed = r.string()?;
    let generator_version = r.u64()?;
    let guid = r.array::<16>()?;
    let id = r.i32()?;
    let left = r.i32()?;
    let right = r.i32()?;
    let top = r.i32()?;
    let bottom = r.i32()?;
    let max_tiles_y = r.i32()?;
    let max_tiles_x = r.i32()?;
    if !(1..=MAX_WORLD_TILES).contains(&max_tiles_x)
        || !(1..=MAX_WORLD_TILES).contains(&max_tiles_y)
    {
        return Err(SaveError::InvalidDimensions {
            width: max_tiles_x,
            height: max_tiles_y,
        });
    }
    Ok(WorldInfo {
        name,
        seed,
        generator_version,
        guid,
        id,
        left,
        right,
        top,
        bottom,
        max_tiles_y,
        max_tiles_x,
    })
}
