//! 2D camera for the tile world.

// Screen and world coordinates are f32 by design; the integer inputs are
// bounded by window and world limits.
#![allow(clippy::cast_precision_loss)]

/// Size of one tile in world pixels.
pub const TILE_SIZE: f32 = 16.0;
const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 4.0;

/// Half-open tile bounds visible through the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRange {
    /// First visible column.
    pub min_x: usize,
    /// First visible row.
    pub min_y: usize,
    /// One past the last visible column.
    pub max_x: usize,
    /// One past the last visible row.
    pub max_y: usize,
}

impl TileRange {
    /// Whether the range contains no tiles.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.min_x >= self.max_x || self.min_y >= self.max_y
    }

    /// Number of tiles in the range.
    #[must_use]
    pub fn len(&self) -> usize {
        if self.is_empty() {
            0
        } else {
            (self.max_x - self.min_x) * (self.max_y - self.min_y)
        }
    }
}

/// World-space rectangle currently visible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldView {
    /// Left edge in world pixels.
    pub x: f32,
    /// Top edge in world pixels.
    pub y: f32,
    /// Width in world pixels.
    pub width: f32,
    /// Height in world pixels.
    pub height: f32,
}

/// Camera centered on a world position.
#[derive(Debug, Clone)]
pub struct Camera {
    center_x: f32,
    center_y: f32,
    zoom: f32,
    viewport_width: f32,
    viewport_height: f32,
}

impl Camera {
    /// Creates a camera at world origin.
    #[must_use]
    pub fn new(viewport_width: u32, viewport_height: u32) -> Self {
        Self {
            center_x: 0.0,
            center_y: 0.0,
            zoom: 1.0,
            viewport_width: viewport_width.max(1) as f32,
            viewport_height: viewport_height.max(1) as f32,
        }
    }

    /// Updates the viewport after a window resize.
    pub fn set_viewport(&mut self, width: u32, height: u32) {
        self.viewport_width = width.max(1) as f32;
        self.viewport_height = height.max(1) as f32;
    }

    /// Centers the camera on the middle of a tile.
    pub fn center_tile(&mut self, x: i32, y: i32) {
        self.center_x = (x as f32 + 0.5) * TILE_SIZE;
        self.center_y = (y as f32 + 0.5) * TILE_SIZE;
    }

    /// Centers the camera on a world-pixel position.
    pub fn center_world(&mut self, x: f32, y: f32) {
        self.center_x = x;
        self.center_y = y;
    }

    /// Camera center in world pixels.
    #[must_use]
    pub fn center(&self) -> (f32, f32) {
        (self.center_x, self.center_y)
    }

    /// Viewport size in screen pixels.
    #[must_use]
    pub fn viewport(&self) -> (f32, f32) {
        (self.viewport_width, self.viewport_height)
    }

    /// Current zoom factor.
    #[must_use]
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Sets zoom, clamped to a usable range.
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
    }

    /// Multiplies zoom by `factor`.
    pub fn zoom_by(&mut self, factor: f32) {
        self.set_zoom(self.zoom * factor);
    }

    /// Moves the camera by a screen-pixel delta.
    pub fn pan_screen(&mut self, dx: f32, dy: f32) {
        self.center_x += dx / self.zoom;
        self.center_y += dy / self.zoom;
    }

    /// Converts world pixels to screen pixels.
    #[must_use]
    pub fn world_to_screen(&self, world_x: f32, world_y: f32) -> (f32, f32) {
        (
            (world_x - self.center_x) * self.zoom + self.viewport_width / 2.0,
            (world_y - self.center_y) * self.zoom + self.viewport_height / 2.0,
        )
    }

    /// Converts screen pixels to world pixels.
    #[must_use]
    pub fn screen_to_world(&self, screen_x: f32, screen_y: f32) -> (f32, f32) {
        (
            (screen_x - self.viewport_width / 2.0) / self.zoom + self.center_x,
            (screen_y - self.viewport_height / 2.0) / self.zoom + self.center_y,
        )
    }

    /// World-space rectangle visible through the camera.
    #[must_use]
    pub fn world_view(&self) -> WorldView {
        let width = self.viewport_width / self.zoom;
        let height = self.viewport_height / self.zoom;
        WorldView {
            x: self.center_x - width / 2.0,
            y: self.center_y - height / 2.0,
            width,
            height,
        }
    }

    /// Tiles visible through the camera, clipped to the world.
    #[must_use]
    pub fn visible_tiles(&self, world_width: usize, world_height: usize) -> TileRange {
        let view = self.world_view();
        let min_x = (view.x / TILE_SIZE).floor().max(0.0) as usize;
        let min_y = (view.y / TILE_SIZE).floor().max(0.0) as usize;
        let max_x = ((view.x + view.width) / TILE_SIZE)
            .ceil()
            .max(0.0)
            .min(world_width as f32) as usize;
        let max_y = ((view.y + view.height) / TILE_SIZE)
            .ceil()
            .max(0.0)
            .min(world_height as f32) as usize;
        TileRange {
            min_x: min_x.min(world_width),
            min_y: min_y.min(world_height),
            max_x: max_x.max(min_x.min(world_width)),
            max_y: max_y.max(min_y.min(world_height)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_maps_to_the_viewport_center() {
        let mut camera = Camera::new(800, 600);
        camera.center_tile(100, 50);
        assert_eq!(
            camera.world_to_screen(camera.center().0, camera.center().1),
            (400.0, 300.0)
        );
    }

    #[test]
    fn screen_and_world_roundtrip() {
        let mut camera = Camera::new(1280, 720);
        camera.center_tile(500, 300);
        camera.set_zoom(1.75);
        let (wx, wy) = camera.screen_to_world(123.0, 456.0);
        let (sx, sy) = camera.world_to_screen(wx, wy);
        assert!((sx - 123.0).abs() < 0.001);
        assert!((sy - 456.0).abs() < 0.001);
    }

    #[test]
    fn visible_range_is_clipped_to_the_world() {
        let mut camera = Camera::new(800, 600);
        camera.center_tile(0, 0);
        let range = camera.visible_tiles(100, 100);
        assert_eq!(range.min_x, 0);
        assert_eq!(range.min_y, 0);
        assert!(range.max_x >= 25);
        assert!(range.max_y >= 19);
    }

    #[test]
    fn zoom_changes_the_visible_area() {
        let mut camera = Camera::new(800, 600);
        camera.center_tile(100, 100);
        let at_one = camera.visible_tiles(1000, 1000);
        camera.set_zoom(2.0);
        let at_two = camera.visible_tiles(1000, 1000);
        assert!(at_two.len() < at_one.len());
    }

    #[test]
    fn zoom_is_clamped() {
        let mut camera = Camera::new(800, 600);
        camera.set_zoom(100.0);
        assert_eq!(camera.zoom(), MAX_ZOOM);
        camera.set_zoom(0.0);
        assert_eq!(camera.zoom(), MIN_ZOOM);
    }
}
