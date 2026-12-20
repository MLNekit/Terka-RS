//! `Texture2D` asset decoding.
//!
//! XNA stores a texture as: `i32` surface format, `i32` width, `i32` height,
//! `i32` mip count, then for every mip level `i32` byte size followed by the
//! pixels. Block-compressed formats (DXT) store 4x4 blocks in row-major order.

use super::reader::ByteReader;
use super::{Xnb, XnbError};

/// Largest accepted texture dimension; Terraria's biggest sheets are far below.
const MAX_DIMENSION: i32 = 16_384;
/// Largest accepted mip count.
const MAX_MIPS: i32 = 32;

/// Pixel format of a `Texture2D` (the subset of XNA's `SurfaceFormat` we decode).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceFormat {
    /// 32-bit RGBA.
    Color,
    /// 16-bit BGR, 5/6/5 bits.
    Bgr565,
    /// 16-bit BGRA, 5/5/5/1 bits.
    Bgra5551,
    /// 16-bit BGRA, 4 bits per channel.
    Bgra4444,
    /// BC1 / DXT1.
    Dxt1,
    /// BC2 / DXT3.
    Dxt3,
    /// BC3 / DXT5.
    Dxt5,
}

impl SurfaceFormat {
    /// Maps XNA's raw enum value, returning `None` for formats we do not decode.
    #[must_use]
    pub fn from_raw(raw: i32) -> Option<Self> {
        match raw {
            0 => Some(Self::Color),
            1 => Some(Self::Bgr565),
            2 => Some(Self::Bgra5551),
            3 => Some(Self::Bgra4444),
            4 => Some(Self::Dxt1),
            5 => Some(Self::Dxt3),
            6 => Some(Self::Dxt5),
            _ => None,
        }
    }

    /// XNA's raw enum value.
    #[must_use]
    pub fn raw(self) -> i32 {
        match self {
            Self::Color => 0,
            Self::Bgr565 => 1,
            Self::Bgra5551 => 2,
            Self::Bgra4444 => 3,
            Self::Dxt1 => 4,
            Self::Dxt3 => 5,
            Self::Dxt5 => 6,
        }
    }

    /// Human-readable name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Color => "Color",
            Self::Bgr565 => "Bgr565",
            Self::Bgra5551 => "Bgra5551",
            Self::Bgra4444 => "Bgra4444",
            Self::Dxt1 => "Dxt1",
            Self::Dxt3 => "Dxt3",
            Self::Dxt5 => "Dxt5",
        }
    }

    /// Byte size of one mip level of the given dimensions.
    fn expected_size(self, width: u32, height: u32) -> Option<usize> {
        let pixels = usize::try_from(width)
            .ok()?
            .checked_mul(usize::try_from(height).ok()?)?;
        match self {
            Self::Color => pixels.checked_mul(4),
            Self::Bgr565 | Self::Bgra5551 | Self::Bgra4444 => pixels.checked_mul(2),
            Self::Dxt1 => block_count(width, height)?.checked_mul(8),
            Self::Dxt3 | Self::Dxt5 => block_count(width, height)?.checked_mul(16),
        }
    }
}

fn block_count(width: u32, height: u32) -> Option<usize> {
    let blocks_x = usize::try_from(width.div_ceil(4)).ok()?;
    let blocks_y = usize::try_from(height.div_ceil(4)).ok()?;
    blocks_x.checked_mul(blocks_y)
}

/// One mip level of a texture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureMip {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl TextureMip {
    /// Level width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Level height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Raw level bytes in the texture's surface format.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }
}

/// A decoded `Texture2D` asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texture2D {
    width: u32,
    height: u32,
    format: SurfaceFormat,
    mipmaps: Vec<TextureMip>,
}

impl Texture2D {
    /// Parses the payload written by XNA's `Texture2DReader`.
    pub fn parse(data: &[u8]) -> Result<Self, XnbError> {
        let mut r = ByteReader::new(data);
        let texture = Self::read(&mut r)?;
        if !r.is_empty() {
            return Err(XnbError::TrailingBytes(r.remaining()));
        }
        Ok(texture)
    }

    /// Reads one texture from a larger object graph, leaving following fields
    /// in the cursor.
    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, XnbError> {
        let format_raw = r.i32()?;
        let format = SurfaceFormat::from_raw(format_raw)
            .ok_or(XnbError::UnsupportedSurfaceFormat(format_raw))?;
        let width_raw = r.i32()?;
        let height_raw = r.i32()?;
        if width_raw <= 0
            || height_raw <= 0
            || width_raw > MAX_DIMENSION
            || height_raw > MAX_DIMENSION
        {
            return Err(XnbError::InvalidTextureDimensions {
                width: width_raw,
                height: height_raw,
            });
        }
        let width = width_raw as u32;
        let height = height_raw as u32;
        let mip_count = r.i32()?;
        if mip_count <= 0 || mip_count > MAX_MIPS {
            return Err(XnbError::InvalidMipCount(mip_count));
        }
        let mut mipmaps = Vec::with_capacity(mip_count as usize);
        let mut mip_width = width;
        let mut mip_height = height;
        for _ in 0..mip_count {
            let size = r.i32()?;
            if size < 0 {
                return Err(XnbError::InvalidLength(size));
            }
            let size = size as usize;
            let expected = format.expected_size(mip_width, mip_height).ok_or(
                XnbError::InvalidTextureDimensions {
                    width: width_raw,
                    height: height_raw,
                },
            )?;
            if size != expected {
                return Err(XnbError::TextureDataSizeMismatch {
                    expected,
                    actual: size,
                });
            }
            let mip_data = r.take(size)?.to_vec();
            mipmaps.push(TextureMip {
                width: mip_width,
                height: mip_height,
                data: mip_data,
            });
            mip_width = (mip_width / 2).max(1);
            mip_height = (mip_height / 2).max(1);
        }
        Ok(Self {
            width,
            height,
            format,
            mipmaps,
        })
    }

    /// Width of mip 0 in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height of mip 0 in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Surface format shared by all mip levels.
    #[must_use]
    pub fn format(&self) -> SurfaceFormat {
        self.format
    }

    /// All mip levels, largest first.
    #[must_use]
    pub fn mipmaps(&self) -> &[TextureMip] {
        &self.mipmaps
    }

    /// Decodes mip 0 into tightly packed RGBA8 pixels.
    #[must_use]
    pub fn to_rgba8(&self) -> Vec<u8> {
        self.mipmaps.first().map_or_else(Vec::new, |mip| {
            let (width, height) = (mip.width, mip.height);
            match self.format {
                SurfaceFormat::Color => mip.data.clone(),
                SurfaceFormat::Bgr565 => decode_packed16(&mip.data, bgr565),
                SurfaceFormat::Bgra5551 => decode_packed16(&mip.data, bgra5551),
                SurfaceFormat::Bgra4444 => decode_packed16(&mip.data, bgra4444),
                SurfaceFormat::Dxt1 => decode_bc1(&mip.data, width, height),
                SurfaceFormat::Dxt3 => decode_bc2(&mip.data, width, height),
                SurfaceFormat::Dxt5 => decode_bc3(&mip.data, width, height),
            }
        })
    }
}

impl Xnb {
    /// Parses the primary object as a `Texture2D`.
    pub fn texture2d(&self) -> Result<Texture2D, XnbError> {
        let reader = self.primary_reader().type_name();
        if reader != "Texture2DReader" {
            return Err(XnbError::WrongReader {
                expected: "Texture2DReader",
                found: reader.to_owned(),
            });
        }
        Texture2D::parse(self.primary_data())
    }
}

fn decode_packed16(data: &[u8], pixel: fn(u16) -> [u8; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2 * 4);
    for chunk in data.as_chunks::<2>().0 {
        let [lo, hi] = *chunk;
        out.extend_from_slice(&pixel(u16::from_le_bytes([lo, hi])));
    }
    out
}

fn expand5(value: u8) -> u8 {
    (value << 3) | (value >> 2)
}

fn expand6(value: u8) -> u8 {
    (value << 2) | (value >> 4)
}

fn bgr565(value: u16) -> [u8; 4] {
    let b = (value & 0x1f) as u8;
    let g = ((value >> 5) & 0x3f) as u8;
    let r = ((value >> 11) & 0x1f) as u8;
    [expand5(r), expand6(g), expand5(b), 255]
}

fn bgra5551(value: u16) -> [u8; 4] {
    let b = (value & 0x1f) as u8;
    let g = ((value >> 5) & 0x1f) as u8;
    let r = ((value >> 10) & 0x1f) as u8;
    let a = if value & 0x8000 != 0 { 255 } else { 0 };
    [expand5(r), expand5(g), expand5(b), a]
}

fn bgra4444(value: u16) -> [u8; 4] {
    let b = (value & 0x0f) as u8;
    let g = ((value >> 4) & 0x0f) as u8;
    let r = ((value >> 8) & 0x0f) as u8;
    let a = ((value >> 12) & 0x0f) as u8;
    [r * 17, g * 17, b * 17, a * 17]
}

fn rgb565(value: u16) -> [u8; 3] {
    let b = (value & 0x1f) as u8;
    let g = ((value >> 5) & 0x3f) as u8;
    let r = ((value >> 11) & 0x1f) as u8;
    [expand5(r), expand6(g), expand5(b)]
}

fn mix(a: [u8; 3], b: [u8; 3], wa: u32, wb: u32, denominator: u32) -> [u8; 4] {
    let channel = |x: u8, y: u8| {
        u8::try_from((u32::from(x) * wa + u32::from(y) * wb) / denominator).unwrap_or(u8::MAX)
    };
    [
        channel(a[0], b[0]),
        channel(a[1], b[1]),
        channel(a[2], b[2]),
        255,
    ]
}

/// Palette of a BC1 color block. `force_four` makes BC2/BC3 use the 4-color
/// mode even when `color0 <= color1`.
fn bc1_palette(block: &[u8], force_four: bool) -> [[u8; 4]; 4] {
    let color0 = u16::from_le_bytes([block[0], block[1]]);
    let color1 = u16::from_le_bytes([block[2], block[3]]);
    let a = rgb565(color0);
    let b = rgb565(color1);
    let mut palette = [[0u8; 4]; 4];
    palette[0] = [a[0], a[1], a[2], 255];
    palette[1] = [b[0], b[1], b[2], 255];
    if force_four || color0 > color1 {
        palette[2] = mix(a, b, 2, 1, 3);
        palette[3] = mix(a, b, 1, 2, 3);
    } else {
        palette[2] = mix(a, b, 1, 1, 2);
        palette[3] = [0, 0, 0, 0];
    }
    palette
}

fn write_block_pixels(
    out: &mut [u8],
    width: usize,
    height: usize,
    block_x: usize,
    block_y: usize,
    pixel: impl Fn(usize, usize) -> [u8; 4],
) {
    for row in 0..4 {
        for col in 0..4 {
            let x = block_x * 4 + col;
            let y = block_y * 4 + row;
            if x >= width || y >= height {
                continue;
            }
            let at = (y * width + x) * 4;
            if let Some(slot) = out.get_mut(at..at + 4) {
                slot.copy_from_slice(&pixel(row, col));
            }
        }
    }
}

fn decode_bc1(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0u8; w * h * 4];
    let blocks_x = w.div_ceil(4);
    for (index, block) in data.as_chunks::<8>().0.iter().enumerate() {
        let palette = bc1_palette(block, false);
        let indices = [block[4], block[5], block[6], block[7]];
        write_block_pixels(
            &mut out,
            w,
            h,
            index % blocks_x,
            index / blocks_x,
            |row, col| {
                let code = (indices[row] >> (col * 2)) & 0b11;
                palette[code as usize]
            },
        );
    }
    out
}

fn decode_bc2(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0u8; w * h * 4];
    let blocks_x = w.div_ceil(4);
    for (index, block) in data.as_chunks::<16>().0.iter().enumerate() {
        let alpha = &block[..8];
        let palette = bc1_palette(&block[8..], true);
        let indices = [block[12], block[13], block[14], block[15]];
        write_block_pixels(
            &mut out,
            w,
            h,
            index % blocks_x,
            index / blocks_x,
            |row, col| {
                let pixel = row * 4 + col;
                let nibble = (alpha[pixel / 2] >> ((pixel % 2) * 4)) & 0x0f;
                let code = (indices[row] >> (col * 2)) & 0b11;
                let mut color = palette[code as usize];
                color[3] = nibble * 17;
                color
            },
        );
    }
    out
}

fn bc3_alpha_palette(alpha: &[u8]) -> [u8; 8] {
    let a0 = alpha[0];
    let a1 = alpha[1];
    let mut palette = [0u8; 8];
    palette[0] = a0;
    palette[1] = a1;
    if a0 > a1 {
        for i in 0..6u32 {
            let value = ((6 - i) * u32::from(a0) + (1 + i) * u32::from(a1)) / 7;
            palette[2 + i as usize] = u8::try_from(value).unwrap_or(0);
        }
    } else {
        for i in 0..4u32 {
            let value = ((4 - i) * u32::from(a0) + (1 + i) * u32::from(a1)) / 5;
            palette[2 + i as usize] = u8::try_from(value).unwrap_or(0);
        }
        palette[6] = 0;
        palette[7] = 255;
    }
    palette
}

/// Reads `count` bits (at most 32) in little-endian bit order.
fn read_bits_le(data: &[u8], bit_offset: usize, count: usize) -> u32 {
    let mut value = 0u32;
    for bit in 0..count {
        let pos = bit_offset + bit;
        let byte = data.get(pos / 8).copied().unwrap_or(0);
        value |= u32::from((byte >> (pos % 8)) & 1) << bit;
    }
    value
}

fn decode_bc3(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = vec![0u8; w * h * 4];
    let blocks_x = w.div_ceil(4);
    for (index, block) in data.as_chunks::<16>().0.iter().enumerate() {
        let alpha_indices = &block[2..8];
        let alpha = bc3_alpha_palette(&block[..2]);
        let palette = bc1_palette(&block[8..], true);
        let indices = [block[12], block[13], block[14], block[15]];
        write_block_pixels(
            &mut out,
            w,
            h,
            index % blocks_x,
            index / blocks_x,
            |row, col| {
                let pixel = row * 4 + col;
                let alpha_code = read_bits_le(alpha_indices, pixel * 3, 3);
                let code = (indices[row] >> (col * 2)) & 0b11;
                let mut color = palette[code as usize];
                color[3] = alpha[alpha_code as usize];
                color
            },
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(color0: u16, color1: u16, indices: [u8; 4]) -> [u8; 8] {
        let mut block = [0u8; 8];
        block[..2].copy_from_slice(&color0.to_le_bytes());
        block[2..4].copy_from_slice(&color1.to_le_bytes());
        block[4..].copy_from_slice(&indices);
        block
    }

    #[test]
    fn bc1_solid_red() {
        let data = block(0xf800, 0x001f, [0, 0, 0, 0]);
        let rgba = decode_bc1(&data, 4, 4);
        assert_eq!(rgba.len(), 4 * 4 * 4);
        for pixel in rgba.as_chunks::<4>().0 {
            assert_eq!(*pixel, [255, 0, 0, 255]);
        }
    }

    #[test]
    fn bc1_punch_through_alpha() {
        let data = block(0x0000, 0xffff, [0b11, 0, 0, 0]);
        let rgba = decode_bc1(&data, 4, 4);
        assert_eq!(&rgba[..4], &[0, 0, 0, 0]);
    }

    #[test]
    fn bc1_partial_block_keeps_bounds() {
        let data = block(0xf800, 0x001f, [0, 0, 0, 0]);
        let rgba = decode_bc1(&data, 2, 2);
        assert_eq!(rgba.len(), 2 * 2 * 4);
    }

    #[test]
    fn bc3_alpha_palette_modes() {
        let eight = bc3_alpha_palette(&[255, 0]);
        assert_eq!(eight[0], 255);
        assert_eq!(eight[1], 0);
        assert_eq!(eight[7], 36); // (a0 + 6*a1) / 7 in 8-color mode
        let six = bc3_alpha_palette(&[0, 255]);
        assert_eq!(six[6], 0);
        assert_eq!(six[7], 255);
    }

    #[test]
    fn bgr565_red() {
        let rgba = decode_packed16(&0xf800u16.to_le_bytes(), bgr565);
        assert_eq!(rgba, [255, 0, 0, 255]);
    }

    #[test]
    fn bgra4444_full_white() {
        let rgba = decode_packed16(&0xffffu16.to_le_bytes(), bgra4444);
        assert_eq!(rgba, [255, 255, 255, 255]);
    }
}
