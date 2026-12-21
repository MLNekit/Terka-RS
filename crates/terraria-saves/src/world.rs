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

    /// Raw tile-frame-important bitset, least significant bit first.
    #[must_use]
    pub fn tile_frame_important(&self) -> &[u8] {
        &self.tile_frame_important
    }
}

/// Leading metadata fields of the world-header section.
///
/// The rest of the section is kept in [`WorldFile::sections`] and written back
/// unchanged, so fields not modelled here are not lost.
// The flags mirror the save header one to one; grouping them into enums would
// invent states the format does not have.
#[allow(clippy::struct_excessive_bools)]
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
    game_mode: i32,
    moon_type: u8,
    spawn_x: i32,
    spawn_y: i32,
    world_surface: f64,
    rock_layer: f64,
    time: f64,
    day: bool,
    /// Byte offset of the time field inside the header section.
    time_offset: usize,
    dungeon_x: i32,
    dungeon_y: i32,
    crimson: bool,
    hard_mode: bool,
    tree_x: [i32; 3],
    tree_top_variations: Vec<i32>,
    background_styles: [u8; 13],
    raining: bool,
    rain_time: i32,
    max_rain: f32,
    wind_speed: f32,
    sandstorm: bool,
    sandstorm_time_left: i32,
    sandstorm_severity: f32,
    sandstorm_intended_severity: f32,
    unparsed_header_bytes: usize,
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

    /// Difficulty: 0 classic, 1 expert, 2 master, 3 journey.
    #[must_use]
    pub fn game_mode(&self) -> i32 {
        self.game_mode
    }

    /// Moon style byte.
    #[must_use]
    pub fn moon_type(&self) -> u8 {
        self.moon_type
    }

    /// Saved time-of-day counter in Terraria ticks.
    #[must_use]
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Whether the saved world is in the day phase.
    #[must_use]
    pub fn day(&self) -> bool {
        self.day
    }

    /// Tree-top variation style per world area, as saved by the original.
    #[must_use]
    pub fn tree_top_variations(&self) -> &[i32] {
        &self.tree_top_variations
    }

    /// X positions splitting the surface into the four forest tree areas.
    #[must_use]
    pub fn tree_x(&self) -> [i32; 3] {
        self.tree_x
    }

    /// Saved background style index per layer (0..7 surface, 8..12 other).
    #[must_use]
    pub fn background_styles(&self) -> [u8; 13] {
        self.background_styles
    }

    /// Whether rain is falling.
    #[must_use]
    pub fn raining(&self) -> bool {
        self.raining
    }

    /// Ticks left until the rain state changes.
    #[must_use]
    pub fn rain_time(&self) -> i32 {
        self.rain_time
    }

    /// Rain intensity in `0..=1`.
    #[must_use]
    pub fn max_rain(&self) -> f32 {
        self.max_rain
    }

    /// Saved wind speed, positive to the right.
    #[must_use]
    pub fn wind_speed(&self) -> f32 {
        self.wind_speed
    }

    /// Whether a sandstorm is blowing.
    #[must_use]
    pub fn sandstorm(&self) -> bool {
        self.sandstorm
    }

    /// Ticks left until the sandstorm state changes.
    #[must_use]
    pub fn sandstorm_time_left(&self) -> i32 {
        self.sandstorm_time_left
    }

    /// Current sandstorm severity in `0..=1`.
    #[must_use]
    pub fn sandstorm_severity(&self) -> f32 {
        self.sandstorm_severity
    }

    /// Sandstorm severity the world is heading to.
    #[must_use]
    pub fn sandstorm_intended_severity(&self) -> f32 {
        self.sandstorm_intended_severity
    }

    /// Spawn tile X.
    #[must_use]
    pub fn spawn_x(&self) -> i32 {
        self.spawn_x
    }

    /// Spawn tile Y.
    #[must_use]
    pub fn spawn_y(&self) -> i32 {
        self.spawn_y
    }

    /// Surface height used by lighting and spawning.
    #[must_use]
    pub fn world_surface(&self) -> f64 {
        self.world_surface
    }

    /// Start of the rock layer.
    #[must_use]
    pub fn rock_layer(&self) -> f64 {
        self.rock_layer
    }

    /// Dungeon X position.
    #[must_use]
    pub fn dungeon_x(&self) -> i32 {
        self.dungeon_x
    }

    /// Dungeon Y position.
    #[must_use]
    pub fn dungeon_y(&self) -> i32 {
        self.dungeon_y
    }

    /// Whether this is a Crimson world (otherwise Corruption).
    #[must_use]
    pub fn crimson(&self) -> bool {
        self.crimson
    }

    /// Whether hardmode has been started.
    #[must_use]
    pub fn hard_mode(&self) -> bool {
        self.hard_mode
    }

    /// Bytes of the header section not modelled yet (kept verbatim on save).
    #[must_use]
    pub fn unparsed_header_bytes(&self) -> usize {
        self.unparsed_header_bytes
    }
}

/// One item stack stored in a chest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChestItem {
    stack: i16,
    id: i32,
    prefix: u8,
}

impl ChestItem {
    /// Creates a stored item.
    #[must_use]
    pub fn new(id: i32, stack: i16, prefix: u8) -> Self {
        Self { stack, id, prefix }
    }

    /// Stack size.
    #[must_use]
    pub fn stack(&self) -> i16 {
        self.stack
    }

    /// Item type id.
    #[must_use]
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Modifier prefix.
    #[must_use]
    pub fn prefix(&self) -> u8 {
        self.prefix
    }
}

/// A chest and its item slots.
#[derive(Debug, Clone)]
pub struct Chest {
    x: i32,
    y: i32,
    name: String,
    items: Vec<Option<ChestItem>>,
}

impl Chest {
    /// Creates a chest at `(x, y)`.
    #[must_use]
    pub fn new(x: i32, y: i32, name: impl Into<String>, items: Vec<Option<ChestItem>>) -> Self {
        Self {
            x,
            y,
            name: name.into(),
            items,
        }
    }

    /// Mutable item slots.
    pub fn items_mut(&mut self) -> &mut Vec<Option<ChestItem>> {
        &mut self.items
    }

    /// Chest tile X.
    #[must_use]
    pub fn x(&self) -> i32 {
        self.x
    }

    /// Chest tile Y.
    #[must_use]
    pub fn y(&self) -> i32 {
        self.y
    }

    /// Player-given chest name (empty when unnamed).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Item slots; `None` is an empty slot.
    #[must_use]
    pub fn items(&self) -> &[Option<ChestItem>] {
        &self.items
    }
}

/// A sign and its text.
#[derive(Debug, Clone)]
pub struct Sign {
    text: String,
    x: i32,
    y: i32,
}

impl Sign {
    /// Sign text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Sign tile X.
    #[must_use]
    pub fn x(&self) -> i32 {
        self.x
    }

    /// Sign tile Y.
    #[must_use]
    pub fn y(&self) -> i32 {
        self.y
    }
}

/// The final section of a world file.
#[derive(Debug, Clone)]
pub struct Footer {
    signoff1: bool,
    signoff2: String,
    signoff3: i32,
}

impl Footer {
    /// First sign-off field (true in generated worlds).
    #[must_use]
    pub fn signoff1(&self) -> bool {
        self.signoff1
    }

    /// World name stored in the footer.
    #[must_use]
    pub fn signoff2(&self) -> &str {
        &self.signoff2
    }

    /// Numeric sign-off field.
    #[must_use]
    pub fn signoff3(&self) -> i32 {
        self.signoff3
    }
}

/// Town NPC entry stored in the world.
#[derive(Debug, Clone)]
pub struct TownNpc {
    /// NPC type id.
    pub id: i32,
    /// Display name.
    pub name: String,
    /// X position in pixels.
    pub x: f32,
    /// Y position in pixels.
    pub y: f32,
    /// Whether the NPC has no house.
    pub homeless: bool,
    /// Home tile X.
    pub home_x: i32,
    /// Home tile Y.
    pub home_y: i32,
    /// Variant index, when the NPC has one.
    pub variation: Option<i32>,
    /// Whether a homeless NPC should despawn.
    pub homeless_despawn: bool,
    /// Whether the NPC is shimmered.
    pub shimmered: bool,
}

/// Celestial pillar entry stored in the world.
#[derive(Debug, Clone, Copy)]
pub struct Pillar {
    /// NPC type id.
    pub id: i32,
    /// X position in pixels.
    pub x: f32,
    /// Y position in pixels.
    pub y: f32,
}

/// NPCs and pillars stored in the world.
#[derive(Debug, Clone)]
pub struct Npcs {
    /// Ids marked as shimmered.
    pub shimmered_ids: Vec<i32>,
    /// Town NPCs.
    pub town: Vec<TownNpc>,
    /// Celestial pillars.
    pub pillars: Vec<Pillar>,
}

/// Weighted pressure plate position.
#[derive(Debug, Clone, Copy)]
pub struct PressurePlate {
    /// Tile X.
    pub x: i32,
    /// Tile Y.
    pub y: i32,
}

/// A town room registered by the town manager.
#[derive(Debug, Clone, Copy)]
pub struct TownRoom {
    /// NPC type id living there.
    pub npc_id: i32,
    /// Room X.
    pub x: i32,
    /// Room Y.
    pub y: i32,
}

/// Bestiary progress.
#[derive(Debug, Clone)]
pub struct Bestiary {
    /// Kill counts keyed by NPC name.
    pub kills: Vec<(String, i32)>,
    /// NPCs seen.
    pub sightings: Vec<String>,
    /// NPCs talked to.
    pub chats: Vec<String>,
}

/// Journey-mode creative powers.
///
/// These are independent toggles from the save format, not states of one
/// machine, so a bitset or state enum would obscure the data.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default)]
pub struct CreativePowers {
    /// Time is frozen.
    pub freeze_time: bool,
    /// Time-rate multiplier.
    pub modify_time_rate: f32,
    /// Rain is frozen.
    pub freeze_rain: bool,
    /// Wind is frozen.
    pub freeze_wind: bool,
    /// Difficulty slider value.
    pub difficulty_slider: f32,
    /// Biome spread is stopped.
    pub stop_biome_spread: bool,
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

    /// Overrides the saved time of day in the header section.
    ///
    /// The time is an `f64` tick counter followed by a day flag. Returns
    /// `false` (and changes nothing) when the header is too short.
    pub fn set_time(&mut self, time: f64, day: bool) -> bool {
        let offset = self.info.time_offset;
        let Some(section) = self.sections.first_mut() else {
            return false;
        };
        if offset + 9 > section.len() {
            return false;
        }
        section[offset..offset + 8].copy_from_slice(&time.to_le_bytes());
        section[offset + 8] = u8::from(day);
        self.info.time = time;
        self.info.day = day;
        true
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

    /// Parses the chest section.
    pub fn chests(&self) -> Result<Vec<Chest>, SaveError> {
        let section = self.sections.get(2).ok_or(SaveError::MissingSection(2))?;
        parse_chests(section)
    }

    /// Replaces the chest section.
    pub fn set_chests(&mut self, chests: &[Chest]) -> Result<(), SaveError> {
        let count =
            i16::try_from(chests.len()).map_err(|_| SaveError::InvalidCollectionCount(i32::MAX))?;
        let mut w = ByteWriter::new();
        w.i16(count);
        for chest in chests {
            w.i32(chest.x);
            w.i32(chest.y);
            w.string(&chest.name);
            let item_count = i32::try_from(chest.items.len())
                .map_err(|_| SaveError::InvalidCollectionCount(i32::MAX))?;
            w.i32(item_count);
            for item in &chest.items {
                match item {
                    Some(item) => {
                        w.i16(item.stack);
                        w.i32(item.id);
                        w.u8(item.prefix);
                    }
                    None => w.i16(0),
                }
            }
        }
        let section = self
            .sections
            .get_mut(2)
            .ok_or(SaveError::MissingSection(2))?;
        *section = w.into_inner();
        Ok(())
    }

    /// Parses the sign section.
    pub fn signs(&self) -> Result<Vec<Sign>, SaveError> {
        let section = self.sections.get(3).ok_or(SaveError::MissingSection(3))?;
        parse_signs(section)
    }

    /// Parses the footer section.
    pub fn footer(&self) -> Result<Footer, SaveError> {
        let section = self.sections.last().ok_or(SaveError::MissingSection(10))?;
        parse_footer(section)
    }

    /// Parses the NPC and pillar section.
    pub fn npcs(&self) -> Result<Npcs, SaveError> {
        let section = self.sections.get(4).ok_or(SaveError::MissingSection(4))?;
        parse_npcs(section)
    }

    /// Parses weighted-pressure-plate positions.
    pub fn pressure_plates(&self) -> Result<Vec<PressurePlate>, SaveError> {
        let section = self.sections.get(6).ok_or(SaveError::MissingSection(6))?;
        parse_pressure_plates(section)
    }

    /// Parses town-manager rooms.
    pub fn town_rooms(&self) -> Result<Vec<TownRoom>, SaveError> {
        let section = self.sections.get(7).ok_or(SaveError::MissingSection(7))?;
        parse_town_rooms(section)
    }

    /// Parses bestiary progress.
    pub fn bestiary(&self) -> Result<Bestiary, SaveError> {
        let section = self.sections.get(8).ok_or(SaveError::MissingSection(8))?;
        parse_bestiary(section)
    }

    /// Parses journey-mode creative powers.
    pub fn creative_powers(&self) -> Result<CreativePowers, SaveError> {
        let section = self.sections.get(9).ok_or(SaveError::MissingSection(9))?;
        parse_creative_powers(section)
    }
}

// The function follows the serialized field order in one place, which is
// easier to audit against the format than a chain of helper calls.
#[allow(clippy::too_many_lines)]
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
    // Field order for save version 329, established from the generated world
    // and public format documentation. Fields not needed by the game model are
    // consumed and left in the raw section for lossless writing.
    let game_mode = r.i32()?;
    skip_bools(&mut r, 9)?; // drunk, getGood, tenth, dontStarve, bees, remix, noTraps, zenith, skyblock
    r.take(8)?; // creation time
    r.take(8)?; // last played
    let moon_type = r.u8()?;
    let tree_x = [r.i32()?, r.i32()?, r.i32()?];
    for _ in 0..4 {
        r.i32()?; // tree style
    }
    for _ in 0..3 {
        r.i32()?; // cave back X
    }
    for _ in 0..4 {
        r.i32()?; // cave back style
    }
    for _ in 0..3 {
        r.i32()?; // ice, jungle, hell back style
    }
    let spawn_x = r.i32()?;
    let spawn_y = r.i32()?;
    let world_surface = r.f64()?;
    let rock_layer = r.f64()?;
    let time_offset = r.position();
    let time = r.f64()?;
    let day = r.bool()?;
    r.i32()?; // temporary moon phase
    r.bool()?; // temporary blood moon
    r.bool()?; // temporary eclipse
    let dungeon_x = r.i32()?;
    let dungeon_y = r.i32()?;
    let crimson = r.bool()?;
    skip_bools(&mut r, 20)?; // downed bosses and saved NPCs through spawnMeteor
    r.u8()?; // shadow orb count
    r.i32()?; // altar count
    let hard_mode = r.bool()?;
    r.bool()?; // after party of doom
    r.i32()?; // invasion delay
    r.i32()?; // invasion size
    r.i32()?; // invasion type
    r.f64()?; // invasion X
    r.f64()?; // slime rain time
    r.u8()?; // sundial cooldown
    let raining = r.bool()?;
    let rain_time = r.i32()?;
    let max_rain = r.f32()?;
    for _ in 0..3 {
        r.i32()?; // ore tiers
    }
    let mut background_styles = [0u8; 13];
    for style in &mut background_styles[..8] {
        *style = r.u8()?; // background styles 0..7
    }
    r.i32()?; // cloud background active
    r.i16()?; // cloud count
    let wind_speed = r.f32()?;
    skip_string_list(&mut r)?; // angler players who finished today
    r.bool()?; // saved angler
    r.i32()?; // angler quest
    r.bool()?; // saved stylist
    r.bool()?; // saved tax collector
    r.bool()?; // saved golfer
    r.i32()?; // invasion size start
    r.i32()?; // cultist delay
    skip_i16_i32_list(&mut r)?; // kill count
    skip_i16_u16_list(&mut r)?; // claimable banners
    r.bool()?; // fast forward to dawn
    skip_bools(&mut r, 18)?; // downed bosses, towers, lunar apocalypse
    skip_bools(&mut r, 2)?; // party manual, party genuine
    r.i32()?; // party cooldown
    skip_i32_list(&mut r)?; // party NPCs
    let sandstorm = r.bool()?;
    let sandstorm_time_left = r.i32()?;
    let sandstorm_severity = r.f32()?;
    let sandstorm_intended_severity = r.f32()?;
    r.bool()?; // saved bartender
    skip_bools(&mut r, 3)?; // DD2 invasions
    for style in &mut background_styles[8..] {
        *style = r.u8()?; // background styles 8..12
    }
    r.bool()?; // combat book used
    r.i32()?; // lantern night cooldown
    skip_bools(&mut r, 3)?; // lantern night genuine, manual, next
    let variation_count = checked_count(r.i32()?, 4, r.remaining())?;
    let mut tree_top_variations = Vec::with_capacity(variation_count);
    for _ in 0..variation_count {
        tree_top_variations.push(r.i32()?);
    }
    r.bool()?; // force Halloween today
    r.bool()?; // force Christmas today
    for _ in 0..4 {
        r.i32()?; // saved ore tiers
    }
    skip_bools(&mut r, 5)?; // bought cat/dog/bunny, Empress, Queen Slime
    r.bool()?; // Deerclops
    skip_bools(&mut r, 19)?; // NPC unlocks through fast-forward to dusk
    r.u8()?; // moondial cooldown
    skip_bools(&mut r, 2)?; // force Halloween/Christmas forever
    r.bool()?; // vampire seed
    r.bool()?; // infected seed
    r.i32()?; // meteor shower count
    r.i32()?; // coin rain
    r.bool()?; // team-based spawns
    let team_spawns = r.u8()?;
    let team_spawn_bytes = usize::from(team_spawns)
        .checked_mul(4)
        .ok_or(SaveError::InvalidCollectionCount(i32::from(team_spawns)))?;
    if team_spawn_bytes > r.remaining() {
        return Err(SaveError::InvalidCollectionCount(i32::from(team_spawns)));
    }
    for _ in 0..team_spawns {
        r.i16()?;
        r.i16()?;
    }
    skip_bools(&mut r, 4)?; // dual dungeons, more/no lightning, no spiders
    r.string()?; // world manifest data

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
        game_mode,
        moon_type,
        spawn_x,
        spawn_y,
        world_surface,
        rock_layer,
        time,
        day,
        time_offset,
        dungeon_x,
        dungeon_y,
        crimson,
        hard_mode,
        tree_x,
        tree_top_variations,
        background_styles,
        raining,
        rain_time,
        max_rain,
        wind_speed,
        sandstorm,
        sandstorm_time_left,
        sandstorm_severity,
        sandstorm_intended_severity,
        unparsed_header_bytes: r.remaining(),
    })
}

fn skip_bools(r: &mut ByteReader<'_>, count: usize) -> Result<(), SaveError> {
    for _ in 0..count {
        r.bool()?;
    }
    Ok(())
}

fn checked_count(count: i32, min_bytes: usize, remaining: usize) -> Result<usize, SaveError> {
    if count < 0 {
        return Err(SaveError::InvalidCollectionCount(count));
    }
    let count = count as usize;
    if count.saturating_mul(min_bytes) > remaining {
        return Err(SaveError::InvalidCollectionCount(count as i32));
    }
    Ok(count)
}

fn skip_i32_list(r: &mut ByteReader<'_>) -> Result<(), SaveError> {
    let count = checked_count(r.i32()?, 4, r.remaining())?;
    for _ in 0..count {
        r.i32()?;
    }
    Ok(())
}

fn skip_i16_i32_list(r: &mut ByteReader<'_>) -> Result<(), SaveError> {
    let count = checked_count(i32::from(r.i16()?), 4, r.remaining())?;
    for _ in 0..count {
        r.i32()?;
    }
    Ok(())
}

fn skip_i16_u16_list(r: &mut ByteReader<'_>) -> Result<(), SaveError> {
    let count = checked_count(i32::from(r.i16()?), 2, r.remaining())?;
    for _ in 0..count {
        r.u16()?;
    }
    Ok(())
}

fn skip_string_list(r: &mut ByteReader<'_>) -> Result<(), SaveError> {
    let count = checked_count(r.i32()?, 1, r.remaining())?;
    for _ in 0..count {
        r.string()?;
    }
    Ok(())
}

fn ensure_section_end(r: &ByteReader<'_>, section: usize) -> Result<(), SaveError> {
    if r.remaining() != 0 {
        return Err(SaveError::TrailingSectionData {
            section,
            bytes: r.remaining(),
        });
    }
    Ok(())
}

fn parse_chests(section: &[u8]) -> Result<Vec<Chest>, SaveError> {
    let mut r = ByteReader::new(section);
    let total = checked_count(i32::from(r.i16()?), 1, r.remaining())?;
    let mut chests = Vec::with_capacity(total);
    for _ in 0..total {
        let x = r.i32()?;
        let y = r.i32()?;
        let name = r.string()?;
        let max_items = checked_count(r.i32()?, 2, r.remaining())?;
        let mut items = Vec::with_capacity(max_items);
        for _ in 0..max_items {
            let stack = r.i16()?;
            if stack == 0 {
                items.push(None);
            } else {
                items.push(Some(ChestItem {
                    stack,
                    id: r.i32()?,
                    prefix: r.u8()?,
                }));
            }
        }
        chests.push(Chest { x, y, name, items });
    }
    ensure_section_end(&r, 2)?;
    Ok(chests)
}

fn parse_signs(section: &[u8]) -> Result<Vec<Sign>, SaveError> {
    let mut r = ByteReader::new(section);
    let count = checked_count(i32::from(r.i16()?), 1, r.remaining())?;
    let mut signs = Vec::with_capacity(count);
    for _ in 0..count {
        signs.push(Sign {
            text: r.string()?,
            x: r.i32()?,
            y: r.i32()?,
        });
    }
    ensure_section_end(&r, 3)?;
    Ok(signs)
}

fn parse_footer(section: &[u8]) -> Result<Footer, SaveError> {
    let mut r = ByteReader::new(section);
    let footer = Footer {
        signoff1: r.bool()?,
        signoff2: r.string()?,
        signoff3: r.i32()?,
    };
    ensure_section_end(&r, 10)?;
    Ok(footer)
}

fn parse_npcs(section: &[u8]) -> Result<Npcs, SaveError> {
    let mut r = ByteReader::new(section);
    let shimmered_count = checked_count(r.i32()?, 4, r.remaining())?;
    let mut shimmered_ids = Vec::with_capacity(shimmered_count);
    for _ in 0..shimmered_count {
        shimmered_ids.push(r.i32()?);
    }

    let mut town = Vec::new();
    while r.bool()? {
        let id = r.i32()?;
        let name = r.string()?;
        let x = r.f32()?;
        let y = r.f32()?;
        let homeless = r.bool()?;
        let home_x = r.i32()?;
        let home_y = r.i32()?;
        let variation_flag = r.u8()?;
        let variation = if variation_flag & 1 != 0 {
            Some(r.i32()?)
        } else {
            None
        };
        let homeless_despawn = r.bool()?;
        town.push(TownNpc {
            id,
            name,
            x,
            y,
            homeless,
            home_x,
            home_y,
            variation,
            homeless_despawn,
            shimmered: shimmered_ids.contains(&id),
        });
    }

    let mut pillars = Vec::new();
    while r.bool()? {
        pillars.push(Pillar {
            id: r.i32()?,
            x: r.f32()?,
            y: r.f32()?,
        });
    }
    ensure_section_end(&r, 4)?;
    Ok(Npcs {
        shimmered_ids,
        town,
        pillars,
    })
}

fn parse_pressure_plates(section: &[u8]) -> Result<Vec<PressurePlate>, SaveError> {
    let mut r = ByteReader::new(section);
    let count = checked_count(r.i32()?, 8, r.remaining())?;
    let mut plates = Vec::with_capacity(count);
    for _ in 0..count {
        plates.push(PressurePlate {
            x: r.i32()?,
            y: r.i32()?,
        });
    }
    ensure_section_end(&r, 6)?;
    Ok(plates)
}

fn parse_town_rooms(section: &[u8]) -> Result<Vec<TownRoom>, SaveError> {
    let mut r = ByteReader::new(section);
    let count = checked_count(r.i32()?, 12, r.remaining())?;
    let mut rooms = Vec::with_capacity(count);
    for _ in 0..count {
        rooms.push(TownRoom {
            npc_id: r.i32()?,
            x: r.i32()?,
            y: r.i32()?,
        });
    }
    ensure_section_end(&r, 7)?;
    Ok(rooms)
}

fn parse_bestiary(section: &[u8]) -> Result<Bestiary, SaveError> {
    let mut r = ByteReader::new(section);
    let kill_count = checked_count(r.i32()?, 5, r.remaining())?;
    let mut kills = Vec::with_capacity(kill_count);
    for _ in 0..kill_count {
        kills.push((r.string()?, r.i32()?));
    }
    let sight_count = checked_count(r.i32()?, 1, r.remaining())?;
    let mut sightings = Vec::with_capacity(sight_count);
    for _ in 0..sight_count {
        sightings.push(r.string()?);
    }
    let chat_count = checked_count(r.i32()?, 1, r.remaining())?;
    let mut chats = Vec::with_capacity(chat_count);
    for _ in 0..chat_count {
        chats.push(r.string()?);
    }
    ensure_section_end(&r, 8)?;
    Ok(Bestiary {
        kills,
        sightings,
        chats,
    })
}

fn parse_creative_powers(section: &[u8]) -> Result<CreativePowers, SaveError> {
    let mut r = ByteReader::new(section);
    let mut powers = CreativePowers::default();
    while r.bool()? {
        match r.u16()? {
            0 => powers.freeze_time = r.bool()?,
            8 => powers.modify_time_rate = r.f32()?,
            9 => powers.freeze_rain = r.bool()?,
            10 => powers.freeze_wind = r.bool()?,
            12 => powers.difficulty_slider = r.f32()?,
            13 => powers.stop_biome_spread = r.bool()?,
            other => return Err(SaveError::UnsupportedCreativePower(other)),
        }
    }
    ensure_section_end(&r, 9)?;
    Ok(powers)
}
