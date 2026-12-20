//! XACT Sound Bank (`SDBK`) cue mapping.
//!
//! This parses the version-46 simple-cue layout: cue index → sound entry →
//! wave stream index, plus the cue name table. Complex cues and variations are
//! intentionally left for later.

use std::collections::HashMap;
use std::path::Path;

use thiserror::Error;

const HEADER_MIN: usize = 0x4a;
const MAX_CUES: u16 = 10_000;
const MAX_NAME: usize = 256;

/// XSB parsing failures.
#[derive(Debug, Error)]
pub enum XsbError {
    /// File I/O failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Signature is not `SDBK`.
    #[error("not an XSB sound bank")]
    BadMagic,
    /// Only version 46 is implemented.
    #[error("unsupported XSB version {0}")]
    UnsupportedVersion(u16),
    /// An offset or count is outside the file.
    #[error("malformed XSB: {0}")]
    Malformed(&'static str),
    /// A cue name is not UTF-8.
    #[error("cue name at {0} is not UTF-8")]
    InvalidName(usize),
}

/// One cue target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cue {
    /// Wave index inside the wave bank.
    pub wave_index: usize,
    /// Wave bank index.
    pub wavebank_index: i8,
}

/// Cue names mapped to wave indices.
#[derive(Debug, Clone, Default)]
pub struct CueMap {
    cues: HashMap<String, Cue>,
}

impl CueMap {
    /// Opens and parses an XSB file.
    pub fn open(path: &Path) -> Result<Self, XsbError> {
        Self::parse(&std::fs::read(path)?)
    }

    /// Parses an XSB byte buffer.
    pub fn parse(data: &[u8]) -> Result<Self, XsbError> {
        if data.get(..4) != Some(b"SDBK") {
            return Err(XsbError::BadMagic);
        }
        let version = u16_at(data, 4)?;
        if version != 46 {
            return Err(XsbError::UnsupportedVersion(version));
        }
        if data.len() < HEADER_MIN {
            return Err(XsbError::Malformed("header"));
        }
        let simple_count = u16_at(data, 0x13)?;
        let complex_count = u16_at(data, 0x15)?;
        if simple_count > MAX_CUES || complex_count > MAX_CUES {
            return Err(XsbError::Malformed("cue count"));
        }
        let simple_offset = u32_at(data, 0x22)? as usize;
        let name_offsets = u32_at(data, 0x42)? as usize;

        let mut cues = HashMap::new();
        for index in 0..usize::from(simple_count) {
            let cue_offset = simple_offset
                .checked_add(index * 5)
                .ok_or(XsbError::Malformed("cue offset"))?;
            let sound_offset = u32_at(data, cue_offset + 1)? as usize;
            let name_offset = u32_at(data, name_offsets + index * 6)? as usize;
            let name = read_name(data, name_offset)?;
            let flags = *data
                .get(sound_offset)
                .ok_or(XsbError::Malformed("sound flags"))?;
            if flags & 1 != 0 {
                continue;
            }
            let stream_offset = sound_offset
                .checked_add(9)
                .ok_or(XsbError::Malformed("sound stream"))?;
            let wave_index = i16_at(data, stream_offset)?;
            if wave_index < 0 {
                continue;
            }
            let wavebank_index = *data
                .get(stream_offset + 2)
                .ok_or(XsbError::Malformed("sound wavebank"))?
                as i8;
            cues.insert(
                name,
                Cue {
                    wave_index: wave_index as usize,
                    wavebank_index,
                },
            );
        }
        Ok(Self { cues })
    }

    /// Number of mapped cues.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cues.len()
    }

    /// Whether no cue was mapped.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cues.is_empty()
    }

    /// Cue by name.
    #[must_use]
    pub fn cue(&self, name: &str) -> Option<Cue> {
        self.cues.get(name).copied()
    }

    /// Wave index by cue name.
    #[must_use]
    pub fn wave_for(&self, name: &str) -> Option<usize> {
        self.cue(name).map(|cue| cue.wave_index)
    }
}

fn read_name(data: &[u8], offset: usize) -> Result<String, XsbError> {
    let tail = data
        .get(offset..)
        .ok_or(XsbError::Malformed("cue name offset"))?;
    let end = tail
        .iter()
        .take(MAX_NAME + 1)
        .position(|byte| *byte == 0)
        .ok_or(XsbError::Malformed("cue name terminator"))?;
    std::str::from_utf8(&tail[..end])
        .map(str::to_owned)
        .map_err(|_| XsbError::InvalidName(offset))
}

fn u16_at(data: &[u8], offset: usize) -> Result<u16, XsbError> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or(XsbError::Malformed("u16"))?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn i16_at(data: &[u8], offset: usize) -> Result<i16, XsbError> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or(XsbError::Malformed("i16"))?;
    Ok(i16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32, XsbError> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or(XsbError::Malformed("u32"))?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}
