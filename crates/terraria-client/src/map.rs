//! Live map data: explored tiles recorded from the world.
//!
//! One cell per world tile, like the `.map` save format: a classification
//! (tile, wall, liquid, background), a palette type and the highest light
//! ever seen there. Rendering and `.map` round-trips build on this state.

use std::collections::HashMap;

use terraria_core::{LiquidKind, Rect, Tile};
use terraria_saves::map::{MapClassification, MapFile, MapPalette, MapTile};
use terraria_world::lighting::Lighting;
use terraria_world::world::World;

/// One explored map cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapCell {
    /// What the cell shows.
    pub classification: MapClassification,
    /// Highest light level ever seen here.
    pub light: u8,
    /// Block id of the cell, 0 for liquids and background.
    pub tile_type: u16,
}

impl MapCell {
    /// Whether the cell shows a wall (its id is a wall id).
    #[must_use]
    pub fn is_wall(&self) -> bool {
        self.classification == MapClassification::Wall
    }
}

/// Explored map of the world, one cell per tile.
#[derive(Debug, Clone)]
pub struct MapState {
    width: usize,
    height: usize,
    cells: Vec<Option<MapCell>>,
}

impl MapState {
    /// Creates an empty (unexplored) map of `width` by `height` tiles.
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![None; width * height],
        }
    }

    /// World width in tiles.
    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    /// World height in tiles.
    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }

    /// Explored cell at `(x, y)`, if any.
    #[must_use]
    pub fn cell(&self, x: usize, y: usize) -> Option<MapCell> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.cells[y * self.width + x]
    }

    /// Whether `(x, y)` has been explored.
    #[must_use]
    pub fn explored(&self, x: usize, y: usize) -> bool {
        self.cell(x, y).is_some()
    }

    /// Records the tiles in `area` (inclusive bounds), at most `budget`
    /// newly explored cells.
    ///
    /// Already explored cells keep the brighter of the two light levels.
    /// Returns how many cells were newly explored.
    pub fn reveal(
        &mut self,
        world: &World,
        lighting: &Lighting,
        area: (usize, usize, usize, usize),
        budget: usize,
    ) -> usize {
        let (min_x, min_y, max_x, max_y) = area;
        let mut explored = 0;
        for y in min_y..=max_y.min(self.height.saturating_sub(1)) {
            for x in min_x..=max_x.min(self.width.saturating_sub(1)) {
                if explored >= budget {
                    return explored;
                }
                let Some(tile) = world.tile(x, y) else {
                    continue;
                };
                let (classification, tile_type) = classify(tile, self.height, y);
                let light = lighting
                    .at(x, y)
                    .map_or(0, |rgb| rgb[0].max(rgb[1]).max(rgb[2]));
                let slot = &mut self.cells[y * self.width + x];
                if let Some(cell) = slot {
                    cell.light = cell.light.max(light);
                } else {
                    *slot = Some(MapCell {
                        classification,
                        light,
                        tile_type,
                    });
                    explored += 1;
                }
            }
        }
        explored
    }
}

impl MapState {
    /// Builds a `.map` save from the explored cells.
    ///
    /// The palette is the default one: cells carry classifications and light,
    /// not texel palette indices yet.
    #[must_use]
    pub fn to_map_file(&self, world_name: &str) -> MapFile {
        let tiles = self
            .cells
            .iter()
            .map(|cell| match cell {
                Some(cell) => MapTile {
                    classification: cell.classification,
                    tile_type: cell.tile_type,
                    paint: 0,
                    light: cell.light,
                },
                None => MapTile {
                    classification: MapClassification::Unknown,
                    tile_type: 0,
                    paint: 0,
                    light: 0,
                },
            })
            .collect();
        MapFile {
            version: 1,
            revision: 0,
            favorite: 0,
            world_name: world_name.to_string(),
            world_id: 0,
            width: self.width,
            height: self.height,
            palette: MapPalette::default(),
            tiles,
        }
    }

    /// Merges explored cells from a `.map` save, keeping the brighter light.
    ///
    /// Returns how many cells were newly explored; a save of another size is
    /// ignored.
    pub fn merge_map_file(&mut self, file: &MapFile) -> usize {
        if file.width != self.width || file.height != self.height {
            return 0;
        }
        let mut explored = 0;
        for (index, tile) in file.tiles.iter().enumerate() {
            if tile.classification == MapClassification::Unknown {
                continue;
            }
            let slot = &mut self.cells[index];
            if let Some(cell) = slot {
                cell.light = cell.light.max(tile.light);
            } else {
                *slot = Some(MapCell {
                    classification: tile.classification,
                    light: tile.light,
                    tile_type: tile.tile_type,
                });
                explored += 1;
            }
        }
        explored
    }
}

/// Screen rectangle of tile `(x, y)` inside a minimap window.
///
/// `window` is the window's top-left tile, `origin` its top-left screen
/// point and `scale` the pixels per tile. Returns `None` outside the window.
#[must_use]
pub fn window_rect(
    window: (usize, usize),
    tile: (usize, usize),
    origin: (f32, f32),
    scale: f32,
    size: f32,
) -> Option<Rect> {
    let (start_x, start_y) = window;
    if tile.0 < start_x || tile.1 < start_y {
        return None;
    }
    let dx = u16::try_from(tile.0 - start_x).map_or(0.0, f32::from);
    let dy = u16::try_from(tile.1 - start_y).map_or(0.0, f32::from);
    Some(Rect::new(
        origin.0 + dx * scale,
        origin.1 + dy * scale,
        size,
        size,
    ))
}

/// Classification and block id of a tile; empty air becomes background.
fn classify(tile: &Tile, height: usize, y: usize) -> (MapClassification, u16) {
    if tile.liquid > 0 {
        let kind = match tile.liquid_kind {
            LiquidKind::Lava => MapClassification::Lava,
            LiquidKind::Honey => MapClassification::Honey,
            LiquidKind::Water | LiquidKind::Shimmer | LiquidKind::None => MapClassification::Water,
        };
        return (kind, 0);
    }
    if tile.is_active() {
        return (MapClassification::Tile, tile.block);
    }
    if tile.wall != 0 {
        return (MapClassification::Wall, tile.wall);
    }
    // Empty air is background: sky above, rock below.
    if y < height / 3 {
        (MapClassification::SkyOrHell, 0)
    } else {
        (MapClassification::DirtOrRock, 0)
    }
}

/// Average color of the opaque pixels of an RGBA8 texture.
#[must_use]
pub fn average_color(rgba: &[u8]) -> Option<[u8; 3]> {
    let mut sum = [0u32; 3];
    let mut count = 0u32;
    for pixel in rgba.as_chunks::<4>().0 {
        if pixel[3] < 128 {
            continue;
        }
        for channel in 0..3 {
            sum[channel] += u32::from(pixel[channel]);
        }
        count += 1;
    }
    (count > 0).then(|| {
        [
            u8::try_from(sum[0] / count).unwrap_or(0),
            u8::try_from(sum[1] / count).unwrap_or(0),
            u8::try_from(sum[2] / count).unwrap_or(0),
        ]
    })
}

/// Block id to map color cache.
#[derive(Debug, Default)]
pub struct Palette {
    colors: HashMap<u16, Option<[u8; 3]>>,
}

impl Palette {
    /// Color of a block, once loaded.
    #[must_use]
    pub fn get(&self, id: u16) -> Option<[u8; 3]> {
        self.colors.get(&id).copied().flatten()
    }

    /// Whether the block was looked up (loaded or missing).
    #[must_use]
    pub fn contains(&self, id: u16) -> bool {
        self.colors.contains_key(&id)
    }

    /// Records a loaded color, or a miss with `None`.
    pub fn insert(&mut self, id: u16, color: Option<[u8; 3]>) {
        self.colors.insert(id, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::Tile;

    fn world() -> (World, Lighting) {
        let mut world = World::new(20, 10).unwrap();
        world.set_tile(
            5,
            5,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
        world.set_tile(
            6,
            5,
            Tile {
                liquid: 255,
                liquid_kind: LiquidKind::Water,
                ..Tile::default()
            },
        );
        let lighting = Lighting::compute_with_sky(&world, [255, 255, 255], |_| false, |_| None);
        (world, lighting)
    }

    #[test]
    fn reveal_records_classifications() {
        let (world, lighting) = world();
        let mut map = MapState::new(20, 10);
        let explored = map.reveal(&world, &lighting, (0, 0, 19, 9), 1000);
        assert!(explored > 0);
        assert_eq!(
            map.cell(5, 5).unwrap().classification,
            MapClassification::Tile
        );
        assert_eq!(
            map.cell(6, 5).unwrap().classification,
            MapClassification::Water
        );
        assert!(!map.explored(20, 5));
        // Air becomes background, not empty.
        assert!(map.explored(0, 0));
    }

    #[test]
    fn reveal_stops_at_the_budget() {
        let (world, lighting) = world();
        let mut map = MapState::new(20, 10);
        let explored = map.reveal(&world, &lighting, (0, 0, 19, 9), 7);
        assert_eq!(explored, 7);
        assert_eq!(
            map.cell(0, 0).map(|cell| cell.classification),
            Some(MapClassification::SkyOrHell)
        );
    }

    #[test]
    fn map_files_roundtrip_through_the_save_format() {
        let (world, lighting) = world();
        let mut map = MapState::new(20, 10);
        map.reveal(&world, &lighting, (0, 0, 19, 9), 1000);
        let explored: usize = map.cells.iter().filter(|cell| cell.is_some()).count();
        let bytes = map.to_map_file("Test").write().unwrap();
        let parsed = MapFile::parse(&bytes).unwrap();
        let mut loaded = MapState::new(20, 10);
        assert_eq!(loaded.merge_map_file(&parsed), explored);
        assert_eq!(loaded.cell(5, 5), map.cell(5, 5));
        // A save of another size is ignored.
        let mut other = MapState::new(10, 10);
        assert_eq!(other.merge_map_file(&parsed), 0);
    }

    #[test]
    fn average_color_ignores_transparent_pixels() {
        let rgba = [255, 0, 0, 255, 0, 0, 255, 255, 9, 9, 9, 0];
        assert_eq!(average_color(&rgba), Some([127, 0, 127]));
        assert_eq!(average_color(&[0, 0, 0, 0]), None);
    }

    #[test]
    fn walls_are_distinguished_from_blocks() {
        let wall = MapCell {
            classification: MapClassification::Wall,
            light: 255,
            tile_type: 2,
        };
        assert!(wall.is_wall());
        let block = MapCell {
            classification: MapClassification::Tile,
            ..wall
        };
        assert!(!block.is_wall());
    }

    #[test]
    fn the_palette_caches_colors_and_misses() {
        let mut palette = Palette::default();
        assert!(!palette.contains(5));
        palette.insert(5, Some([10, 20, 30]));
        assert_eq!(palette.get(5), Some([10, 20, 30]));
        palette.insert(6, None);
        assert!(palette.contains(6));
        assert_eq!(palette.get(6), None);
    }

    #[test]
    fn window_rects_stay_inside_the_window() {
        let rect = window_rect((10, 20), (12, 23), (100.0, 50.0), 2.0, 2.0).unwrap();
        assert_eq!(rect, Rect::new(104.0, 56.0, 2.0, 2.0));
        assert_eq!(window_rect((10, 20), (9, 23), (0.0, 0.0), 2.0, 2.0), None);
        assert_eq!(window_rect((10, 20), (12, 19), (0.0, 0.0), 2.0, 2.0), None);
    }

    #[test]
    fn explored_cells_keep_the_brightest_light() {
        let (world, lighting) = world();
        let mut map = MapState::new(20, 10);
        map.reveal(&world, &lighting, (5, 5, 5, 5), 10);
        let first = map.cell(5, 5).unwrap().light;
        map.reveal(&world, &lighting, (5, 5, 5, 5), 10);
        assert_eq!(map.cell(5, 5).unwrap().light, first);
    }
}
