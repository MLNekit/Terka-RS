//! Crafting panel geometry and station discovery.

// Layout math converts row counts to f32 pixel coordinates.
#![allow(clippy::cast_precision_loss)]

use std::collections::HashSet;

use terraria_core::Rect;
use terraria_world::world::World;

/// Radius in tiles within which crafting stations are usable.
pub const STATION_RADIUS: i32 = 4;
/// Width of the crafting panel in pixels.
pub const PANEL_WIDTH: f32 = 360.0;
/// Height of one recipe row.
pub const ROW_HEIGHT: f32 = 26.0;
const GAP: f32 = 4.0;
const TITLE_HEIGHT: f32 = 24.0;

/// Collects active block ids within `radius` tiles of `center`.
///
/// Station ids are raw tile ids (for example 18 for a work bench); the recipe
/// registry decides which ones matter.
#[must_use]
pub fn nearby_stations(world: &World, center: (i32, i32), radius: i32) -> HashSet<u16> {
    let mut stations = HashSet::new();
    let radius = radius.max(0);
    let x0 = center.0.saturating_sub(radius);
    let y0 = center.1.saturating_sub(radius);
    let x1 = center.0.saturating_add(radius);
    let y1 = center.1.saturating_add(radius);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
                continue;
            };
            if let Some(tile) = world.tile(x, y)
                && tile.is_active()
            {
                stations.insert(tile.block);
            }
        }
    }
    stations
}

/// Panel and row rectangles for the crafting UI.
///
/// Rows are stacked top-down inside a panel anchored to the left and sitting
/// `bottom_margin` pixels above the bottom of the viewport. Geometry clamps to
/// the viewport instead of going negative.
#[must_use]
pub fn crafting_layout(
    viewport: (f32, f32),
    recipes: usize,
    bottom_margin: f32,
) -> (Rect, Vec<Rect>) {
    let rows = recipes.max(1);
    let panel_height = TITLE_HEIGHT + rows as f32 * ROW_HEIGHT + (rows as f32 + 1.0) * GAP;
    let width = PANEL_WIDTH.min((viewport.0 - 2.0 * GAP).max(0.0));
    let x = GAP.min((viewport.0 - width).max(0.0));
    let y = (viewport.1 - bottom_margin - panel_height).max(0.0);
    let panel = Rect::new(x, y, width, panel_height);
    let rows = (0..recipes)
        .map(|index| {
            Rect::new(
                panel.x + GAP,
                panel.y + TITLE_HEIGHT + GAP + index as f32 * (ROW_HEIGHT + GAP),
                (panel.width - 2.0 * GAP).max(0.0),
                ROW_HEIGHT,
            )
        })
        .collect();
    (panel, rows)
}

#[cfg(test)]
mod tests {
    use terraria_core::Tile;

    use super::*;

    #[test]
    fn nearby_stations_collects_active_blocks_within_radius() {
        let mut world = World::new(20, 20).unwrap();
        world.set_tile(
            10,
            10,
            Tile {
                active: true,
                block: 18,
                ..Tile::default()
            },
        );
        world.set_tile(
            19,
            19,
            Tile {
                active: true,
                block: 16,
                ..Tile::default()
            },
        );
        world.set_tile(
            11,
            11,
            Tile {
                block: 18,
                ..Tile::default()
            },
        );
        let stations = nearby_stations(&world, (10, 10), 2);
        assert!(stations.contains(&18));
        assert!(!stations.contains(&16));
    }

    #[test]
    fn nearby_stations_clamps_at_world_edges() {
        let mut world = World::new(4, 4).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                active: true,
                block: 18,
                ..Tile::default()
            },
        );
        let stations = nearby_stations(&world, (0, 0), 4);
        assert_eq!(stations, HashSet::from([18]));
    }

    #[test]
    fn rows_fit_inside_the_panel() {
        let (panel, rows) = crafting_layout((1280.0, 720.0), 3, 64.0);
        assert_eq!(rows.len(), 3);
        for row in &rows {
            assert!(panel.x <= row.x && row.right() <= panel.right());
            assert!(panel.y <= row.y && row.bottom() <= panel.bottom());
        }
        assert!(panel.bottom() <= 720.0 - 64.0 + 0.01);
    }

    #[test]
    fn layout_clamps_to_a_small_viewport() {
        let (panel, rows) = crafting_layout((100.0, 40.0), 2, 64.0);
        assert_eq!((panel.x, panel.y), (4.0, 0.0));
        assert!(panel.width <= 92.0);
        assert_eq!(rows.len(), 2);
    }
}
