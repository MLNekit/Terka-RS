//! Encoding the server world into network messages.
//!
//! The snapshot is one World Info frame followed by Tile Section frames in
//! row-major order. Sections use the same dimensions as Terraria's message 10
//! and carry chest positions with empty inventories: chest contents travel
//! separately.

use terraria_core::Tile;
use terraria_net::frame::Frame;
use terraria_net::tile_frames::{TileFrames, TileFramesError};
use terraria_net::tile_section::{SectionChest, SectionTile, TileSection, TileSectionError};
use terraria_net::world_info::{WorldInfo, WorldInfoError};
use terraria_world::world::World;

/// Tiles per section column.
pub const SECTION_WIDTH: usize = 200;
/// Tiles per section row.
pub const SECTION_HEIGHT: usize = 150;

/// Failures while encoding a world snapshot.
#[derive(Debug, thiserror::Error)]
pub enum WorldSyncError {
    /// A tile section could not be encoded.
    #[error(transparent)]
    TileSection(#[from] TileSectionError),
    /// World info could not be encoded.
    #[error(transparent)]
    WorldInfo(#[from] WorldInfoError),
    /// The frame-important bitset could not be encoded.
    #[error(transparent)]
    TileFrames(#[from] TileFramesError),
}

/// Encodes `world` as World Info plus Tile Sections.
///
/// `frame_important` is the block bitset used to encode frame coordinates.
pub fn world_frames(
    world: &World,
    info: &WorldInfo,
    frame_important: &[u8],
) -> Result<Vec<Frame>, WorldSyncError> {
    let mut frames = vec![info.to_frame()?];
    for start_y in (0..world.height()).step_by(SECTION_HEIGHT) {
        for start_x in (0..world.width()).step_by(SECTION_WIDTH) {
            let width = SECTION_WIDTH.min(world.width() - start_x);
            let height = SECTION_HEIGHT.min(world.height() - start_y);
            frames.push(section_frame(
                world,
                start_x,
                start_y,
                width,
                height,
                frame_important,
            )?);
        }
    }
    Ok(frames)
}

/// Encodes just the frame-important bitset, if it is not empty.
pub fn frames_message(frame_important: &[u8]) -> Result<Option<Frame>, WorldSyncError> {
    if frame_important.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        TileFrames {
            tiles: frame_important.to_vec(),
        }
        .to_frame()?,
    ))
}

/// Number of tile sections [`world_frames`] produces for `world`.
#[must_use]
pub fn section_count(world: &World) -> usize {
    world.width().div_ceil(SECTION_WIDTH) * world.height().div_ceil(SECTION_HEIGHT)
}

fn section_frame(
    world: &World,
    start_x: usize,
    start_y: usize,
    width: usize,
    height: usize,
    frame_important: &[u8],
) -> Result<Frame, WorldSyncError> {
    let mut tiles = Vec::with_capacity(width * height);
    for y in start_y..start_y + height {
        for x in start_x..start_x + width {
            let tile = world.tile(x, y).copied().unwrap_or_default();
            tiles.push(section_tile(&tile));
        }
    }
    let mut chests = Vec::new();
    for ((x, y), chest) in world.chests() {
        if x < start_x || x >= start_x + width || y < start_y || y >= start_y + height {
            continue;
        }
        let (Ok(x), Ok(y)) = (i16::try_from(x), i16::try_from(y)) else {
            continue;
        };
        let id = i16::try_from(chests.len()).unwrap_or(0);
        chests.push(SectionChest {
            id,
            x,
            y,
            name: chest.name().to_string(),
        });
    }
    let mut section = TileSection::new(
        start_x as i32,
        start_y as i32,
        width as i16,
        height as i16,
        tiles,
        frame_important,
    )?;
    section.chests = chests;
    section.rebuild()?;
    Ok(section.to_frame()?)
}

/// Network view of a world tile.
///
/// Wire, slope, actuator and half-block bits live in the save format's packed
/// flag word and are not mapped to the protocol fields yet.
fn section_tile(tile: &Tile) -> SectionTile {
    SectionTile {
        active: tile.is_active(),
        block: tile.block,
        wall: tile.wall,
        frame_x: tile.frame_x,
        frame_y: tile.frame_y,
        liquid: tile.liquid,
        liquid_kind: tile.liquid_kind,
        block_color: tile.block_paint,
        wall_color: tile.wall_paint,
        wires: 0,
        slope: 0,
        half_block: false,
        actuator: false,
        inactive: false,
    }
}
