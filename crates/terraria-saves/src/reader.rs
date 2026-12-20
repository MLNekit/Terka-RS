//! Bounds-checked little-endian reader for save files.

use crate::error::SaveError;

/// Cursor over save bytes with checked reads.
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

    pub(crate) fn take(&mut self, len: usize) -> Result<&'a [u8], SaveError> {
        let end = self.pos.checked_add(len).ok_or(SaveError::UnexpectedEof {
            offset: self.pos,
            needed: len,
            remaining: self.remaining(),
        })?;
        let slice = self
            .data
            .get(self.pos..end)
            .ok_or(SaveError::UnexpectedEof {
                offset: self.pos,
                needed: len,
                remaining: self.remaining(),
            })?;
        self.pos = end;
        Ok(slice)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], SaveError> {
        let bytes = self.take(N)?;
        let mut out = [0u8; N];
        out.copy_from_slice(bytes);
        Ok(out)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, SaveError> {
        Ok(self.array::<1>()?[0])
    }

    pub(crate) fn u16(&mut self) -> Result<u16, SaveError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    pub(crate) fn i16(&mut self) -> Result<i16, SaveError> {
        Ok(i16::from_le_bytes(self.array()?))
    }

    pub(crate) fn i32(&mut self) -> Result<i32, SaveError> {
        Ok(i32::from_le_bytes(self.array()?))
    }

    pub(crate) fn u32(&mut self) -> Result<u32, SaveError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub(crate) fn u64(&mut self) -> Result<u64, SaveError> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    pub(crate) fn f32(&mut self) -> Result<f32, SaveError> {
        Ok(f32::from_le_bytes(self.array()?))
    }

    pub(crate) fn f64(&mut self) -> Result<f64, SaveError> {
        Ok(f64::from_le_bytes(self.array()?))
    }

    pub(crate) fn bool(&mut self) -> Result<bool, SaveError> {
        Ok(self.u8()? != 0)
    }

    /// Reads a .NET `7BitEncodedInt`.
    pub(crate) fn seven_bit_int(&mut self) -> Result<usize, SaveError> {
        let start = self.pos;
        let mut value: u64 = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.u8()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return usize::try_from(value)
                    .map_err(|_| SaveError::Invalid7BitInt { offset: start });
            }
        }
        Err(SaveError::Invalid7BitInt { offset: start })
    }

    /// Reads a .NET `BinaryReader.ReadString`.
    pub(crate) fn string(&mut self) -> Result<String, SaveError> {
        let len = self.seven_bit_int()?;
        let bytes = self.take(len)?;
        let offset = self.pos - len;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| SaveError::InvalidString { offset })
    }
}
