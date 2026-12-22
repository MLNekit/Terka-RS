//! Minimap image generation from `.map` saves.
//!
//! The `.map` format stores palette indices, not colors: the game derives its
//! palette from tile textures at runtime. This renderer uses a fixed color per
//! classification and applies the stored light level, so it is a readable
//! first pass, not a parity reproduction.

use terraria_saves::map::{MapClassification, MapFile};

/// Bytes per pixel (RGBA).
pub const PIXEL: usize = 4;

/// Renders one RGBA pixel per map tile, row-major.
#[must_use]
pub fn render(map: &MapFile) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(map.tiles.len() * PIXEL);
    for (index, tile) in map.tiles.iter().enumerate() {
        let y = index / map.width.max(1);
        pixels.extend_from_slice(&cell_rgba(tile.classification, tile.light, y, map.height));
    }
    pixels
}

/// RGBA color of one map cell at row `y` of `height`.
#[must_use]
pub fn cell_rgba(
    classification: MapClassification,
    light: u8,
    y: usize,
    height: usize,
) -> [u8; 4] {
    let color = shade(base_color(classification, y, height), light);
    [color[0], color[1], color[2], 255]
}

/// Base color for a classification before lighting.
fn base_color(classification: MapClassification, y: usize, height: usize) -> [u8; 3] {
    match classification {
        MapClassification::Unknown => [0, 0, 0],
        MapClassification::Tile => [140, 140, 140],
        MapClassification::Wall => [70, 70, 70],
        MapClassification::Water => [40, 80, 200],
        MapClassification::Lava => [220, 90, 20],
        MapClassification::Honey => [220, 180, 40],
        MapClassification::SkyOrHell => {
            if y < height / 3 {
                [110, 160, 230]
            } else {
                [90, 20, 20]
            }
        }
        MapClassification::DirtOrRock => [110, 80, 50],
    }
}

fn shade(color: [u8; 3], light: u8) -> [u8; 3] {
    color.map(|channel| u8::try_from(u32::from(channel) * u32::from(light) / 255).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use terraria_saves::map::{MapPalette, MapTile};

    use super::*;

    fn map(tiles: Vec<MapTile>, width: usize) -> MapFile {
        MapFile {
            version: 1,
            revision: 0,
            favorite: 0,
            world_name: "Test".to_string(),
            world_id: 0,
            width,
            height: tiles.len() / width,
            palette: MapPalette::default(),
            tiles,
        }
    }

    fn tile(classification: MapClassification, light: u8) -> MapTile {
        MapTile {
            classification,
            tile_type: 0,
            paint: 0,
            light,
        }
    }

    #[test]
    fn every_tile_becomes_one_rgba_pixel() {
        let map = map(
            vec![
                tile(MapClassification::Tile, 255),
                tile(MapClassification::Water, 255),
                tile(MapClassification::Unknown, 0),
                tile(MapClassification::Lava, 255),
            ],
            2,
        );
        let pixels = render(&map);
        assert_eq!(pixels.len(), 4 * PIXEL);
        assert_eq!(&pixels[0..4], &[140, 140, 140, 255]);
        assert_eq!(&pixels[4..8], &[40, 80, 200, 255]);
        assert_eq!(&pixels[8..12], &[0, 0, 0, 255]);
        assert_eq!(&pixels[12..16], &[220, 90, 20, 255]);
    }

    #[test]
    fn light_darkens_the_color() {
        let bright = render(&map(vec![tile(MapClassification::Tile, 255)], 1));
        let dark = render(&map(vec![tile(MapClassification::Tile, 0)], 1));
        assert_eq!(&bright[0..3], &[140, 140, 140]);
        assert_eq!(&dark[0..3], &[0, 0, 0]);
        let half = render(&map(vec![tile(MapClassification::Tile, 128)], 1));
        assert!(half[0] > 60 && half[0] < 80, "half light: {}", half[0]);
    }

    #[test]
    fn sky_and_hell_differ_by_row() {
        let map = map(vec![tile(MapClassification::SkyOrHell, 255); 3], 1);
        let pixels = render(&map);
        // Row 0 is above a third of the height, row 2 is below.
        assert_eq!(&pixels[0..3], &[110, 160, 230]);
        assert_eq!(&pixels[8..11], &[90, 20, 20]);
    }
}
