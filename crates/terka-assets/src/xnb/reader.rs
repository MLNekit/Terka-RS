//! Bounds-checked little-endian reader for untrusted binary data.
//!
//! Every read validates its bounds before touching memory, so malformed
//! input produces [`XnbError`] instead of a panic.

use super::XnbError;

/// Cursor over a byte slice with checked reads.
pub(crate) struct ByteReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub(crate) fn position(&self) -> usize {
        self.pos
    }

    pub(crate) fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    pub(crate) fn take(&mut self, len: usize) -> Result<&'a [u8], XnbError> {
        let end = self.pos.checked_add(len).ok_or(XnbError::UnexpectedEof {
            offset: self.pos,
            needed: len,
            remaining: self.remaining(),
        })?;
        let slice = self
            .data
            .get(self.pos..end)
            .ok_or(XnbError::UnexpectedEof {
                offset: self.pos,
                needed: len,
                remaining: self.remaining(),
            })?;
        self.pos = end;
        Ok(slice)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], XnbError> {
        let bytes = self.take(N)?;
        let mut out = [0u8; N];
        out.copy_from_slice(bytes);
        Ok(out)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, XnbError> {
        let [byte] = self.array::<1>()?;
        Ok(byte)
    }

    pub(crate) fn i32(&mut self) -> Result<i32, XnbError> {
        Ok(i32::from_le_bytes(self.array()?))
    }

    pub(crate) fn u32(&mut self) -> Result<u32, XnbError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub(crate) fn f32(&mut self) -> Result<f32, XnbError> {
        Ok(f32::from_le_bytes(self.array()?))
    }

    /// Reads one UTF-8 encoded character, as .NET's `BinaryReader.ReadChar`.
    pub(crate) fn char(&mut self) -> Result<char, XnbError> {
        let offset = self.pos;
        let first = self.u8()?;
        let len = match first {
            0x00..=0x7f => 1,
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            _ => return Err(XnbError::InvalidChar { offset }),
        };
        let mut bytes = [0u8; 4];
        bytes[0] = first;
        for slot in bytes.iter_mut().take(len).skip(1) {
            *slot = self.u8()?;
        }
        let text =
            std::str::from_utf8(&bytes[..len]).map_err(|_| XnbError::InvalidChar { offset })?;
        text.chars().next().ok_or(XnbError::InvalidChar { offset })
    }

    /// Reads a .NET `7BitEncodedInt` (LEB128, little-endian groups).
    pub(crate) fn seven_bit_int(&mut self) -> Result<usize, XnbError> {
        let start = self.pos;
        let mut value: u64 = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.u8()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return usize::try_from(value)
                    .map_err(|_| XnbError::Invalid7BitInt { offset: start });
            }
        }
        Err(XnbError::Invalid7BitInt { offset: start })
    }

    /// Reads a .NET `BinaryReader.ReadString`: 7-bit length + UTF-8 bytes.
    pub(crate) fn string(&mut self) -> Result<String, XnbError> {
        let start = self.pos;
        let len = self.seven_bit_int()?;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| XnbError::InvalidReaderName { offset: start })
    }
}
