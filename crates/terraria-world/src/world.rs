//! Chunked tile storage.
//!
//! Tiles live in fixed square chunks so that edits and future lighting or
//! liquid passes touch a small contiguous region instead of the whole world.
//! Within a chunk, tiles are row-major.

use std::collections::HashMap;

use terraria_core::Tile;

use crate::chest::Chest;

/// Side length of one chunk in tiles.
pub const CHUNK_SIZE: usize = 64;
const CHUNK_AREA: usize = CHUNK_SIZE * CHUNK_SIZE;
/// Upper bound on a world's tile count.
const MAX_TILES: usize = 32_000_000;

/// Anything that can go wrong while creating a world.
#[derive(Debug, thiserror::Error)]
pub enum WorldError {
    /// Width or height is zero.
    #[error("invalid world dimensions {width}x{height}")]
    InvalidDimensions {
        /// Width in tiles.
        width: usize,
        /// Height in tiles.
        height: usize,
    },
    /// The world would exceed the tile safety limit.
    #[error("world of {0} tiles exceeds the safety limit")]
    TooManyTiles(usize),
}

#[derive(Debug, Clone)]
struct Chunk {
    tiles: Box<[Tile]>,
}

impl Chunk {
    fn new() -> Self {
        Self {
            tiles: vec![Tile::default(); CHUNK_AREA].into_boxed_slice(),
        }
    }
}

/// A rectangular world of tiles stored in chunks.
#[derive(Debug, Clone)]
pub struct World {
    width: usize,
    height: usize,
    chunks_x: usize,
    chunks_y: usize,
    chunks: Vec<Chunk>,
    chests: HashMap<(usize, usize), Chest>,
}

impl World {
    /// Creates an empty world.
    pub fn new(width: usize, height: usize) -> Result<Self, WorldError> {
        if width == 0 || height == 0 {
            return Err(WorldError::InvalidDimensions { width, height });
        }
        let total = width
            .checked_mul(height)
            .ok_or(WorldError::TooManyTiles(usize::MAX))?;
        if total > MAX_TILES {
            return Err(WorldError::TooManyTiles(total));
        }
        let chunks_x = width.div_ceil(CHUNK_SIZE);
        let chunks_y = height.div_ceil(CHUNK_SIZE);
        let chunk_count = chunks_x
            .checked_mul(chunks_y)
            .ok_or(WorldError::TooManyTiles(total))?;
        let chunks = (0..chunk_count).map(|_| Chunk::new()).collect();
        Ok(Self {
            width,
            height,
            chunks_x,
            chunks_y,
            chunks,
            chests: HashMap::new(),
        })
    }

    /// Width in tiles.
    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height in tiles.
    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }

    /// Number of chunks along X.
    #[must_use]
    pub fn chunks_x(&self) -> usize {
        self.chunks_x
    }

    /// Number of chunks along Y.
    #[must_use]
    pub fn chunks_y(&self) -> usize {
        self.chunks_y
    }

    /// Total number of chunks.
    #[must_use]
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Tile at `(x, y)`, or `None` outside the world.
    #[must_use]
    pub fn tile(&self, x: usize, y: usize) -> Option<&Tile> {
        let (chunk, local) = self.locate(x, y)?;
        self.chunks.get(chunk)?.tiles.get(local)
    }

    /// Mutable tile at `(x, y)`, or `None` outside the world.
    pub fn tile_mut(&mut self, x: usize, y: usize) -> Option<&mut Tile> {
        let (chunk, local) = self.locate(x, y)?;
        self.chunks.get_mut(chunk)?.tiles.get_mut(local)
    }

    /// Writes a tile, returning `false` when the position is outside.
    pub fn set_tile(&mut self, x: usize, y: usize, tile: Tile) -> bool {
        let Some(slot) = self.tile_mut(x, y) else {
            return false;
        };
        *slot = tile;
        true
    }

    /// Vertical run of active tiles with the same block id through `(x, y)`.
    ///
    /// Returns the inclusive `(top, bottom)` rows, or `None` when the tile is
    /// empty or outside the world. Multi-tiles such as doors occupy such runs.
    #[must_use]
    pub fn vertical_run(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let block = {
            let tile = self.tile(x, y)?;
            if !tile.is_active() {
                return None;
            }
            tile.block
        };
        let same = |row: usize| {
            self.tile(x, row)
                .is_some_and(|tile| tile.is_active() && tile.block == block)
        };
        let mut top = y;
        while top > 0 && same(top - 1) {
            top -= 1;
        }
        let mut bottom = y;
        while same(bottom + 1) {
            bottom += 1;
        }
        Some((top, bottom))
    }

    /// Chest at `(x, y)`, if any.
    #[must_use]
    pub fn chest(&self, x: usize, y: usize) -> Option<&Chest> {
        self.chests.get(&(x, y))
    }

    /// Mutable chest at `(x, y)`, if any.
    pub fn chest_mut(&mut self, x: usize, y: usize) -> Option<&mut Chest> {
        self.chests.get_mut(&(x, y))
    }

    /// Attaches a chest to a tile. Returns `false` outside the world.
    pub fn set_chest(&mut self, x: usize, y: usize, chest: Chest) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.chests.insert((x, y), chest);
        true
    }

    /// Detaches and returns the chest at `(x, y)`.
    pub fn remove_chest(&mut self, x: usize, y: usize) -> Option<Chest> {
        self.chests.remove(&(x, y))
    }

    /// Every chest with its tile position.
    pub fn chests(&self) -> impl Iterator<Item = ((usize, usize), &Chest)> {
        self.chests
            .iter()
            .map(|(&position, chest)| (position, chest))
    }

    /// Number of chests attached to the world.
    #[must_use]
    pub fn chest_count(&self) -> usize {
        self.chests.len()
    }

    fn locate(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let chunk_x = x / CHUNK_SIZE;
        let chunk_y = y / CHUNK_SIZE;
        let local_x = x % CHUNK_SIZE;
        let local_y = y % CHUNK_SIZE;
        let chunk = chunk_y * self.chunks_x + chunk_x;
        Some((chunk, local_y * CHUNK_SIZE + local_x))
    }
}
