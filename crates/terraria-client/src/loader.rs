//! Bridge from the save-file layer into the game world model.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use terraria_core::LiquidKind;
use terraria_entities::collision::TileRegistry;
use terraria_saves::SaveError;
use terraria_saves::world::{WorldFile, WorldInfo};
use terraria_world::lighting::Lighting;
use terraria_world::world::{World, WorldError};

/// Anything that can go wrong while loading a saved world.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The file could not be read.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Underlying error.
        source: io::Error,
    },
    /// The save file is malformed.
    #[error(transparent)]
    Save(#[from] SaveError),
    /// The world model rejected the dimensions.
    #[error(transparent)]
    World(#[from] WorldError),
}

/// A world loaded from disk into the game model.
#[derive(Debug)]
pub struct LoadedWorld {
    /// Chunked tile storage.
    pub world: World,
    /// Metadata from the save header.
    pub info: WorldInfo,
    /// Collision properties derived from the save header.
    pub tile_registry: TileRegistry,
    /// Computed tile lighting.
    pub lighting: Lighting,
}

/// Reads a `.wld` file and copies its tiles into a [`World`].
pub fn load(path: &Path) -> Result<LoadedWorld, LoadError> {
    let bytes = fs::read(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let file = WorldFile::parse(&bytes)?;
    let info = file.info().clone();
    let tile_registry =
        TileRegistry::heuristic_from_frame_important(file.format_header().tile_frame_important());
    let grid = file.tiles()?;
    let mut world = World::new(grid.width(), grid.height())?;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if let Some(tile) = grid.tile(x, y) {
                world.set_tile(x, y, *tile);
            }
        }
    }
    let lighting = Lighting::compute(
        &world,
        |tile| tile_registry.properties(tile.block).solid,
        |tile| {
            if tile.block == 4 {
                Some([255, 180, 80])
            } else if tile.liquid > 0 && tile.liquid_kind == LiquidKind::Lava {
                Some([255, 80, 20])
            } else {
                None
            }
        },
    );
    Ok(LoadedWorld {
        world,
        info,
        tile_registry,
        lighting,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_a_real_world_when_available() {
        let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
            eprintln!("skipping loads_a_real_world_when_available: TERRARIA_WORLD not set");
            return;
        };
        let loaded = load(Path::new(&path)).unwrap();
        assert_eq!(loaded.world.width(), 4200);
        assert_eq!(loaded.world.height(), 1200);
        assert_eq!(loaded.info.name(), "RustTest");
        let spawn_x = loaded.info.spawn_x() as usize;
        let spawn_y = loaded.info.spawn_y() as usize;
        assert!(loaded.world.tile(spawn_x, spawn_y).is_some());
        assert!(loaded.lighting.at(spawn_x, spawn_y).is_some());
    }

    #[test]
    fn missing_file_is_an_io_error() {
        let err = load(Path::new("this world does not exist.wld")).unwrap_err();
        assert!(matches!(err, LoadError::Io { .. }));
    }
}
