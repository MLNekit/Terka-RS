//! `SoundEffect` asset decoding.
//!
//! XNA stores: the `WAVEFORMATEX` block length and bytes, the sample data
//! length and bytes, loop start, loop length and duration in milliseconds.
//! The format block is kept raw so callers can decide which codecs to accept;
//! this crate only guarantees that the container is structurally valid.

use super::reader::ByteReader;
use super::{Xnb, XnbError};

/// Smallest valid `WAVEFORMATEX` (PCM without an extension).
const MIN_FORMAT_BYTES: usize = 16;
/// Largest accepted format block; real files use 16–18 bytes plus extensions.
const MAX_FORMAT_BYTES: usize = 1 << 20;
/// Largest accepted sample payload.
const MAX_SAMPLE_BYTES: usize = 256 << 20;

/// A decoded `SoundEffect` asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundEffect {
    format: Vec<u8>,
    samples: Vec<u8>,
    loop_start: i32,
    loop_length: i32,
    duration_ms: i32,
}

impl SoundEffect {
    /// Parses the payload written by XNA's `SoundEffectReader`.
    pub fn parse(data: &[u8]) -> Result<Self, XnbError> {
        let mut r = ByteReader::new(data);
        let format_len = r.i32()?;
        if format_len < 0 || (format_len as usize) < MIN_FORMAT_BYTES {
            return Err(XnbError::InvalidSoundFormatLength(format_len));
        }
        let format_len = format_len as usize;
        if format_len > MAX_FORMAT_BYTES {
            return Err(XnbError::AssetTooLarge {
                kind: "sound format",
                size: format_len,
            });
        }
        let format = r.take(format_len)?.to_vec();

        let sample_len = r.i32()?;
        if sample_len < 0 {
            return Err(XnbError::InvalidLength(sample_len));
        }
        let sample_len = sample_len as usize;
        if sample_len > MAX_SAMPLE_BYTES {
            return Err(XnbError::AssetTooLarge {
                kind: "sound samples",
                size: sample_len,
            });
        }
        let samples = r.take(sample_len)?.to_vec();

        let loop_start = r.i32()?;
        let loop_length = r.i32()?;
        let duration_ms = r.i32()?;
        if loop_start < 0 || loop_length < 0 {
            return Err(XnbError::InvalidSoundLoop {
                start: loop_start,
                length: loop_length,
            });
        }
        if duration_ms < 0 {
            return Err(XnbError::InvalidLength(duration_ms));
        }
        if !r.is_empty() {
            return Err(XnbError::TrailingBytes(r.remaining()));
        }
        Ok(Self {
            format,
            samples,
            loop_start,
            loop_length,
            duration_ms,
        })
    }

    /// Raw `WAVEFORMATEX` bytes.
    #[must_use]
    pub fn format(&self) -> &[u8] {
        &self.format
    }

    /// Raw sample bytes in the codec described by [`Self::format`].
    #[must_use]
    pub fn samples(&self) -> &[u8] {
        &self.samples
    }

    /// Loop start in bytes.
    #[must_use]
    pub fn loop_start(&self) -> i32 {
        self.loop_start
    }

    /// Loop length in bytes.
    #[must_use]
    pub fn loop_length(&self) -> i32 {
        self.loop_length
    }

    /// Duration in milliseconds as stored by the content pipeline.
    #[must_use]
    pub fn duration_ms(&self) -> i32 {
        self.duration_ms
    }

    /// Wraps the stored format and samples in a RIFF/WAVE file.
    #[must_use]
    pub fn to_wav(&self) -> Vec<u8> {
        let format_len = self.format.len() as u32;
        let data_len = self.samples.len() as u32;
        let riff_size = 4 + 8 + format_len + 8 + data_len;
        let mut out = Vec::with_capacity(8 + riff_size as usize);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&riff_size.to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&format_len.to_le_bytes());
        out.extend_from_slice(&self.format);
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(&self.samples);
        out
    }
}

impl Xnb {
    /// Parses the primary object as a `SoundEffect`.
    pub fn sound_effect(&self) -> Result<SoundEffect, XnbError> {
        let reader = self.primary_reader().type_name();
        if reader != "SoundEffectReader" {
            return Err(XnbError::WrongReader {
                expected: "SoundEffectReader",
                found: reader.to_owned(),
            });
        }
        SoundEffect::parse(self.primary_data())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_wraps_the_stored_format_and_samples() {
        let format: Vec<u8> = (0..16).collect();
        let sound = SoundEffect {
            format: format.clone(),
            samples: vec![1, 2, 3, 4],
            loop_start: 0,
            loop_length: 0,
            duration_ms: 1,
        };
        let wav = sound.to_wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(wav[4..8].try_into().unwrap()), 40);
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(u32::from_le_bytes(wav[16..20].try_into().unwrap()), 16);
        assert_eq!(&wav[20..36], format);
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 4);
        assert_eq!(&wav[44..48], [1, 2, 3, 4]);
    }
}
