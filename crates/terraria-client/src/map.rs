//! Live map data: explored tiles recorded from the world.
//!
//! One cell per world tile, like the `.map` save format: a classification
//! (tile, wall, liquid, background), a palette type and the highest light
//! ever seen there. Rendering and `.map` round-trips build on this state.

use terraria_core::{LiquidKind, Tile};
use terraria_saves::map::MapClassification;
use terraria_world::lighting::Lighting;
use terraria_world::world::World;

/// One explored map cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapCell {
    /// What the cell shows.
    pub classification: MapClassification,
    /// Highest light level ever seen here.
    pub light: u8,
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
                let classification = classify(tile, self.height, y);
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
                    });
                    explored += 1;
                }
            }
        }
        explored
    }
}

/// Classification of a tile; empty air becomes background.
fn classify(tile: &Tile, height: usize, y: usize) -> MapClassification {
    if tile.liquid > 0 {
        return match tile.liquid_kind {
            LiquidKind::Lava => MapClassification::Lava,
            LiquidKind::Honey => MapClassification::Honey,
            LiquidKind::Water | LiquidKind::Shimmer | LiquidKind::None => {
                MapClassification::Water
            }
        };
    }
    if tile.is_active() {
        return MapClassification::Tile;
    }
    if tile.wall != 0 {
        return MapClassification::Wall;
    }
    // Empty air is background: sky above, rock below.
    if y < height / 3 {
        MapClassification::SkyOrHell
    } else {
        MapClassification::DirtOrRock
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
        assert_eq!(map.cell(0, 0).map(|cell| cell.classification), Some(MapClassification::SkyOrHell));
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
