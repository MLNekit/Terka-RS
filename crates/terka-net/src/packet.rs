//! Packet payload primitives.
//!
//! Terraria payloads are little-endian. Strings are a .NET
//! `7BitEncodedInt` byte length followed by UTF-8.

use thiserror::Error;

/// Payload decoding failures.
#[derive(Debug, Error)]
pub enum PacketError {
    /// A read ran past the payload.
    #[error("unexpected end of packet")]
    UnexpectedEof,
    /// A 7-bit length is malformed.
    #[error("invalid 7-bit encoded length")]
    InvalidLength,
    /// A string is not valid UTF-8.
    #[error("invalid UTF-8 string")]
    InvalidString,
    /// Bytes remain after the last field.
    #[error("{0} trailing bytes in packet")]
    TrailingBytes(usize),
}

/// Bounds-checked cursor over a packet payload.
pub struct PacketReader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> PacketReader<'a> {
    /// Creates a reader.
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    /// Current offset.
    #[must_use]
    pub fn position(&self) -> usize {
        self.position
    }

    /// Bytes left.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.data.len() - self.position
    }

    /// Reads exactly `len` bytes.
    pub fn take(&mut self, len: usize) -> Result<&'a [u8], PacketError> {
        let end = self
            .position
            .checked_add(len)
            .ok_or(PacketError::UnexpectedEof)?;
        let slice = self
            .data
            .get(self.position..end)
            .ok_or(PacketError::UnexpectedEof)?;
        self.position = end;
        Ok(slice)
    }

    /// Reads one byte.
    pub fn u8(&mut self) -> Result<u8, PacketError> {
        Ok(self.take(1)?[0])
    }

    /// Reads a little-endian `u16`.
    pub fn u16(&mut self) -> Result<u16, PacketError> {
        let bytes = self.take(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Reads a little-endian `i16`.
    pub fn i16(&mut self) -> Result<i16, PacketError> {
        let bytes = self.take(2)?;
        Ok(i16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Reads a little-endian `i32`.
    pub fn i32(&mut self) -> Result<i32, PacketError> {
        let bytes = self.take(4)?;
        Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads a little-endian `u32`.
    pub fn u32(&mut self) -> Result<u32, PacketError> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads a little-endian `f32`.
    pub fn f32(&mut self) -> Result<f32, PacketError> {
        let bytes = self.take(4)?;
        Ok(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads a little-endian `u64`.
    pub fn u64(&mut self) -> Result<u64, PacketError> {
        let bytes = self.take(8)?;
        Ok(u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    /// Reads a .NET `7BitEncodedInt`.
    pub fn seven_bit_int(&mut self) -> Result<usize, PacketError> {
        let mut value = 0usize;
        let mut shift = 0;
        loop {
            let byte = self.u8()?;
            value |= usize::from(byte & 0x7f)
                .checked_shl(shift)
                .ok_or(PacketError::InvalidLength)?;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
            shift += 7;
            if shift >= 35 {
                return Err(PacketError::InvalidLength);
            }
        }
    }

    /// Reads a length-prefixed UTF-8 string.
    pub fn string(&mut self) -> Result<String, PacketError> {
        let len = self.seven_bit_int()?;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| PacketError::InvalidString)
    }

    /// Requires that the payload was consumed exactly.
    pub fn finish(&self) -> Result<(), PacketError> {
        if self.remaining() == 0 {
            Ok(())
        } else {
            Err(PacketError::TrailingBytes(self.remaining()))
        }
    }
}

/// Growable packet payload writer.
#[derive(Debug, Default, Clone)]
pub struct PacketWriter {
    data: Vec<u8>,
}

impl PacketWriter {
    /// Creates an empty writer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends raw bytes.
    pub fn bytes(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
    }

    /// Appends one byte.
    pub fn u8(&mut self, value: u8) {
        self.data.push(value);
    }

    /// Appends a little-endian `u16`.
    pub fn u16(&mut self, value: u16) {
        self.data.extend_from_slice(&value.to_le_bytes());
    }

    /// Appends a little-endian `i16`.
    pub fn i16(&mut self, value: i16) {
        self.data.extend_from_slice(&value.to_le_bytes());
    }

    /// Appends a little-endian `i32`.
    pub fn i32(&mut self, value: i32) {
        self.data.extend_from_slice(&value.to_le_bytes());
    }

    /// Appends a little-endian `u32`.
    pub fn u32(&mut self, value: u32) {
        self.data.extend_from_slice(&value.to_le_bytes());
    }

    /// Appends a little-endian `f32`.
    pub fn f32(&mut self, value: f32) {
        self.data.extend_from_slice(&value.to_le_bytes());
    }

    /// Appends a little-endian `u64`.
    pub fn u64(&mut self, value: u64) {
        self.data.extend_from_slice(&value.to_le_bytes());
    }

    /// Appends a .NET `7BitEncodedInt`.
    pub fn seven_bit_int(&mut self, mut value: usize) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            self.data.push(byte);
            if value == 0 {
                break;
            }
        }
    }

    /// Appends a length-prefixed UTF-8 string.
    pub fn string(&mut self, value: &str) {
        self.seven_bit_int(value.len());
        self.bytes(value.as_bytes());
    }

    /// Consumes the writer.
    #[must_use]
    pub fn into_inner(self) -> Vec<u8> {
        self.data
    }
}
