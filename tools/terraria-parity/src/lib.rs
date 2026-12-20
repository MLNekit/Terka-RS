//! Strict differential testing against captured original-game output.
//!
//! The original client cannot be instrumented, so its side is captured
//! manually (screenshots and saved worlds). This crate compares those
//! captures with our output and reports every difference.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
// Pixel counters convert to f64 for ratio and mean metrics.
#![allow(clippy::cast_precision_loss)]

use std::fmt::Write as _;
use std::path::Path;

use terraria_core::Tile;
use terraria_saves::world::WorldFile;
use thiserror::Error;

/// Parity comparison failures.
#[derive(Debug, Error)]
pub enum ParityError {
    /// A file could not be read or written.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A PNG could not be decoded.
    #[error(transparent)]
    Decode(#[from] png::DecodingError),
    /// A PNG could not be encoded.
    #[error(transparent)]
    Encode(#[from] png::EncodingError),
    /// Images have different dimensions.
    #[error("image sizes differ: reference {0:?}, actual {1:?}")]
    ImageSize((u32, u32), (u32, u32)),
    /// The PNG uses an unsupported color layout.
    #[error("unsupported PNG color type {0:?}")]
    UnsupportedColor(png::ColorType),
    /// A world file could not be parsed.
    #[error(transparent)]
    Save(#[from] terraria_saves::SaveError),
    /// Worlds have different dimensions.
    #[error("world sizes differ: reference {0:?}, actual {1:?}")]
    WorldSize((usize, usize), (usize, usize)),
}

/// An 8-bit RGBA image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaImage {
    /// Creates a solid image.
    #[must_use]
    pub fn new(width: u32, height: u32, color: [u8; 4]) -> Self {
        let pixels = color
            .iter()
            .copied()
            .cycle()
            .take(width as usize * height as usize * 4)
            .collect();
        Self {
            width,
            height,
            pixels,
        }
    }

    /// Decodes a PNG file.
    pub fn from_png(path: &Path) -> Result<Self, ParityError> {
        let bytes = std::fs::read(path)?;
        Self::from_png_bytes(&bytes)
    }

    /// Decodes PNG bytes.
    pub fn from_png_bytes(bytes: &[u8]) -> Result<Self, ParityError> {
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = decoder.read_info()?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer)?;
        let data = &buffer[..info.buffer_size()];
        let pixels = match info.color_type {
            png::ColorType::Rgba => data.to_vec(),
            png::ColorType::Rgb => data
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255])
                .collect(),
            other => return Err(ParityError::UnsupportedColor(other)),
        };
        Ok(Self {
            width: info.width,
            height: info.height,
            pixels,
        })
    }

    /// Encodes the image as PNG bytes.
    pub fn to_png_bytes(&self) -> Result<Vec<u8>, ParityError> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header()?;
            writer.write_image_data(&self.pixels)?;
        }
        Ok(out)
    }

    /// Writes the image to a PNG file.
    pub fn to_png(&self, path: &Path) -> Result<(), ParityError> {
        std::fs::write(path, self.to_png_bytes()?)?;
        Ok(())
    }

    /// Width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Pixel at `(x, y)`.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let index = ((y * self.width + x) * 4) as usize;
        [
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ]
    }

    /// Sets one pixel.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 4]) {
        let index = ((y * self.width + x) * 4) as usize;
        self.pixels[index..index + 4].copy_from_slice(&color);
    }
}

/// Bounding box of differing pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffBounds {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

/// Result of comparing two images.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageDiff {
    /// Image width.
    pub width: u32,
    /// Image height.
    pub height: u32,
    /// Pixels with at least one differing channel.
    pub different_pixels: u64,
    /// Total pixels.
    pub total_pixels: u64,
    /// Largest single-channel difference.
    pub max_channel_delta: u8,
    /// Mean absolute channel difference.
    pub mean_channel_delta: f64,
    /// Bounding box of differences, if any.
    pub bounds: Option<DiffBounds>,
}

impl ImageDiff {
    /// Share of differing pixels in `0..=1`.
    #[must_use]
    pub fn fraction(&self) -> f64 {
        if self.total_pixels == 0 {
            0.0
        } else {
            self.different_pixels as f64 / self.total_pixels as f64
        }
    }

    /// Whether the diff is within `tolerance`.
    #[must_use]
    pub fn passes(&self, tolerance: Tolerance) -> bool {
        self.different_pixels <= tolerance.max_different_pixels
            && self.max_channel_delta <= tolerance.max_channel_delta
    }

    /// One-line summary.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "{}/{} pixels differ ({:.2}%), max channel delta {}, mean {:.3}, bounds {:?}",
            self.different_pixels,
            self.total_pixels,
            self.fraction() * 100.0,
            self.max_channel_delta,
            self.mean_channel_delta,
            self.bounds,
        )
    }
}

/// Statistics for one horizontal band of an image comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BandDiff {
    /// First row.
    pub y: u32,
    /// Number of rows.
    pub height: u32,
    /// Differing pixels in the band.
    pub different_pixels: u64,
    /// Total pixels in the band.
    pub total_pixels: u64,
}

impl BandDiff {
    /// Share of differing pixels in `0..=1`.
    #[must_use]
    pub fn fraction(&self) -> f64 {
        if self.total_pixels == 0 {
            0.0
        } else {
            self.different_pixels as f64 / self.total_pixels as f64
        }
    }
}

/// Splits an image comparison into `bands` horizontal bands.
pub fn band_diffs(
    expected: &RgbaImage,
    actual: &RgbaImage,
    bands: u32,
) -> Result<Vec<BandDiff>, ParityError> {
    let diff = compare_images(expected, actual)?;
    let bands = bands.max(1);
    let mut out = Vec::new();
    for band in 0..bands {
        let y0 = band * diff.height / bands;
        let y1 = (band + 1) * diff.height / bands;
        let mut different_pixels = 0u64;
        for y in y0..y1 {
            for x in 0..diff.width {
                if expected.pixel(x, y) != actual.pixel(x, y) {
                    different_pixels += 1;
                }
            }
        }
        let total_pixels = u64::from(y1 - y0) * u64::from(diff.width);
        out.push(BandDiff {
            y: y0,
            height: y1 - y0,
            different_pixels,
            total_pixels,
        });
    }
    Ok(out)
}

/// Accepted difference limits.
///
/// The default is strict: only identical pixels pass.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tolerance {
    /// Maximum number of differing pixels.
    pub max_different_pixels: u64,
    /// Maximum single-channel delta.
    pub max_channel_delta: u8,
}

/// Compares two images of equal size.
pub fn compare_images(expected: &RgbaImage, actual: &RgbaImage) -> Result<ImageDiff, ParityError> {
    if (expected.width, expected.height) != (actual.width, actual.height) {
        return Err(ParityError::ImageSize(
            (expected.width, expected.height),
            (actual.width, actual.height),
        ));
    }
    let mut different_pixels = 0u64;
    let mut max_channel_delta = 0u8;
    let mut sum_delta = 0u64;
    let (mut min_x, mut min_y) = (u32::MAX, u32::MAX);
    let (mut max_x, mut max_y) = (0u32, 0u32);
    for y in 0..expected.height {
        for x in 0..expected.width {
            let reference = expected.pixel(x, y);
            let rendered = actual.pixel(x, y);
            let mut delta = 0u8;
            for channel in 0..4 {
                let difference = reference[channel].abs_diff(rendered[channel]);
                delta = delta.max(difference);
                sum_delta += u64::from(difference);
            }
            if delta > 0 {
                different_pixels += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
            max_channel_delta = max_channel_delta.max(delta);
        }
    }
    let total_pixels = u64::from(expected.width) * u64::from(expected.height);
    let mean_channel_delta = if total_pixels == 0 {
        0.0
    } else {
        sum_delta as f64 / (total_pixels as f64 * 4.0)
    };
    Ok(ImageDiff {
        width: expected.width,
        height: expected.height,
        different_pixels,
        total_pixels,
        max_channel_delta,
        mean_channel_delta,
        bounds: (different_pixels > 0).then(|| DiffBounds {
            x: min_x,
            y: min_y,
            width: max_x - min_x + 1,
            height: max_y - min_y + 1,
        }),
    })
}

/// Builds a diff heatmap: unchanged pixels stay dim, differences turn red.
pub fn diff_image(expected: &RgbaImage, actual: &RgbaImage) -> Result<RgbaImage, ParityError> {
    if (expected.width, expected.height) != (actual.width, actual.height) {
        return Err(ParityError::ImageSize(
            (expected.width, expected.height),
            (actual.width, actual.height),
        ));
    }
    let mut out = RgbaImage::new(expected.width, expected.height, [16, 16, 16, 255]);
    for y in 0..expected.height {
        for x in 0..expected.width {
            let reference = expected.pixel(x, y);
            let rendered = actual.pixel(x, y);
            let delta = (0..4)
                .map(|channel| reference[channel].abs_diff(rendered[channel]))
                .max()
                .unwrap_or(0);
            if delta > 0 {
                out.set_pixel(x, y, [delta.max(64), 0, 0, 255]);
            }
        }
    }
    Ok(out)
}

/// One differing tile between two worlds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileDifference {
    /// Tile X.
    pub x: usize,
    /// Tile Y.
    pub y: usize,
    /// Reference tile.
    pub expected: Tile,
    /// Actual tile.
    pub actual: Tile,
}

impl TileDifference {
    /// Human-readable summary of the differing fields.
    #[must_use]
    pub fn describe(&self) -> String {
        let expected = self.expected;
        let actual = self.actual;
        let mut out = String::new();
        if expected.active != actual.active {
            let _ = write!(out, "active {}->{} ", expected.active, actual.active);
        }
        if expected.block != actual.block {
            let _ = write!(out, "block {}->{} ", expected.block, actual.block);
        }
        if expected.wall != actual.wall {
            let _ = write!(out, "wall {}->{} ", expected.wall, actual.wall);
        }
        if (expected.frame_x, expected.frame_y) != (actual.frame_x, actual.frame_y) {
            let _ = write!(
                out,
                "frame ({},{})->({},{}) ",
                expected.frame_x, expected.frame_y, actual.frame_x, actual.frame_y
            );
        }
        if expected.liquid != actual.liquid || expected.liquid_kind != actual.liquid_kind {
            let _ = write!(
                out,
                "liquid {:?} {}->{:?} {} ",
                expected.liquid_kind, expected.liquid, actual.liquid_kind, actual.liquid
            );
        }
        if (expected.block_paint, expected.wall_paint) != (actual.block_paint, actual.wall_paint) {
            let _ = write!(
                out,
                "paint ({},{})->({},{}) ",
                expected.block_paint, expected.wall_paint, actual.block_paint, actual.wall_paint
            );
        }
        if expected.flags != actual.flags {
            let _ = write!(out, "flags {:#x}->{:#x} ", expected.flags, actual.flags);
        }
        out.trim_end().to_string()
    }
}

/// Result of comparing two world files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldDiff {
    /// Total tiles compared.
    pub tiles: u64,
    /// Number of differing tiles, including those beyond the sample limit.
    pub different_tiles: u64,
    /// First differences, up to the requested limit.
    pub samples: Vec<TileDifference>,
    /// Whether `samples` stopped before every difference was collected.
    pub truncated: bool,
}

impl WorldDiff {
    /// Whether the worlds match exactly.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.different_tiles == 0
    }
}

/// Compares the tile grids of two `.wld` files, collecting up to `max_samples`.
pub fn compare_worlds(
    expected: &Path,
    actual: &Path,
    max_samples: usize,
) -> Result<WorldDiff, ParityError> {
    let expected_world = WorldFile::parse(&std::fs::read(expected)?)?;
    let actual_world = WorldFile::parse(&std::fs::read(actual)?)?;
    let expected_tiles = expected_world.tiles()?;
    let actual_tiles = actual_world.tiles()?;
    if (expected_tiles.width(), expected_tiles.height())
        != (actual_tiles.width(), actual_tiles.height())
    {
        return Err(ParityError::WorldSize(
            (expected_tiles.width(), expected_tiles.height()),
            (actual_tiles.width(), actual_tiles.height()),
        ));
    }
    let mut different_tiles = 0u64;
    let mut samples = Vec::new();
    for y in 0..expected_tiles.height() {
        for x in 0..expected_tiles.width() {
            let reference = expected_tiles.tile(x, y).copied().unwrap_or_default();
            let rendered = actual_tiles.tile(x, y).copied().unwrap_or_default();
            if reference == rendered {
                continue;
            }
            different_tiles += 1;
            if samples.len() < max_samples {
                samples.push(TileDifference {
                    x,
                    y,
                    expected: reference,
                    actual: rendered,
                });
            }
        }
    }
    Ok(WorldDiff {
        tiles: expected_tiles.width() as u64 * expected_tiles.height() as u64,
        different_tiles,
        truncated: different_tiles > samples.len() as u64,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image() -> RgbaImage {
        RgbaImage::new(4, 3, [10, 20, 30, 255])
    }

    #[test]
    fn identical_images_pass_strict_tolerance() {
        let diff = compare_images(&image(), &image()).unwrap();
        assert_eq!(diff.different_pixels, 0);
        assert_eq!(diff.bounds, None);
        assert!(diff.passes(Tolerance::default()));
    }

    #[test]
    fn one_changed_pixel_is_located() {
        let expected = image();
        let mut actual = image();
        actual.set_pixel(2, 1, [10, 20, 40, 255]);
        let diff = compare_images(&expected, &actual).unwrap();
        assert_eq!(diff.different_pixels, 1);
        assert_eq!(diff.max_channel_delta, 10);
        assert_eq!(
            diff.bounds,
            Some(DiffBounds {
                x: 2,
                y: 1,
                width: 1,
                height: 1
            })
        );
        assert!(!diff.passes(Tolerance::default()));
        assert!(diff.passes(Tolerance {
            max_different_pixels: 1,
            max_channel_delta: 10,
        }));
    }

    #[test]
    fn bands_localize_differences() {
        let expected = RgbaImage::new(4, 8, [0, 0, 0, 255]);
        let mut actual = expected.clone();
        actual.set_pixel(2, 6, [255, 255, 255, 255]);
        let bands = band_diffs(&expected, &actual, 2).unwrap();
        assert_eq!(bands.len(), 2);
        assert_eq!(bands[0].different_pixels, 0);
        assert_eq!(bands[1].different_pixels, 1);
        assert_eq!(bands[1].y, 4);
        assert_eq!(bands[1].height, 4);
        assert!((bands[1].fraction() - 1.0 / 16.0).abs() < f64::EPSILON);
    }

    #[test]
    fn mismatched_sizes_are_rejected() {
        let small = RgbaImage::new(2, 2, [0, 0, 0, 255]);
        assert!(matches!(
            compare_images(&image(), &small),
            Err(ParityError::ImageSize((4, 3), (2, 2)))
        ));
    }

    #[test]
    fn diff_image_marks_changed_pixels() {
        let expected = image();
        let mut actual = image();
        actual.set_pixel(0, 0, [255, 255, 255, 255]);
        let heatmap = diff_image(&expected, &actual).unwrap();
        // The heatmap intensity is the largest channel delta (245 here).
        assert_eq!(heatmap.pixel(0, 0), [245, 0, 0, 255]);
        assert_eq!(heatmap.pixel(1, 0), [16, 16, 16, 255]);
    }

    #[test]
    fn png_bytes_roundtrip() {
        let mut original = image();
        original.set_pixel(1, 2, [1, 2, 3, 4]);
        let bytes = original.to_png_bytes().unwrap();
        assert_eq!(RgbaImage::from_png_bytes(&bytes).unwrap(), original);
    }

    #[test]
    fn a_world_differs_from_its_edited_copy() {
        let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
            eprintln!("skipping a_world_differs_from_its_edited_copy: TERRARIA_WORLD not set");
            return;
        };
        let path = std::path::PathBuf::from(path);
        let bytes = std::fs::read(&path).unwrap();
        let mut world = WorldFile::parse(&bytes).unwrap();
        let mut tiles = world.tiles().unwrap();
        let index = tiles
            .tiles()
            .iter()
            .position(Tile::is_active)
            .expect("an active tile");
        let height = tiles.height();
        let (x, y) = (index / height, index % height);
        let mut edited = tiles.tile(x, y).copied().unwrap();
        edited.block = u16::from(edited.block != 1);
        assert!(tiles.set_tile(x, y, edited));
        world.set_tiles(&tiles).unwrap();
        let edited_path = std::env::temp_dir().join("terraria-parity-edited.wld");
        std::fs::write(&edited_path, world.to_bytes().unwrap()).unwrap();

        let same = compare_worlds(&path, &path, 10).unwrap();
        assert!(same.passes());
        let diff = compare_worlds(&path, &edited_path, 10).unwrap();
        assert_eq!(diff.different_tiles, 1);
        assert_eq!((diff.samples[0].x, diff.samples[0].y), (x, y));
        assert_ne!(diff.samples[0].describe().len(), 0);
        let _ = std::fs::remove_file(edited_path);
    }
}
