//! Bridge from save files or the generator into the game world model.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use terraria_core::{LiquidKind, Tile};
use terraria_entities::collision::TileRegistry;
use terraria_saves::SaveError;
use terraria_saves::TileGrid;
use terraria_saves::world::{Chest, ChestItem, WorldFile};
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
    /// Save file this world came from, `None` for generated worlds.
    pub source: Option<PathBuf>,
    /// Cycle time in seconds, from the save when available.
    pub time: f32,
    /// Forest tree-area boundaries from the save.
    pub tree_x: [i32; 3],
    /// Tree-top variation styles from the save.
    pub tree_top_variations: Vec<i32>,
    /// Rain intensity in `0..=1` from the save, zero when it is not raining.
    pub rain: f32,
    /// Surface layer in tiles, used by tree and background rules.
    pub world_surface: f64,
    /// Saved wind speed, positive to the right.
    pub wind: f32,
    /// Whether the world was saved in Hardmode.
    pub hard_mode: bool,
}

/// Reads a `.wld` file and copies its tiles into a [`World`].
pub fn load(path: &Path) -> Result<LoadedWorld, LoadError> {
    load_with_time(path, None)
}

/// Reads a `.wld` file, optionally overriding its time of day.
///
/// `time_override` is a fraction of the day/night cycle in `0.0..1.0`
/// (`0.75` = midnight) and affects both the sky and the world lighting, so a
/// frame rendered with it matches one from a world saved at that time.
pub fn load_with_time(
    path: &Path,
    time_override: Option<f32>,
) -> Result<LoadedWorld, LoadError> {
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
    let time = time_override.map_or_else(
        || terraria_core::time::from_save(info.time(), info.day()),
        |fraction| fraction.rem_euclid(1.0) * terraria_core::time::DAY_LENGTH,
    );
    let lighting = compute_lighting(&world, &tile_registry, time);
    Ok(LoadedWorld {
        world,
        name: info.name().to_owned(),
        spawn_x: info.spawn_x(),
        spawn_y: info.spawn_y(),
        tile_registry,
        lighting,
        frame_important,
        source: Some(path.to_path_buf()),
        time,
        tree_x: info.tree_x(),
        tree_top_variations: info.tree_top_variations().to_vec(),
        rain: if info.raining() {
            info.max_rain().clamp(0.0, 1.0)
        } else {
            0.0
        },
        world_surface: info.world_surface(),
        wind: info.wind_speed(),
        hard_mode: info.hard_mode(),
    })
}

/// Generates a world from `config` and prepares it for the client.
pub fn generate_world(config: WorldGenConfig) -> Result<LoadedWorld, LoadError> {
    let generated = generate(config)?;
    let tile_registry = TileRegistry::heuristic_from_frame_important(&[]);
    let lighting = compute_lighting(&generated.world, &tile_registry, 0.0);
    Ok(LoadedWorld {
        world: generated.world,
        name: format!("Generated {}", config.seed),
        spawn_x: generated.spawn_x,
        spawn_y: generated.spawn_y,
        tile_registry,
        lighting,
        frame_important: Vec::new(),
        source: None,
        time: 0.0,
        tree_x: [0; 3],
        tree_top_variations: Vec::new(),
        rain: 0.0,
        world_surface: 0.0,
        wind: 0.0,
        hard_mode: false,
    })
}

/// Copies runtime tiles and chests into a parsed save file.
pub fn apply_world_to_save(world: &World, file: &mut WorldFile) -> Result<(), SaveError> {
    let mut grid = TileGrid::new(world.width(), world.height())?;
    for y in 0..world.height() {
        for x in 0..world.width() {
            if let Some(tile) = world.tile(x, y) {
                grid.set_tile(x, y, *tile);
            }
        }
    }
    file.set_tiles(&grid)?;
    let chests: Vec<Chest> = world
        .chests()
        .map(|((x, y), chest)| {
            let items = chest
                .items()
                .iter()
                .map(|item| {
                    item.map(|item| {
                        ChestItem::new(
                            i32::from(item.item),
                            i16::try_from(item.stack).unwrap_or(i16::MAX),
                            0,
                        )
                    })
                })
                .collect();
            Chest::new(
                i32::try_from(x).unwrap_or(i32::MAX),
                i32::try_from(y).unwrap_or(i32::MAX),
                chest.name(),
                items,
            )
        })
        .collect();
    file.set_chests(&chests)?;
    Ok(())
}

/// Re-reads `source`, applies the runtime world and writes the result to `target`.
///
/// The original file is never modified.
pub fn save_edited_world(source: &Path, world: &World, target: &Path) -> Result<(), LoadError> {
    let bytes = fs::read(source).map_err(|source_error| LoadError::Io {
        path: source.to_path_buf(),
        source: source_error,
    })?;
    let mut file = WorldFile::parse(&bytes)?;
    apply_world_to_save(world, &mut file)?;
    let written = file.to_bytes()?;
    fs::write(target, written).map_err(|source_error| LoadError::Io {
        path: target.to_path_buf(),
        source: source_error,
    })?;
    Ok(())
}

fn compute_lighting(world: &World, tile_registry: &TileRegistry, time: f32) -> Lighting {
    Lighting::compute_with_sky(
        world,
        crate::sky::sky_light(time),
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
    fn runtime_edits_are_written_back_to_a_world_copy() {
        let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
            eprintln!(
                "skipping runtime_edits_are_written_back_to_a_world_copy: TERRARIA_WORLD not set"
            );
            return;
        };
        let path = PathBuf::from(path);
        let loaded = load(&path).unwrap();
        let mut world = loaded.world.clone();

        let (x, y) = (100, 100);
        let mut tile = *world.tile(x, y).unwrap();
        tile.block = u16::from(tile.block != 1);
        tile.active = true;
        assert!(world.set_tile(x, y, tile));

        let position = world.chests().next().map(|(position, _)| position);
        if let Some((cx, cy)) = position {
            let mut chest = world.chest(cx, cy).unwrap().clone();
            chest.add(terraria_world::chest::ChestItem::new(2, 5));
            world.set_chest(cx, cy, chest);
        }

        let target = std::env::temp_dir().join("terraria_edited_world_test.wld");
        save_edited_world(&path, &world, &target).unwrap();
        let bytes = std::fs::read(&target).unwrap();
        let file = WorldFile::parse(&bytes).unwrap();
        assert_eq!(file.tiles().unwrap().tile(x, y), Some(&tile));
        if let Some((cx, cy)) = position {
            let chests = file.chests().unwrap();
            let saved = chests
                .iter()
                .find(|chest| {
                    chest.x() == i32::try_from(cx).unwrap()
                        && chest.y() == i32::try_from(cy).unwrap()
                })
                .unwrap();
            assert!(saved.items().iter().flatten().any(|item| item.stack() == 5));
        }
        std::fs::remove_file(target).unwrap();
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
