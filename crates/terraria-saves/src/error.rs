//! Errors shared by save-format parsers.

/// Anything that can go wrong while reading or writing a save file.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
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
    /// A 7-bit encoded integer is malformed.
    #[error("invalid 7-bit encoded integer at offset {offset}")]
    Invalid7BitInt {
        /// Offset of the value.
        offset: usize,
    },
    /// A length-prefixed string is not valid UTF-8.
    #[error("invalid UTF-8 string at offset {offset}")]
    InvalidString {
        /// Offset of the string bytes.
        offset: usize,
    },
    /// The world magic is not `relogic`.
    #[error("invalid world magic {0:?}")]
    BadMagic([u8; 7]),
    /// The player magic is not `relogic`.
    #[error("invalid player magic {0:?}")]
    BadPlayerMagic([u8; 7]),
    /// The file is not a player file.
    #[error("unsupported save file type {0} (expected 3 for a player)")]
    BadPlayerFileType(u8),
    /// The AES padding or key length is invalid.
    #[error("invalid AES padding")]
    BadPadding,
    /// The file is not a world file.
    #[error("unsupported save file type {0} (expected 2 for a world)")]
    BadFileType(u8),
    /// The save version is not implemented yet.
    #[error("unsupported world save version {0}")]
    UnsupportedVersion(i32),
    /// The section pointer count is zero or implausible.
    #[error("invalid section count {0}")]
    InvalidSectionCount(u16),
    /// The tile-frame-important bitset has a negative length.
    #[error("invalid tile-frame-important count {0}")]
    InvalidTileFrameCount(i16),
    /// Section pointers are not ascending or point outside the file.
    #[error("invalid section pointers: {0}")]
    InvalidPointers(&'static str),
    /// World dimensions are not plausible.
    #[error("invalid world dimensions {width}x{height}")]
    InvalidDimensions {
        /// Width in tiles.
        width: i32,
        /// Height in tiles.
        height: i32,
    },
    /// A section or pointer does not fit in the 32-bit file format.
    #[error("save file is too large for its 32-bit pointers")]
    FileTooLarge,
    /// The section required by a parser is absent.
    #[error("save file has no section {0}")]
    MissingSection(usize),
    /// The tile grid implied by the world dimensions is too large.
    #[error("world of {0} tiles exceeds the safety limit")]
    TooManyTiles(usize),
    /// A collection count is negative or cannot fit in the remaining bytes.
    #[error("invalid collection count {0}")]
    InvalidCollectionCount(i32),
    /// Bytes remain after parsing a section.
    #[error("{bytes} trailing bytes in section {section}")]
    TrailingSectionData {
        /// Section index.
        section: usize,
        /// Bytes left.
        bytes: usize,
    },
    /// A creative-power type has an unknown value encoding.
    #[error("unsupported creative power type {0}")]
    UnsupportedCreativePower(u16),
    /// A run-length encoded tile count is negative.
    #[error("negative tile run length {0}")]
    InvalidTileRun(i16),
    /// A run-length encoded tile run would pass the end of the grid.
    #[error("tile run at {decoded} of {total} repeats {repeat} times")]
    TileRepeatOverflow {
        /// Tiles already decoded.
        decoded: usize,
        /// Length of the run.
        repeat: usize,
        /// Tiles expected in total.
        total: usize,
    },
    /// Bytes remain after the last tile.
    #[error("{0} trailing bytes after the tile grid")]
    TrailingTileData(usize),
    /// A tile grid does not match its world's dimensions.
    #[error(
        "tile grid is {actual_width}x{actual_height}, world is {expected_width}x{expected_height}"
    )]
    TileGridSizeMismatch {
        /// Grid width.
        actual_width: usize,
        /// Grid height.
        actual_height: usize,
        /// World width.
        expected_width: usize,
        /// World height.
        expected_height: usize,
    },
}
