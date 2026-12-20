//! Bridge from save files or the generator into the game world model.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use terraria_core::{LiquidKind, Tile};
use terraria_entities::collision::TileRegistry;
use terraria_saves::SaveError;
use terraria_saves::world::WorldFile;
use terraria_world::generation::{WorldGenConfig, generate};
use terraria_world::lighting::Lighting;
use terraria_world::world::{World, WorldError};

/// Anything that can go wrong while loading or generating a world.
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

/// A world ready for the client.
#[derive(Debug)]
pub struct LoadedWorld {
    /// Chunked tile storage.
    pub world: World,
    /// Display name.
    pub name: String,
    /// Spawn tile X.
    pub spawn_x: i32,
    /// Spawn tile Y.
    pub spawn_y: i32,
    /// Collision properties.
    pub tile_registry: TileRegistry,
    /// Computed tile lighting.
    pub lighting: Lighting,
    /// Frame-important bitset from the save, empty for generated worlds.
    ///
    /// A server host passes this to `GameState::set_frame_important` so world
    /// sync keeps block frames.
    pub frame_important: Vec<u8>,
}

/// Reads a `.wld` file and copies its tiles into a [`World`].
pub fn load(path: &Path) -> Result<LoadedWorld, LoadError> {
    let bytes = fs::read(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let file = WorldFile::parse(&bytes)?;
    let info = file.info();
    let frame_important = file.format_header().tile_frame_important().to_vec();
    let tile_registry = TileRegistry::heuristic_from_frame_important(&frame_important);
    let grid = file.tiles()?;
    let mut world = World::new(grid.width(), grid.height())?;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if let Some(tile) = grid.tile(x, y) {
                world.set_tile(x, y, *tile);
            }
        }
    }
    let lighting = compute_lighting(&world, &tile_registry);
    Ok(LoadedWorld {
        world,
        name: info.name().to_owned(),
        spawn_x: info.spawn_x(),
        spawn_y: info.spawn_y(),
        tile_registry,
        lighting,
        frame_important,
    })
}

/// Generates a world from `config` and prepares it for the client.
pub fn generate_world(config: WorldGenConfig) -> Result<LoadedWorld, LoadError> {
    let generated = generate(config)?;
    let tile_registry = TileRegistry::heuristic_from_frame_important(&[]);
    let lighting = compute_lighting(&generated.world, &tile_registry);
    Ok(LoadedWorld {
        world: generated.world,
        name: format!("Generated {}", config.seed),
        spawn_x: generated.spawn_x,
        spawn_y: generated.spawn_y,
        tile_registry,
        lighting,
        frame_important: Vec::new(),
    })
}

fn compute_lighting(world: &World, tile_registry: &TileRegistry) -> Lighting {
    Lighting::compute(
        world,
        |tile| light_opaque(tile, tile_registry),
        light_emission,
    )
}

/// Whether a tile blocks light: only an active solid block does.
pub(crate) fn light_opaque(tile: &Tile, tile_registry: &TileRegistry) -> bool {
    tile.is_active() && tile_registry.properties(tile.block).solid
}

/// Light color emitted by a tile, if any.
pub(crate) fn light_emission(tile: &Tile) -> Option<[u8; 3]> {
    if tile.block == 4 && tile.is_active() {
        Some([255, 180, 80])
    } else if tile.liquid > 0 && tile.liquid_kind == LiquidKind::Lava {
        Some([255, 80, 20])
    } else {
        None
    }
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
        assert_eq!(loaded.name, "RustTest");
        let spawn_x = loaded.spawn_x as usize;
        let spawn_y = loaded.spawn_y as usize;
        assert!(loaded.world.tile(spawn_x, spawn_y).is_some());
        assert!(
            !loaded.frame_important.is_empty(),
            "a real world keeps its frame-important bitset"
        );
        let spawn_light = loaded.lighting.at(spawn_x, spawn_y).unwrap();
        assert!(
            spawn_light[0] > 100,
            "spawn should be lit by the sky, got {spawn_light:?}"
        );
    }

    #[test]
    fn missing_file_is_an_io_error() {
        let err = load(Path::new("this world does not exist.wld")).unwrap_err();
        assert!(matches!(err, LoadError::Io { .. }));
    }

    #[test]
    fn a_generated_world_is_ready_to_render() {
        let loaded = generate_world(WorldGenConfig {
            width: 128,
            height: 96,
            seed: 5,
            dirt_depth: 6,
            cave_threshold: 0.63,
        })
        .unwrap();
        assert_eq!(loaded.world.width(), 128);
        assert_eq!(loaded.world.height(), 96);
        assert_eq!(loaded.name, "Generated 5");
        assert_eq!(loaded.frame_important.len(), 0);
        assert!(loaded.spawn_x > 0 && loaded.spawn_x < 128);
        assert!(loaded.spawn_y > 0 && loaded.spawn_y < 96);
        assert!(
            loaded
                .lighting
                .at(loaded.spawn_x as usize, loaded.spawn_y as usize)
                .is_some()
        );
    }
}
