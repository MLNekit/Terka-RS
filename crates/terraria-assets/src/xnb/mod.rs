//! XNB container parsing (XNA 4.0 Content Pipeline format).
//!
//! Layout:
//! - 3 bytes magic `XNB`, 1 byte target platform, 1 byte format version (5),
//!   1 byte flags, 4 bytes total file size (little-endian);
//! - for compressed files (flag `0x80`): 4 bytes decompressed body size, then
//!   an LZX stream framed in blocks (64 KiB window, 32 KiB frames);
//! - body: 7-bit reader count, reader names + versions, 7-bit shared-resource
//!   count, then the primary object and the shared resources.
//!
//! Terraria never uses shared resources, so a file that declares them is
//! rejected: without a reader for every object the raw boundaries are unknown.

mod effect;
mod font;
mod reader;
mod sound;
mod texture;

pub use effect::Effect;
pub use font::{DynamicSpriteFont, FontPage, Rectangle, Vector3};
pub use sound::SoundEffect;
pub use texture::{SurfaceFormat, Texture2D, TextureMip};

use reader::ByteReader;
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Magic bytes at the start of every XNB file.
pub const XNB_MAGIC: [u8; 3] = *b"XNB";
/// Size of the XNB header (magic, platform, version, flags, file size).
pub const HEADER_LEN: usize = 10;

const FLAG_HIDEF: u8 = 0x01;
const FLAG_LZ4: u8 = 0x40;
const FLAG_LZX: u8 = 0x80;
const FORMAT_VERSION: u8 = 5;
const LZX_FRAME_SIZE: usize = 32 * 1024;
const LZX_WINDOW: lzxd::WindowSize = lzxd::WindowSize::KB64;
/// Upper bound on the reader table; real files have a handful of entries.
const MAX_READERS: usize = 1024;
/// Upper bound for a decompressed body (1 GiB) before trusting the header.
const MAX_DECOMPRESSED: usize = 1 << 30;

/// Target platform recorded in the XNB header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Windows (`w`).
    Windows,
    /// Windows Phone 7 (`m`).
    WindowsPhone,
    /// Xbox 360 (`x`).
    Xbox360,
    /// Any other platform byte.
    Other(u8),
}

impl Platform {
    /// Maps the raw platform byte to a value.
    #[must_use]
    pub fn from_byte(byte: u8) -> Self {
        match byte {
            b'w' => Self::Windows,
            b'm' => Self::WindowsPhone,
            b'x' => Self::Xbox360,
            other => Self::Other(other),
        }
    }

    /// Returns the raw platform byte.
    #[must_use]
    pub fn as_byte(self) -> u8 {
        match self {
            Self::Windows => b'w',
            Self::WindowsPhone => b'm',
            Self::Xbox360 => b'x',
            Self::Other(byte) => byte,
        }
    }
}

/// One entry of the XNB type-reader table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderInfo {
    name: String,
    version: i32,
}

impl ReaderInfo {
    /// Full assembly-qualified reader name as stored in the file.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Reader version recorded in the file.
    #[must_use]
    pub fn version(&self) -> i32 {
        self.version
    }

    /// Unqualified type name, e.g. `Texture2DReader`.
    #[must_use]
    pub fn type_name(&self) -> &str {
        let qualified = self.name.split(',').next().unwrap_or_default().trim();
        qualified.rsplit('.').next().unwrap_or_default()
    }
}

/// Everything that can go wrong while decoding an XNB file.
#[derive(Debug, thiserror::Error)]
pub enum XnbError {
    /// The file could not be read.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The first three bytes are not `XNB`.
    #[error("not an XNB file: bad magic {0:?}")]
    BadMagic([u8; 3]),
    /// Unsupported container version.
    #[error("unsupported XNB version {0} (expected 5)")]
    UnsupportedVersion(u8),
    /// The declared file size does not match the actual file.
    #[error("file size in header is {header}, but the file has {actual} bytes")]
    FileSizeMismatch {
        /// Size declared in the header.
        header: u32,
        /// Actual size.
        actual: usize,
    },
    /// `MonoGame`'s LZ4 variant is not used by Terraria.
    #[error("LZ4-compressed XNB is not supported")]
    Lz4Compressed,
    /// A read ran past the end of the data.
    #[error("unexpected end of data at offset {offset}: needed {needed} bytes, {remaining} left")]
    UnexpectedEof {
        /// Offset where the read started.
        offset: usize,
        /// Bytes requested.
        needed: usize,
        /// Bytes available.
        remaining: usize,
    },
    /// LZX decompression failed.
    #[error("LZX decompression failed: {0}")]
    Lzx(#[from] lzxd::DecompressError),
    /// The decompressed body does not have the size promised by the header.
    #[error("decompressed size mismatch: header says {expected}, decoder produced {actual}")]
    DecompressedSizeMismatch {
        /// Size declared in the header.
        expected: usize,
        /// Size produced by the decoder.
        actual: usize,
    },
    /// The declared decompressed size exceeds the safety limit.
    #[error("declared decompressed size {0} exceeds the limit")]
    DecompressedSizeTooLarge(usize),
    /// An asset payload is larger than the accepted safety limit.
    #[error("{kind} asset of {size} bytes exceeds the limit")]
    AssetTooLarge {
        /// Asset kind, e.g. `effect`.
        kind: &'static str,
        /// Declared size in bytes.
        size: usize,
    },
    /// A `SoundEffect` format block is shorter than `WAVEFORMATEX`.
    #[error("invalid sound format length {0} (expected at least 16 bytes)")]
    InvalidSoundFormatLength(i32),
    /// Negative loop points.
    #[error("invalid sound loop: start {start}, length {length}")]
    InvalidSoundLoop {
        /// Loop start in bytes.
        start: i32,
        /// Loop length in bytes.
        length: i32,
    },
    /// A `Char` field is not valid UTF-8.
    #[error("invalid UTF-8 character at offset {offset}")]
    InvalidChar {
        /// Offset of the first byte.
        offset: usize,
    },
    /// The asset uses a character outside the Basic Multilingual Plane.
    #[error("supplementary character U+{0:04X} is not supported yet")]
    SupplementaryCharacter(u32),
    /// A list count is negative or exceeds the safety limit.
    #[error("invalid {kind} list count {count}")]
    InvalidListCount {
        /// What the list holds, e.g. `glyph`.
        kind: &'static str,
        /// Count from the file.
        count: i32,
    },
    /// Sprite-font lists describe different numbers of characters.
    #[error(
        "font table lengths differ: glyphs {glyphs}, cropping {cropping}, characters {characters}, kerning {kerning}"
    )]
    FontTableLengthMismatch {
        /// Number of glyph rectangles.
        glyphs: usize,
        /// Number of cropping rectangles.
        cropping: usize,
        /// Number of characters.
        characters: usize,
        /// Number of kerning vectors.
        kerning: usize,
    },
    /// A nested object type id is zero.
    #[error("null nested object where a value was required")]
    NullNestedObject,
    /// A 7-bit encoded integer is malformed.
    #[error("invalid 7-bit encoded integer at offset {offset}")]
    Invalid7BitInt {
        /// Offset of the value.
        offset: usize,
    },
    /// A reader name is not valid UTF-8.
    #[error("invalid UTF-8 in a reader name at offset {offset}")]
    InvalidReaderName {
        /// Offset of the string.
        offset: usize,
    },
    /// The reader table is empty.
    #[error("no type readers in file")]
    NoReaders,
    /// The reader table is implausibly large.
    #[error("type reader count {0} exceeds the limit")]
    TooManyReaders(usize),
    /// The primary object has a null type id.
    #[error("primary object has a null type id")]
    NullPrimaryObject,
    /// The primary object references a reader that does not exist.
    #[error("primary object type id {id} is out of range (readers: {readers})")]
    ReaderIndexOutOfRange {
        /// Type id from the file (1-based).
        id: usize,
        /// Number of readers.
        readers: usize,
    },
    /// Shared resources are present; Terraria does not use them.
    #[error("shared resources are not supported ({0} present)")]
    SharedResources(usize),
    /// Bytes remain after the object a reader parsed.
    #[error("{0} trailing bytes after the object")]
    TrailingBytes(usize),
    /// The texture uses a surface format this crate cannot decode.
    #[error("unsupported surface format {0}")]
    UnsupportedSurfaceFormat(i32),
    /// The mip data size does not match the format and dimensions.
    #[error("texture data size mismatch: expected {expected} bytes, got {actual}")]
    TextureDataSizeMismatch {
        /// Size implied by format and dimensions.
        expected: usize,
        /// Size stored in the file.
        actual: usize,
    },
    /// Non-positive texture dimensions.
    #[error("invalid texture dimensions {width}x{height}")]
    InvalidTextureDimensions {
        /// Width from the file.
        width: i32,
        /// Height from the file.
        height: i32,
    },
    /// Non-positive or implausible mip count.
    #[error("invalid mip count {0}")]
    InvalidMipCount(i32),
    /// A negative length field.
    #[error("invalid negative length {0}")]
    InvalidLength(i32),
    /// The file does not hold the asset type the caller asked for.
    #[error("wrong reader: expected {expected}, found {found}")]
    WrongReader {
        /// Reader the caller wanted.
        expected: &'static str,
        /// Reader present in the file.
        found: String,
    },
    /// The file is too large to be represented by an XNB header.
    #[error("file of {0} bytes is too large for the XNB format")]
    TooLargeForXnb(usize),
}

/// A parsed XNB container.
///
/// The decompressed body is kept intact so it can be written back as a valid
/// uncompressed XNB, while the primary object is exposed as a byte range.
#[derive(Debug)]
pub struct Xnb {
    platform: Platform,
    hd: bool,
    body: Vec<u8>,
    readers: Vec<ReaderInfo>,
    primary_reader: usize,
    primary_range: Range<usize>,
}

impl Xnb {
    /// Reads and parses an XNB file from disk.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, XnbError> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|source| XnbError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&bytes)
    }

    /// Parses an XNB file from bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self, XnbError> {
        let mut r = ByteReader::new(bytes);
        let magic = r.array::<3>()?;
        if magic != XNB_MAGIC {
            return Err(XnbError::BadMagic(magic));
        }
        let platform = Platform::from_byte(r.u8()?);
        let version = r.u8()?;
        if version != FORMAT_VERSION {
            return Err(XnbError::UnsupportedVersion(version));
        }
        let flags = r.u8()?;
        if flags & FLAG_LZ4 != 0 {
            return Err(XnbError::Lz4Compressed);
        }
        let file_size = r.u32()?;
        if usize::try_from(file_size).ok() != Some(bytes.len()) {
            return Err(XnbError::FileSizeMismatch {
                header: file_size,
                actual: bytes.len(),
            });
        }

        let body = if flags & FLAG_LZX != 0 {
            let decompressed_size = usize::try_from(r.u32()?).unwrap_or(usize::MAX);
            let rest = r.take(r.remaining())?;
            decompress_lzx(rest, decompressed_size)?
        } else {
            r.take(r.remaining())?.to_vec()
        };

        Self::parse_body(platform, flags & FLAG_HIDEF != 0, body)
    }

    fn parse_body(platform: Platform, hd: bool, body: Vec<u8>) -> Result<Self, XnbError> {
        let mut r = ByteReader::new(&body);
        let reader_count = r.seven_bit_int()?;
        if reader_count == 0 {
            return Err(XnbError::NoReaders);
        }
        if reader_count > MAX_READERS {
            return Err(XnbError::TooManyReaders(reader_count));
        }
        let mut readers = Vec::with_capacity(reader_count);
        for _ in 0..reader_count {
            let name = r.string()?;
            let version = r.i32()?;
            readers.push(ReaderInfo { name, version });
        }
        let shared = r.seven_bit_int()?;
        let type_id = r.seven_bit_int()?;
        if type_id == 0 {
            return Err(XnbError::NullPrimaryObject);
        }
        let primary_reader = type_id - 1;
        if primary_reader >= readers.len() {
            return Err(XnbError::ReaderIndexOutOfRange {
                id: type_id,
                readers: readers.len(),
            });
        }
        if shared != 0 {
            return Err(XnbError::SharedResources(shared));
        }
        let start = r.position();
        let end = body.len();
        Ok(Self {
            platform,
            hd,
            body,
            readers,
            primary_reader,
            primary_range: start..end,
        })
    }

    /// Target platform from the header.
    #[must_use]
    pub fn platform(&self) -> Platform {
        self.platform
    }

    /// Whether the file was built for the `HiDef` profile.
    #[must_use]
    pub fn is_hidef(&self) -> bool {
        self.hd
    }

    /// Type-reader table.
    #[must_use]
    pub fn readers(&self) -> &[ReaderInfo] {
        &self.readers
    }

    /// Reader of the primary object.
    #[must_use]
    pub fn primary_reader(&self) -> &ReaderInfo {
        &self.readers[self.primary_reader]
    }

    /// Raw bytes of the primary object, as written by its reader.
    #[must_use]
    pub fn primary_data(&self) -> &[u8] {
        &self.body[self.primary_range.clone()]
    }

    /// The whole decompressed body (reader table + objects).
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Rebuilds a valid uncompressed XNB file.
    pub fn to_uncompressed_file(&self) -> Result<Vec<u8>, XnbError> {
        let size = HEADER_LEN
            .checked_add(self.body.len())
            .ok_or(XnbError::TooLargeForXnb(self.body.len()))?;
        let size = u32::try_from(size).map_err(|_| XnbError::TooLargeForXnb(self.body.len()))?;
        let mut out = Vec::with_capacity(size as usize);
        out.extend_from_slice(&XNB_MAGIC);
        out.push(self.platform.as_byte());
        out.push(FORMAT_VERSION);
        out.push(if self.hd { FLAG_HIDEF } else { 0 });
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&self.body);
        Ok(out)
    }
}

/// Decompresses the LZX stream that follows the XNB header.
///
/// The stream is a sequence of blocks: a big-endian `u16` compressed size
/// with an implied 32 KiB frame, or `0xFF`, a big-endian `u16` frame size and
/// a big-endian `u16` compressed size. A zero frame or block ends the stream.
fn decompress_lzx(input: &[u8], decompressed_size: usize) -> Result<Vec<u8>, XnbError> {
    if decompressed_size > MAX_DECOMPRESSED {
        return Err(XnbError::DecompressedSizeTooLarge(decompressed_size));
    }
    let mut decoder = lzxd::Lzxd::new(LZX_WINDOW);
    let mut out = Vec::with_capacity(decompressed_size.min(64 << 20));
    let mut pos = 0usize;
    while pos < input.len() {
        let header = input.get(pos..).unwrap_or_default();
        let first = header.first().copied().unwrap_or_default();
        let (frame, block, next) = if first == 0xFF {
            let bytes = input.get(pos..pos + 5).ok_or(XnbError::UnexpectedEof {
                offset: pos,
                needed: 5,
                remaining: input.len() - pos,
            })?;
            (
                usize::from(u16::from_be_bytes([bytes[1], bytes[2]])),
                usize::from(u16::from_be_bytes([bytes[3], bytes[4]])),
                pos + 5,
            )
        } else {
            let bytes = input.get(pos..pos + 2).ok_or(XnbError::UnexpectedEof {
                offset: pos,
                needed: 2,
                remaining: input.len() - pos,
            })?;
            (
                LZX_FRAME_SIZE,
                usize::from(u16::from_be_bytes([bytes[0], bytes[1]])),
                pos + 2,
            )
        };
        if frame == 0 || block == 0 {
            break;
        }
        let end = next.checked_add(block).ok_or(XnbError::UnexpectedEof {
            offset: next,
            needed: block,
            remaining: input.len().saturating_sub(next),
        })?;
        let chunk = input.get(next..end).ok_or(XnbError::UnexpectedEof {
            offset: next,
            needed: block,
            remaining: input.len().saturating_sub(next),
        })?;
        let frame_data = decoder.decompress_next(chunk, frame)?;
        if out.len().saturating_add(frame_data.len()) > decompressed_size {
            return Err(XnbError::DecompressedSizeMismatch {
                expected: decompressed_size,
                actual: out.len() + frame_data.len(),
            });
        }
        out.extend_from_slice(frame_data);
        pos = end;
    }
    if out.len() != decompressed_size {
        return Err(XnbError::DecompressedSizeMismatch {
            expected: decompressed_size,
            actual: out.len(),
        });
    }
    Ok(out)
}
