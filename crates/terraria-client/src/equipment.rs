//! Equipment panel geometry.

// Layout math converts row counts to f32 pixel coordinates.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;

/// Width of the equipment panel in pixels.
pub const PANEL_WIDTH: f32 = 280.0;
/// Height of one armor row.
pub const ROW_HEIGHT: f32 = 28.0;
const GAP: f32 = 4.0;
const TITLE_HEIGHT: f32 = 24.0;

/// Panel and row rectangles for the equipment UI.
///
/// The panel sits at the right of the viewport, vertically centered, with one
/// row per armor slot. Geometry clamps to the viewport instead of going
/// negative.
#[must_use]
pub fn equipment_layout(viewport: (f32, f32), slots: usize) -> (Rect, Vec<Rect>) {
    let rows = slots.max(1);
    let panel_height = TITLE_HEIGHT + rows as f32 * ROW_HEIGHT + (rows as f32 + 1.0) * GAP;
    let width = PANEL_WIDTH.min((viewport.0 - 2.0 * GAP).max(0.0));
    let x = (viewport.0 - width - GAP).max(GAP);
    let y = (viewport.1 * 0.5 - panel_height / 2.0).max(GAP);
    let panel = Rect::new(x, y, width, panel_height);
    let rows = (0..slots)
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
    use super::*;

    #[test]
    fn rows_stack_inside_the_panel() {
        let (panel, rows) = equipment_layout((1280.0, 720.0), 3);
        assert_eq!(rows.len(), 3);
        for row in &rows {
            assert!(panel.intersects(row));
        }
        assert!(rows[0].y < rows[1].y);
        assert!(rows[1].y < rows[2].y);
        assert!((panel.x + panel.width - 1280.0).abs() > 0.0);
    }

    #[test]
    fn a_tiny_viewport_still_yields_positive_geometry() {
        let (panel, rows) = equipment_layout((10.0, 10.0), 3);
        assert!(panel.width > 0.0);
        assert!(panel.height > 0.0);
        assert_eq!(rows.len(), 3);
    }
}
