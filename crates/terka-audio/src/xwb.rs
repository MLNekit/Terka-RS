//! XACT Wave Bank (`XWB`/`WBND`) reader.
//!
//! The bank is opened lazily: only the header, bank data and entry metadata are
//! read up front. Individual waves are seeked and read on demand, which matters
//! for Terraria's ~500 MB music bank.

// Sample conversion and byte offsets are deliberately numeric.
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use thiserror::Error;

use crate::adpcm::{AdpcmError, decode_ms_adpcm};
use crate::sound::{AudioError, Sound};

const HEADER_SIZE: usize = 52;
const SEGMENTS: usize = 5;
const BANK_DATA_SIZE: usize = 96;
const ENTRY_SIZE: usize = 24;
const MAX_ENTRIES: u32 = 100_000;

/// Wave codec in a bank entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveFormatTag {
    /// PCM.
    Pcm,
    /// XMA.
    Xma,
    /// Microsoft ADPCM.
    Adpcm,
    /// Windows Media Audio.
    Wma,
}

impl WaveFormatTag {
    fn from_raw(raw: u32) -> Self {
        match raw & 3 {
            0 => Self::Pcm,
            1 => Self::Xma,
            2 => Self::Adpcm,
            _ => Self::Wma,
        }
    }
}

/// Compact per-entry wave format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MiniWaveFormat {
    /// Codec.
    pub tag: WaveFormatTag,
    /// Channel count.
    pub channels: u16,
    /// Samples per second.
    pub sample_rate: u32,
    /// Block alignment.
    pub block_align: u16,
    /// Bits per sample for PCM (8 or 16).
    pub bits_per_sample: u16,
}

impl MiniWaveFormat {
    fn from_raw(raw: u32) -> Self {
        let bits = if (raw >> 31) & 1 == 1 { 16 } else { 8 };
        Self {
            tag: WaveFormatTag::from_raw(raw),
            channels: ((raw >> 2) & 7) as u16,
            sample_rate: (raw >> 5) & 0x3ffff,
            block_align: ((raw >> 23) & 0xff) as u16,
            bits_per_sample: bits,
        }
    }
}

/// One wave entry.
#[derive(Debug, Clone, Copy)]
pub struct WaveEntry {
    /// Codec and format.
    pub format: MiniWaveFormat,
    /// Byte offset inside the wave-data segment.
    pub play_offset: u32,
    /// Length in bytes.
    pub play_length: u32,
    /// Loop start in samples.
    pub loop_start: u32,
    /// Loop length in samples.
    pub loop_length: u32,
    /// Duration in samples.
    pub duration: u32,
}

/// XWB failures.
#[derive(Debug, Error)]
pub enum XwbError {
    /// File I/O failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Signature is not `WBND`.
    #[error("not an XWB wave bank")]
    BadMagic,
    /// Header version is not supported.
    #[error("unsupported XWB header version {0}")]
    UnsupportedHeader(u32),
    /// A segment is outside the file.
    #[error("invalid XWB segment {0}")]
    InvalidSegment(&'static str),
    /// Metadata is truncated or inconsistent.
    #[error("malformed XWB metadata: {0}")]
    Malformed(&'static str),
    /// Compact banks are not supported yet.
    #[error("compact XWB banks are not supported yet")]
    CompactUnsupported,
    /// The bank declares an implausible number of entries.
    #[error("XWB entry count {0} is too large")]
    TooManyEntries(u32),
    /// An entry points outside the wave-data segment.
    #[error("XWB entry {0} points outside the wave data")]
    EntryOutOfRange(usize),
    /// The entry codec cannot be decoded.
    #[error("unsupported XWB codec {0:?}")]
    UnsupportedCodec(WaveFormatTag),
    /// PCM decoding failed.
    #[error(transparent)]
    Audio(#[from] AudioError),
    /// ADPCM decoding failed.
    #[error(transparent)]
    Adpcm(#[from] AdpcmError),
}

/// Lazily-readable XACT wave bank.
pub struct WaveBank {
    file: File,
    file_len: u64,
    wave_data_offset: u64,
    bank_name: String,
    alignment: u32,
    entries: Vec<WaveEntry>,
}

impl WaveBank {
    /// Opens a wave bank and reads its metadata.
    pub fn open(path: &Path) -> Result<Self, XwbError> {
        let mut file = File::open(path)?;
        let file_len = file.metadata()?.len();
        let header = read_at(&mut file, 0, HEADER_SIZE)?;
        if &header[..4] != b"WBND" {
            return Err(XwbError::BadMagic);
        }
        let tool_version = u32_at(&header, 4);
        let header_version = u32_at(&header, 8);
        let _ = tool_version;
        if header_version != 44 {
            return Err(XwbError::UnsupportedHeader(header_version));
        }
        let mut segments = [(0u32, 0u32); SEGMENTS];
        for (index, segment) in segments.iter_mut().enumerate() {
            let base = 12 + index * 8;
            *segment = (u32_at(&header, base), u32_at(&header, base + 4));
        }
        let bank_region = segments[0];
        let entry_region = segments[1];
        let wave_region = segments[4];
        let in_file = |offset: u32, length: u32| -> bool {
            u64::from(offset) + u64::from(length) <= file_len
        };
        if !in_file(bank_region.0, bank_region.1) || bank_region.1 < BANK_DATA_SIZE as u32 {
            return Err(XwbError::InvalidSegment("bank data"));
        }
        if !in_file(entry_region.0, entry_region.1) {
            return Err(XwbError::InvalidSegment("entry metadata"));
        }
        if u64::from(wave_region.0) > file_len {
            return Err(XwbError::InvalidSegment("wave data"));
        }

        let bank = read_at(&mut file, u64::from(bank_region.0), BANK_DATA_SIZE)?;
        let flags = u32_at(&bank, 0);
        let entry_count = u32_at(&bank, 4);
        if entry_count > MAX_ENTRIES {
            return Err(XwbError::TooManyEntries(entry_count));
        }
        if flags & 0x0002_0000 != 0 {
            return Err(XwbError::CompactUnsupported);
        }
        let bank_name = bank[8..72]
            .iter()
            .take_while(|byte| **byte != 0)
            .map(|byte| char::from(*byte))
            .collect();
        let entry_size = u32_at(&bank, 72);
        let alignment = u32_at(&bank, 80);
        if entry_size != ENTRY_SIZE as u32 {
            return Err(XwbError::Malformed("entry size"));
        }
        let needed = u64::from(entry_count) * ENTRY_SIZE as u64;
        if u64::from(entry_region.1) < needed {
            return Err(XwbError::Malformed("entry metadata length"));
        }
        let metadata = read_at(&mut file, u64::from(entry_region.0), needed as usize)?;
        let wave_data_offset = u64::from(wave_region.0);
        let mut entries = Vec::with_capacity(entry_count as usize);
        for index in 0..entry_count as usize {
            let base = index * ENTRY_SIZE;
            let flags_and_duration = u32_at(&metadata, base);
            let format = MiniWaveFormat::from_raw(u32_at(&metadata, base + 4));
            let play_offset = u32_at(&metadata, base + 8);
            let play_length = u32_at(&metadata, base + 12);
            let loop_start = u32_at(&metadata, base + 16);
            let loop_length = u32_at(&metadata, base + 20);
            if wave_data_offset + u64::from(play_offset) + u64::from(play_length) > file_len {
                return Err(XwbError::EntryOutOfRange(index));
            }
            entries.push(WaveEntry {
                format,
                play_offset,
                play_length,
                loop_start,
                loop_length,
                duration: flags_and_duration >> 4,
            });
        }
        Ok(Self {
            file,
            file_len,
            wave_data_offset,
            bank_name,
            alignment,
            entries,
        })
    }

    /// Bank name.
    #[must_use]
    pub fn bank_name(&self) -> &str {
        &self.bank_name
    }

    /// Entry alignment.
    #[must_use]
    pub fn alignment(&self) -> u32 {
        self.alignment
    }

    /// Number of waves.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the bank has no waves.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Entry metadata.
    #[must_use]
    pub fn entry(&self, index: usize) -> Option<&WaveEntry> {
        self.entries.get(index)
    }

    /// Reads one wave's stored bytes.
    pub fn wave(&mut self, index: usize) -> Result<Vec<u8>, XwbError> {
        let entry = *self
            .entries
            .get(index)
            .ok_or(XwbError::EntryOutOfRange(index))?;
        let offset = self.wave_data_offset + u64::from(entry.play_offset);
        if offset + u64::from(entry.play_length) > self.file_len {
            return Err(XwbError::EntryOutOfRange(index));
        }
        read_at(&mut self.file, offset, entry.play_length as usize)
    }

    /// Decodes one wave into playable audio.
    pub fn decode(&mut self, index: usize) -> Result<Sound, XwbError> {
        let entry = *self
            .entries
            .get(index)
            .ok_or(XwbError::EntryOutOfRange(index))?;
        let data = self.wave(index)?;
        match entry.format.tag {
            WaveFormatTag::Pcm => {
                let mut format = Vec::with_capacity(16);
                format.extend_from_slice(&1u16.to_le_bytes());
                format.extend_from_slice(&entry.format.channels.to_le_bytes());
                format.extend_from_slice(&entry.format.sample_rate.to_le_bytes());
                let block = u32::from(entry.format.block_align);
                format.extend_from_slice(&(entry.format.sample_rate * block).to_le_bytes());
                format.extend_from_slice(&entry.format.block_align.to_le_bytes());
                format.extend_from_slice(&entry.format.bits_per_sample.to_le_bytes());
                Ok(Sound::from_wave(&format, &data)?)
            }
            WaveFormatTag::Adpcm => {
                // XACT stores a per-channel compressed alignment; the real
                // MS ADPCM block is (stored + 22) bytes per channel.
                let block =
                    (u32::from(entry.format.block_align) + 22) * u32::from(entry.format.channels);
                let block =
                    usize::try_from(block).map_err(|_| XwbError::Malformed("block size"))?;
                let block_u16 =
                    u16::try_from(block).map_err(|_| XwbError::Malformed("block size"))?;
                // XACT may leave a partial final block; it is at most one
                // block (a few milliseconds) and is ignored.
                let usable = data.len() - data.len() % block;
                if usable == 0 {
                    return Err(XwbError::Adpcm(AdpcmError::NotBlockAligned));
                }
                let pcm = decode_ms_adpcm(&data[..usable], entry.format.channels, block_u16)?;
                let samples = pcm
                    .iter()
                    .map(|sample| f32::from(*sample) / 32_768.0)
                    .collect();
                Ok(Sound::from_samples(
                    samples,
                    entry.format.channels,
                    entry.format.sample_rate,
                )?)
            }
            other => Err(XwbError::UnsupportedCodec(other)),
        }
    }
}

fn read_at(file: &mut File, offset: u64, length: usize) -> Result<Vec<u8>, XwbError> {
    file.seek(SeekFrom::Start(offset))?;
    let mut buffer = vec![0; length];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

fn u32_at(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ])
}
