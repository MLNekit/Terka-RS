//! Terraria TCP frame framing.
//!
//! A frame is `u16 little-endian length`, `u8 message id`, then the payload.
//! The length covers the whole frame, including the two length bytes and the
//! id byte.

use std::io::{self, Read, Write};

use thiserror::Error;

/// Length of the length field.
pub const LENGTH_FIELD: usize = 2;
/// Smallest frame: length + id, no payload.
pub const MIN_FRAME: u16 = 3;
/// Largest frame representable by the `u16` length field.
pub const MAX_FRAME: usize = u16::MAX as usize;

/// One Terraria message frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Message type id.
    pub id: u8,
    /// Message payload after the id.
    pub payload: Vec<u8>,
}

impl Frame {
    /// Creates a frame.
    #[must_use]
    pub fn new(id: u8, payload: Vec<u8>) -> Self {
        Self { id, payload }
    }

    /// Encoded size in bytes.
    #[must_use]
    pub fn encoded_len(&self) -> usize {
        LENGTH_FIELD + 1 + self.payload.len()
    }
}

/// Frame read/write failures.
#[derive(Debug, Error)]
pub enum FrameError {
    /// The underlying stream failed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// The declared length cannot hold an id byte.
    #[error("frame length {0} is shorter than the 3-byte minimum")]
    TooShort(u16),
    /// A frame does not fit the `u16` length field.
    #[error("frame of {0} bytes exceeds the u16 length field")]
    TooLong(usize),
}

/// Reads one frame, or `None` at a clean end of stream.
pub fn read_frame(reader: &mut impl Read) -> Result<Option<Frame>, FrameError> {
    let mut length_bytes = [0u8; 2];
    match reader.read(&mut length_bytes[..1])? {
        0 => return Ok(None),
        _ => reader.read_exact(&mut length_bytes[1..])?,
    }
    let length = u16::from_le_bytes(length_bytes);
    if length < MIN_FRAME {
        return Err(FrameError::TooShort(length));
    }
    let mut id = [0u8; 1];
    reader.read_exact(&mut id)?;
    let mut payload = vec![0; usize::from(length) - usize::from(MIN_FRAME)];
    reader.read_exact(&mut payload)?;
    Ok(Some(Frame { id: id[0], payload }))
}

/// Writes one frame.
pub fn write_frame(writer: &mut impl Write, frame: &Frame) -> Result<(), FrameError> {
    let length = frame.encoded_len();
    if length > MAX_FRAME {
        return Err(FrameError::TooLong(length));
    }
    let length = u16::try_from(length).map_err(|_| FrameError::TooLong(length))?;
    writer.write_all(&length.to_le_bytes())?;
    writer.write_all(&[frame.id])?;
    writer.write_all(&frame.payload)?;
    Ok(())
}
