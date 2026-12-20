//! Decoding Terraria sound payloads into interleaved `f32` samples.

// Integer PCM is normalized into f32 by design.
#![allow(clippy::cast_precision_loss)]

use terraria_assets::SoundEffect;
use thiserror::Error;

/// Decoding failures.
#[derive(Debug, Error)]
pub enum AudioError {
    /// `WAVEFORMATEX` is shorter than its fixed part.
    #[error("WAVEFORMATEX is too short")]
    FormatTooShort,
    /// Unsupported codec tag.
    #[error("unsupported audio format tag {0}")]
    UnsupportedFormat(u16),
    /// Unsupported bits per sample.
    #[error("unsupported bits per sample {0}")]
    UnsupportedBits(u16),
    /// No channels or too many.
    #[error("invalid channel count {0}")]
    InvalidChannels(u16),
    /// Implausible sample rate.
    #[error("invalid sample rate {0}")]
    InvalidSampleRate(u32),
    /// Sample bytes do not form whole frames.
    #[error("sample data is not aligned to whole frames")]
    MisalignedSamples,
}

/// Decoded interleaved audio.
#[derive(Debug, Clone)]
pub struct Sound {
    samples: Vec<f32>,
    channels: u16,
    sample_rate: u32,
}

impl Sound {
    /// Decodes a `WAVEFORMATEX` block and its sample bytes.
    pub fn from_wave(format: &[u8], data: &[u8]) -> Result<Self, AudioError> {
        if format.len() < 16 {
            return Err(AudioError::FormatTooShort);
        }
        let tag = u16::from_le_bytes([format[0], format[1]]);
        let channels = u16::from_le_bytes([format[2], format[3]]);
        let sample_rate = u32::from_le_bytes([format[4], format[5], format[6], format[7]]);
        let block_align = u16::from_le_bytes([format[12], format[13]]);
        let bits = u16::from_le_bytes([format[14], format[15]]);
        if !(1..=8).contains(&channels) {
            return Err(AudioError::InvalidChannels(channels));
        }
        if !(1_000..=384_000).contains(&sample_rate) {
            return Err(AudioError::InvalidSampleRate(sample_rate));
        }
        let bytes_per_sample = match (tag, bits) {
            (1, 8 | 16 | 24 | 32) => bits / 8,
            (3, 32) => 4,
            (1 | 3, _) => return Err(AudioError::UnsupportedBits(bits)),
            _ => return Err(AudioError::UnsupportedFormat(tag)),
        } as usize;
        let frame_bytes = usize::from(channels) * bytes_per_sample;
        if block_align != 0 && usize::from(block_align) != frame_bytes {
            return Err(AudioError::MisalignedSamples);
        }
        if !data.len().is_multiple_of(frame_bytes) {
            return Err(AudioError::MisalignedSamples);
        }
        let mut samples = Vec::with_capacity(data.len() / bytes_per_sample);
        let mut offset = 0;
        while offset + bytes_per_sample <= data.len() {
            let bytes = &data[offset..offset + bytes_per_sample];
            let value = match (tag, bits) {
                (1, 8) => (f32::from(bytes[0]) - 128.0) / 128.0,
                (1, 16) => f32::from(i16::from_le_bytes([bytes[0], bytes[1]])) / 32_768.0,
                (1, 24) => {
                    let raw = i32::from(bytes[0])
                        | (i32::from(bytes[1]) << 8)
                        | (i32::from(bytes[2]) << 16);
                    ((raw << 8) >> 8) as f32 / 8_388_608.0
                }
                (1, 32) => {
                    i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32
                        / 2_147_483_648.0
                }
                (3, 32) => f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
                _ => return Err(AudioError::UnsupportedBits(bits)),
            };
            samples.push(value);
            offset += bytes_per_sample;
        }
        Ok(Self {
            samples,
            channels,
            sample_rate,
        })
    }

    /// Decodes an XNB `SoundEffect`.
    pub fn from_effect(effect: &SoundEffect) -> Result<Self, AudioError> {
        Self::from_wave(effect.format(), effect.samples())
    }

    /// Builds a sound from already-normalized interleaved samples.
    pub fn from_samples(
        samples: Vec<f32>,
        channels: u16,
        sample_rate: u32,
    ) -> Result<Self, AudioError> {
        if !(1..=8).contains(&channels) {
            return Err(AudioError::InvalidChannels(channels));
        }
        if !(1_000..=384_000).contains(&sample_rate) {
            return Err(AudioError::InvalidSampleRate(sample_rate));
        }
        if !samples.len().is_multiple_of(usize::from(channels)) {
            return Err(AudioError::MisalignedSamples);
        }
        Ok(Self {
            samples,
            channels,
            sample_rate,
        })
    }

    /// Interleaved samples in `[-1, 1]` (floats may exceed it).
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Channel count.
    #[must_use]
    pub fn channels(&self) -> u16 {
        self.channels
    }

    /// Source sample rate.
    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Number of interleaved frames.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        self.samples.len() / usize::from(self.channels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(tag: u16, channels: u16, rate: u32, bits: u16) -> Vec<u8> {
        let block = channels * bits / 8;
        let mut out = Vec::new();
        out.extend_from_slice(&tag.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
        out.extend_from_slice(&block.to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out
    }

    #[test]
    fn pcm16_mono_is_normalized() {
        let data = [0u8, 0, 0, 64, 0, 192];
        let sound = Sound::from_wave(&format(1, 1, 44_100, 16), &data).unwrap();
        assert_eq!(sound.channels(), 1);
        assert_eq!(sound.sample_rate(), 44_100);
        assert_eq!(sound.samples(), [0.0, 0.5, -0.5]);
    }

    #[test]
    fn pcm16_stereo_keeps_interleaving() {
        let data = [1u8, 0, 2, 0];
        let sound = Sound::from_wave(&format(1, 2, 44_100, 16), &data).unwrap();
        assert_eq!(sound.frame_count(), 1);
        assert_eq!(sound.samples().len(), 2);
    }

    #[test]
    fn pcm8_is_centered_at_128() {
        let sound = Sound::from_wave(&format(1, 1, 8_000, 8), &[128, 255, 0]).unwrap();
        assert_eq!(sound.samples(), [0.0, 127.0 / 128.0, -1.0]);
    }

    #[test]
    fn float32_is_kept() {
        let data = 0.25f32.to_le_bytes();
        let sound = Sound::from_wave(&format(3, 1, 44_100, 32), &data).unwrap();
        assert_eq!(sound.samples(), [0.25]);
    }

    #[test]
    fn misaligned_data_is_rejected() {
        assert!(matches!(
            Sound::from_wave(&format(1, 2, 44_100, 16), &[0, 0, 0]),
            Err(AudioError::MisalignedSamples)
        ));
    }

    #[test]
    fn unsupported_formats_are_rejected() {
        assert!(matches!(
            Sound::from_wave(&format(2, 1, 44_100, 4), &[]),
            Err(AudioError::UnsupportedFormat(2))
        ));
    }
}
