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
    /// Sum of absolute channel differences in the band.
    pub channel_delta_sum: u64,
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

    /// Mean absolute channel difference in the band, `0..=255`.
    #[must_use]
    pub fn mean_channel_delta(&self) -> f64 {
        if self.total_pixels == 0 {
            0.0
        } else {
            self.channel_delta_sum as f64 / (self.total_pixels as f64 * 4.0)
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
        let mut channel_delta_sum = 0u64;
        for y in y0..y1 {
            for x in 0..diff.width {
                let reference = expected.pixel(x, y);
                let rendered = actual.pixel(x, y);
                if reference != rendered {
                    different_pixels += 1;
                }
                for channel in 0..4 {
                    channel_delta_sum += u64::from(reference[channel].abs_diff(rendered[channel]));
                }
            }
        }
        let total_pixels = u64::from(y1 - y0) * u64::from(diff.width);
        out.push(BandDiff {
            y: y0,
            height: y1 - y0,
            different_pixels,
            total_pixels,
            channel_delta_sum,
        });
    }
    Ok(out)
}

/// Resamples `image` by `scale` with bilinear filtering.
///
/// The original draws several background layers scaled, so matching them
/// needs the template at the same scale.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn scale_image(image: &RgbaImage, scale: f32) -> RgbaImage {
    if !scale.is_finite() || scale <= 0.0 || (scale - 1.0).abs() < f32::EPSILON {
        return image.clone();
    }
    let width = ((image.width as f32 * scale).round() as u32).max(1);
    let height = ((image.height as f32 * scale).round() as u32).max(1);
    let mut out = RgbaImage::new(width, height, [0, 0, 0, 0]);
    for y in 0..height {
        for x in 0..width {
            let sx = (x as f32 + 0.5) / scale - 0.5;
            let sy = (y as f32 + 0.5) / scale - 0.5;
            let x0 = sx.floor().max(0.0) as u32;
            let y0 = sy.floor().max(0.0) as u32;
            let x1 = (x0 + 1).min(image.width - 1);
            let y1 = (y0 + 1).min(image.height - 1);
            let fx = (sx - x0 as f32).clamp(0.0, 1.0);
            let fy = (sy - y0 as f32).clamp(0.0, 1.0);
            let mut pixel = [0u8; 4];
            for (channel, out) in pixel.iter_mut().enumerate() {
                let top = f32::from(image.pixel(x0, y0)[channel]) * (1.0 - fx)
                    + f32::from(image.pixel(x1, y0)[channel]) * fx;
                let bottom = f32::from(image.pixel(x0, y1)[channel]) * (1.0 - fx)
                    + f32::from(image.pixel(x1, y1)[channel]) * fx;
                let value = top * (1.0 - fy) + bottom * fy;
                *out = value.round().clamp(0.0, 255.0) as u8;
            }
            out.set_pixel(x, y, pixel);
        }
    }
    out
}

/// One place where a template patch matches a reference image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Match {
    /// Left edge of the patch in the reference.
    pub x: u32,
    /// Top edge of the patch in the reference.
    pub y: u32,
    /// Zero-mean normalized cross-correlation, `-1..=1`.
    pub score: f64,
}

/// Luminance of one RGBA pixel in `0..=255`.
fn luminance(pixel: [u8; 4]) -> f64 {
    f64::from(pixel[0]).mul_add(
        0.299,
        f64::from(pixel[1]).mul_add(0.587, f64::from(pixel[2]) * 0.114),
    )
}

/// Zero-mean normalized cross-correlation of a reference window with a
/// centered template patch.
fn zncc(reference: &RgbaImage, x0: u32, y0: u32, patch: u32, centered: &[f64], norm: f64) -> f64 {
    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    let mut dot = 0.0;
    let mut index = 0;
    for y in y0..y0 + patch {
        for x in x0..x0 + patch {
            let value = luminance(reference.pixel(x, y));
            sum += value;
            sum_sq += value * value;
            dot += value * centered[index];
            index += 1;
        }
    }
    let count = f64::from(patch) * f64::from(patch);
    let mean = sum / count;
    let variance = sum_sq - sum * mean;
    if variance <= 0.0 || norm == 0.0 {
        return 0.0;
    }
    dot / (variance.sqrt() * norm)
}

/// Top-left corner of the `patch`-sized window of `template` with the largest
/// luminance variance, scanning candidates every 8 pixels.
fn most_textured_patch(template: &RgbaImage, patch: u32) -> (u32, u32) {
    let max_x = template.width - patch;
    let max_y = template.height - patch;
    let count = f64::from(patch) * f64::from(patch);
    let mut best = (0, 0);
    let mut best_variance = f64::NEG_INFINITY;
    let mut y0 = 0;
    while y0 <= max_y {
        let mut x0 = 0;
        while x0 <= max_x {
            let mut sum = 0.0;
            let mut sum_sq = 0.0;
            for y in 0..patch {
                for x in 0..patch {
                    let value = luminance(template.pixel(x0 + x, y0 + y));
                    sum += value;
                    sum_sq += value * value;
                }
            }
            let variance = sum_sq - sum * sum / count;
            if variance > best_variance {
                best_variance = variance;
                best = (x0, y0);
            }
            x0 += 8;
        }
        y0 += 8;
    }
    best
}

/// Searches `reference` for the most textured patch of `template`.
///
/// Uses zero-mean normalized cross-correlation on luminance, which is
/// invariant to the brightness and tint a background layer is drawn with. The
/// coarse pass runs with `step` pixels and the best hit is refined to one-pixel
/// precision. Returns the best `limit` matches, highest score first.
#[must_use]
pub fn locate_template(
    reference: &RgbaImage,
    template: &RgbaImage,
    patch: u32,
    step: u32,
    limit: usize,
) -> Vec<Match> {
    let patch = patch.min(template.width).min(template.height);
    if patch < 8 || limit == 0 {
        return Vec::new();
    }
    // A flat patch cannot be located, so use the most textured window.
    let (patch_x, patch_y) = most_textured_patch(template, patch);
    let mut samples = Vec::with_capacity((patch * patch) as usize);
    for y in 0..patch {
        for x in 0..patch {
            samples.push(luminance(template.pixel(patch_x + x, patch_y + y)));
        }
    }
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let centered: Vec<f64> = samples.iter().map(|sample| sample - mean).collect();
    let norm = centered
        .iter()
        .map(|value| value * value)
        .sum::<f64>()
        .sqrt();
    if norm == 0.0 {
        return Vec::new();
    }
    let max_x = reference.width.saturating_sub(patch);
    let max_y = reference.height.saturating_sub(patch);
    let step = step.max(1);
    let mut coarse = Vec::new();
    let mut y = 0;
    while y <= max_y {
        let mut x = 0;
        while x <= max_x {
            coarse.push((zncc(reference, x, y, patch, &centered, norm), x, y));
            x += step;
        }
        y += step;
    }
    coarse.sort_by(|a, b| b.0.total_cmp(&a.0));
    let Some(&(_, best_x, best_y)) = coarse.first() else {
        return Vec::new();
    };
    let mut refined = Vec::new();
    for y in best_y.saturating_sub(step - 1)..=(best_y + step - 1).min(max_y) {
        for x in best_x.saturating_sub(step - 1)..=(best_x + step - 1).min(max_x) {
            refined.push(Match {
                x,
                y,
                score: zncc(reference, x, y, patch, &centered, norm),
            });
        }
    }
    refined.sort_by(|a, b| b.score.total_cmp(&a.score));
    refined.truncate(limit);
    refined
}

/// Top-left where `template` is placed when its most textured patch sits at
/// `(x, y)`.
///
/// The result can be negative: a layer may extend past the top or left edge of
/// the capture.
#[must_use]
pub fn placement(template: &RgbaImage, x: u32, y: u32, patch: u32) -> Option<(i64, i64)> {
    let patch = patch.min(template.width).min(template.height);
    if patch < 8 {
        return None;
    }
    let (patch_x, patch_y) = most_textured_patch(template, patch);
    Some((
        i64::from(x) - i64::from(patch_x),
        i64::from(y) - i64::from(patch_y),
    ))
}

/// Correlation between the whole opaque part of `template` and `reference`
/// when the template's most textured patch is placed at `(x, y)`.
///
/// A background layer that is really drawn scores high over the whole
/// texture; a coincidental single-patch match does not. Only the part of the
/// template inside the reference is compared, so layers that extend past the
/// capture still score. Returns the Pearson correlation of luminance in
/// `-1..=1`, or `0.0` when nothing overlaps or there are no opaque pixels.
#[must_use]
pub fn full_score(reference: &RgbaImage, template: &RgbaImage, x: u32, y: u32, patch: u32) -> f64 {
    let Some((left, top)) = placement(template, x, y, patch) else {
        return 0.0;
    };
    full_score_at(reference, template, left, top)
}

/// Correlation between the whole opaque part of `template` and `reference`
/// when the template's top-left corner is at `(left, top)`.
///
/// Coordinates may be negative; only the overlapping part is compared.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn full_score_at(reference: &RgbaImage, template: &RgbaImage, left: i64, top: i64) -> f64 {
    let mut pairs = Vec::new();
    for ty in 0..template.height {
        for tx in 0..template.width {
            let pixel = template.pixel(tx, ty);
            if pixel[3] < 32 {
                continue;
            }
            let rx = left + i64::from(tx);
            let ry = top + i64::from(ty);
            if rx < 0
                || ry < 0
                || rx >= i64::from(reference.width)
                || ry >= i64::from(reference.height)
            {
                continue;
            }
            pairs.push((
                luminance(reference.pixel(rx as u32, ry as u32)),
                luminance(pixel),
            ));
        }
    }
    let count = pairs.len() as f64;
    if count == 0.0 {
        return 0.0;
    }
    let mut sum_r = 0.0;
    let mut sum_t = 0.0;
    for (r, t) in &pairs {
        sum_r += r;
        sum_t += t;
    }
    let (mean_r, mean_t) = (sum_r / count, sum_t / count);
    let (mut cov, mut var_r, mut var_t) = (0.0, 0.0, 0.0);
    for (r, t) in &pairs {
        let dr = r - mean_r;
        let dt = t - mean_t;
        cov += dr * dt;
        var_r += dr * dr;
        var_t += dt * dt;
    }
    if var_r <= 0.0 || var_t <= 0.0 {
        return 0.0;
    }
    cov / (var_r.sqrt() * var_t.sqrt())
}

/// A rectangular region of an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl Rect {
    /// Parses `x,y,width,height`.
    #[must_use]
    pub fn parse(spec: &str) -> Option<Self> {
        let mut parts = spec.split(',');
        let mut next = || parts.next()?.trim().parse::<u32>().ok();
        let rect = Self {
            x: next()?,
            y: next()?,
            width: next()?,
            height: next()?,
        };
        if parts.next().is_some() || rect.width == 0 || rect.height == 0 {
            return None;
        }
        Some(rect)
    }
}

/// Copies `expected` into `actual` inside `rect`, excluding it from comparison.
///
/// Used to keep known entity regions (the player sprite, for example) out of a
/// world-only comparison. The exclusion is explicit and reported by the caller.
pub fn ignore_region(expected: &RgbaImage, actual: &mut RgbaImage, rect: Rect) {
    let width = expected.width.min(actual.width);
    let height = expected.height.min(actual.height);
    for y in rect.y..rect.y.saturating_add(rect.height).min(height) {
        for x in rect.x..rect.x.saturating_add(rect.width).min(width) {
            actual.set_pixel(x, y, expected.pixel(x, y));
        }
    }
}

/// One connected region of differing pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiffRegion {
    /// Left edge of the bounding box.
    pub x: u32,
    /// Top edge of the bounding box.
    pub y: u32,
    /// Bounding-box width.
    pub width: u32,
    /// Bounding-box height.
    pub height: u32,
    /// Differing pixels inside the bounding box.
    pub pixels: u64,
    /// Mean reference color, display RGB in `0..=255`.
    pub reference_color: [f32; 3],
    /// Mean actual color, display RGB in `0..=255`.
    pub actual_color: [f32; 3],
    /// Signed mean channel difference (reference minus actual): positive means
    /// our frame is darker than the original.
    pub bias: [f32; 3],
    /// Mean absolute RGB channel difference.
    pub mean_delta: f64,
}

impl DiffRegion {
    /// Share of the bounding box covered by differing pixels, `0..=1`.
    #[must_use]
    pub fn fill(&self) -> f64 {
        let area = f64::from(self.width) * f64::from(self.height);
        if area == 0.0 {
            0.0
        } else {
            self.pixels as f64 / area
        }
    }
}

impl std::fmt::Display for DiffRegion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "region {},{} {}x{} ({:.1}% filled, {} px): reference [{:.0},{:.0},{:.0}], actual [{:.0},{:.0},{:.0}], bias [{:+.0},{:+.0},{:+.0}], mean {:.2}",
            self.x,
            self.y,
            self.width,
            self.height,
            self.fill() * 100.0,
            self.pixels,
            self.reference_color[0],
            self.reference_color[1],
            self.reference_color[2],
            self.actual_color[0],
            self.actual_color[1],
            self.actual_color[2],
            self.bias[0],
            self.bias[1],
            self.bias[2],
            self.mean_delta,
        )
    }
}

/// Finds connected regions of differing pixels, largest first.
///
/// Pixels are 4-connected. Each region reports its bounding box, fill ratio
/// and the mean colors of both images, which describes the shape and the
/// color of a difference without looking at either image.
pub fn diff_regions(
    expected: &RgbaImage,
    actual: &RgbaImage,
    limit: usize,
) -> Result<Vec<DiffRegion>, ParityError> {
    if (expected.width, expected.height) != (actual.width, actual.height) {
        return Err(ParityError::ImageSize(
            (expected.width, expected.height),
            (actual.width, actual.height),
        ));
    }
    let width = expected.width as usize;
    let height = expected.height as usize;
    let differs = |index: usize| {
        let x = (index % width) as u32;
        let y = (index / width) as u32;
        expected.pixel(x, y) != actual.pixel(x, y)
    };
    let mut visited = vec![false; width * height];
    let mut regions = Vec::new();
    for start in 0..width * height {
        if visited[start] || !differs(start) {
            continue;
        }
        visited[start] = true;
        let mut stack = vec![start];
        let (mut min_x, mut min_y) = (usize::MAX, usize::MAX);
        let (mut max_x, mut max_y) = (0usize, 0usize);
        let mut pixels = 0u64;
        let mut reference_sum = [0u64; 3];
        let mut actual_sum = [0u64; 3];
        let mut delta_sum = 0u64;
        while let Some(index) = stack.pop() {
            let x = index % width;
            let y = index / width;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
            pixels += 1;
            let reference = expected.pixel(x as u32, y as u32);
            let rendered = actual.pixel(x as u32, y as u32);
            for channel in 0..3 {
                reference_sum[channel] += u64::from(reference[channel]);
                actual_sum[channel] += u64::from(rendered[channel]);
                delta_sum += u64::from(reference[channel].abs_diff(rendered[channel]));
            }
            let mut visit = |nx: usize, ny: usize, stack: &mut Vec<usize>| {
                let next = ny * width + nx;
                if !visited[next] && differs(next) {
                    visited[next] = true;
                    stack.push(next);
                }
            };
            if x > 0 {
                visit(x - 1, y, &mut stack);
            }
            if x + 1 < width {
                visit(x + 1, y, &mut stack);
            }
            if y > 0 {
                visit(x, y - 1, &mut stack);
            }
            if y + 1 < height {
                visit(x, y + 1, &mut stack);
            }
        }
        let count = pixels as f32;
        regions.push(DiffRegion {
            x: min_x as u32,
            y: min_y as u32,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
            pixels,
            reference_color: [
                reference_sum[0] as f32 / count,
                reference_sum[1] as f32 / count,
                reference_sum[2] as f32 / count,
            ],
            actual_color: [
                actual_sum[0] as f32 / count,
                actual_sum[1] as f32 / count,
                actual_sum[2] as f32 / count,
            ],
            bias: [
                (reference_sum[0] as f32 - actual_sum[0] as f32) / count,
                (reference_sum[1] as f32 - actual_sum[1] as f32) / count,
                (reference_sum[2] as f32 - actual_sum[2] as f32) / count,
            ],
            mean_delta: delta_sum as f64 / (f64::from(count) * 3.0),
        });
    }
    regions.sort_by_key(|region| std::cmp::Reverse(region.pixels));
    regions.truncate(limit);
    Ok(regions)
}

/// Best translation of one image relative to another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alignment {
    /// Horizontal offset added to reference coordinates when sampling.
    pub dx: i32,
    /// Vertical offset added to reference coordinates when sampling.
    pub dy: i32,
    /// Mean absolute channel difference at that shift (`0..=255`).
    pub mean_delta: f64,
}

/// Searches the integer shift of `actual` that best matches `expected` inside
/// `region` (x, y, width, height).
///
/// A coarse pass every 4 pixels is refined to single pixels. The shift is
/// applied to the actual image: `expected(x, y) ~ actual(x + dx, y + dy)`.
pub fn best_alignment(
    expected: &RgbaImage,
    actual: &RgbaImage,
    region: (u32, u32, u32, u32),
    max_shift: (i32, i32),
    mask: Option<&RgbaImage>,
) -> Result<Alignment, ParityError> {
    if (expected.width, expected.height) != (actual.width, actual.height) {
        return Err(ParityError::ImageSize(
            (expected.width, expected.height),
            (actual.width, actual.height),
        ));
    }
    if let Some(mask) = mask
        && (mask.width, mask.height) != (actual.width, actual.height)
    {
        return Err(ParityError::ImageSize(
            (mask.width, mask.height),
            (actual.width, actual.height),
        ));
    }
    let (region_x, region_y, region_width, region_height) = region;
    let region_x = region_x.min(expected.width);
    let region_y = region_y.min(expected.height);
    let region_width = region_width.min(expected.width - region_x);
    let region_height = region_height.min(expected.height - region_y);
    if region_width == 0 || region_height == 0 {
        return Ok(Alignment {
            dx: 0,
            dy: 0,
            mean_delta: f64::MAX,
        });
    }
    let score = |dx: i32, dy: i32| -> f64 {
        let mut sum = 0u64;
        let mut count = 0u64;
        for y in (region_y..region_y + region_height).step_by(4) {
            for x in (region_x..region_x + region_width).step_by(4) {
                let sample_x = i64::from(x) + i64::from(dx);
                let sample_y = i64::from(y) + i64::from(dy);
                if sample_x < 0
                    || sample_y < 0
                    || sample_x >= i64::from(actual.width)
                    || sample_y >= i64::from(actual.height)
                {
                    continue;
                }
                if let Some(mask) = mask
                    && mask.pixel(sample_x as u32, sample_y as u32)[3] == 0
                {
                    continue;
                }
                let reference = expected.pixel(x, y);
                let moved = actual.pixel(sample_x as u32, sample_y as u32);
                for channel in 0..4 {
                    sum += u64::from(reference[channel].abs_diff(moved[channel]));
                    count += 1;
                }
            }
        }
        if count == 0 {
            f64::MAX
        } else {
            sum as f64 / count as f64
        }
    };
    let mut best = (0, 0, f64::MAX);
    for dx in (-max_shift.0..=max_shift.0).step_by(4) {
        for dy in (-max_shift.1..=max_shift.1).step_by(4) {
            let value = score(dx, dy);
            if value < best.2 {
                best = (dx, dy, value);
            }
        }
    }
    let (coarse_x, coarse_y) = (best.0, best.1);
    for dx in (coarse_x - 3)..=(coarse_x + 3) {
        for dy in (coarse_y - 3)..=(coarse_y + 3) {
            let value = score(dx, dy);
            if value < best.2 {
                best = (dx, dy, value);
            }
        }
    }
    Ok(Alignment {
        dx: best.0,
        dy: best.1,
        mean_delta: best.2,
    })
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
    fn template_matching_recovers_a_known_placement() {
        let mut reference = RgbaImage::new(80, 60, [10, 10, 20, 255]);
        let mut template = RgbaImage::new(16, 16, [0, 0, 0, 255]);
        for y in 0u32..16 {
            for x in 0u32..16 {
                let value =
                    x.wrapping_mul(73)
                        .wrapping_add(y.wrapping_mul(151))
                        .wrapping_add(x.wrapping_mul(y).wrapping_mul(37)) as u8;
                template.set_pixel(
                    x,
                    y,
                    [value, value.wrapping_mul(3), value.wrapping_add(40), 255],
                );
            }
        }
        for y in 0..16 {
            for x in 0..16 {
                reference.set_pixel(10 + x, 20 + y, template.pixel(x, y));
            }
        }
        let hits = locate_template(&reference, &template, 16, 2, 3);
        let Some(best) = hits.first().copied() else {
            panic!("expected a match, got none");
        };
        assert_eq!((best.x, best.y), (10, 20));
        assert!(best.score > 0.99, "{best:?}");
    }

    #[test]
    fn scaling_resamples_the_image() {
        let image = image();
        let same = scale_image(&image, 1.0);
        assert_eq!((same.width(), same.height()), (4, 3));
        let doubled = scale_image(&image, 2.0);
        assert_eq!((doubled.width(), doubled.height()), (8, 6));
        let halved = scale_image(&image, 0.5);
        assert_eq!((halved.width(), halved.height()), (2, 2));
    }

    #[test]
    fn the_full_score_rejects_coincidental_matches() {
        let mut reference = RgbaImage::new(80, 60, [10, 10, 20, 255]);
        let mut template = RgbaImage::new(16, 16, [0, 0, 0, 255]);
        for y in 0u32..16 {
            for x in 0u32..16 {
                let value =
                    x.wrapping_mul(73)
                        .wrapping_add(y.wrapping_mul(151))
                        .wrapping_add(x.wrapping_mul(y).wrapping_mul(37)) as u8;
                template.set_pixel(
                    x,
                    y,
                    [value, value.wrapping_mul(3), value.wrapping_add(40), 255],
                );
            }
        }
        for y in 0..16 {
            for x in 0..16 {
                reference.set_pixel(10 + x, 20 + y, template.pixel(x, y));
            }
        }
        // The whole texture matches where it was placed.
        let exact = full_score(&reference, &template, 10, 20, 16);
        assert!(exact > 0.99, "{exact}");
        // The explicit top-left form agrees.
        assert!((full_score_at(&reference, &template, 10, 20) - exact).abs() < f64::EPSILON);
        // A shifted placement only shares the background.
        let shifted = full_score(&reference, &template, 40, 20, 16);
        assert!(shifted < 0.5, "{shifted}");
        // A placement that only overlaps flat background scores ~zero.
        assert!(full_score(&reference, &template, 75, 20, 16) < 0.01);
    }

    #[test]
    fn ignored_regions_stop_counting() {
        let expected = RgbaImage::new(8, 8, [0, 0, 0, 255]);
        let mut actual = expected.clone();
        actual.set_pixel(3, 3, [255, 255, 255, 255]);
        assert_eq!(
            compare_images(&expected, &actual).unwrap().different_pixels,
            1
        );
        let rect = Rect::parse("2,2,4,4").unwrap();
        assert_eq!((rect.x, rect.y, rect.width, rect.height), (2, 2, 4, 4));
        ignore_region(&expected, &mut actual, rect);
        assert_eq!(
            compare_images(&expected, &actual).unwrap().different_pixels,
            0
        );
        // Malformed or empty specs are rejected.
        assert_eq!(Rect::parse("1,2,3"), None);
        assert_eq!(Rect::parse("1,2,0,4"), None);
        assert_eq!(Rect::parse("1,2,3,4,5"), None);
    }

    #[test]
    fn regions_describe_shape_and_color() {
        let expected = RgbaImage::new(16, 16, [0, 0, 0, 255]);
        let mut actual = expected.clone();
        // A 2x2 block at (1, 1) and a single pixel at (10, 8).
        for y in 1..3 {
            for x in 1..3 {
                actual.set_pixel(x, y, [200, 100, 50, 255]);
            }
        }
        actual.set_pixel(10, 8, [0, 0, 80, 255]);
        let regions = diff_regions(&expected, &actual, 8).unwrap();
        assert_eq!(regions.len(), 2);
        let block = regions[0];
        assert_eq!((block.x, block.y, block.width, block.height), (1, 1, 2, 2));
        assert_eq!(block.pixels, 4);
        assert!((block.fill() - 1.0).abs() < f64::EPSILON);
        assert!((block.reference_color[0] - 0.0).abs() < f32::EPSILON);
        assert!((block.actual_color[0] - 200.0).abs() < f32::EPSILON);
        // Reference is black, so the bias is the negated actual color.
        assert!((block.bias[0] + 200.0).abs() < f32::EPSILON);
        assert!((block.bias[1] + 100.0).abs() < f32::EPSILON);
        let dot = regions[1];
        assert_eq!((dot.x, dot.y, dot.width, dot.height), (10, 8, 1, 1));
        assert_eq!(dot.pixels, 1);
        // Limiting keeps only the largest region.
        assert_eq!(diff_regions(&expected, &actual, 1).unwrap().len(), 1);
    }

    #[test]
    fn alignment_recovers_a_shift() {
        let mut expected = RgbaImage::new(64, 64, [0, 0, 0, 255]);
        for y in 20..30 {
            for x in 20..30 {
                expected.set_pixel(x, y, [255, 255, 255, 255]);
            }
        }
        let mut actual = RgbaImage::new(64, 64, [0, 0, 0, 255]);
        for y in 22..32 {
            for x in 26..36 {
                actual.set_pixel(x, y, [255, 255, 255, 255]);
            }
        }
        // The actual square sits at +6/+2, so sampling it there aligns.
        let alignment = best_alignment(&expected, &actual, (0, 0, 64, 64), (12, 12), None).unwrap();
        assert_eq!((alignment.dx, alignment.dy), (6, 2));
        assert!(alignment.mean_delta < 2.0);

        // With a mask over the actual square the same shift is found.
        let mut mask = RgbaImage::new(64, 64, [0, 0, 0, 0]);
        for y in 22..32 {
            for x in 26..36 {
                mask.set_pixel(x, y, [255, 255, 255, 255]);
            }
        }
        let masked =
            best_alignment(&expected, &actual, (0, 0, 64, 64), (12, 12), Some(&mask)).unwrap();
        // Masked to the square, some shift matches it exactly.
        assert_eq!(masked.mean_delta, 0.0);

        // An empty mask leaves nothing to compare.
        let empty = RgbaImage::new(64, 64, [0, 0, 0, 0]);
        let none =
            best_alignment(&expected, &actual, (0, 0, 64, 64), (12, 12), Some(&empty)).unwrap();
        assert_eq!(none.mean_delta, f64::MAX);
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
