//! Microsoft ADPCM decoding for XACT wave banks.
//!
//! Each block stores, grouped by field across channels: predictors, initial
//! deltas, `sample1` and `sample2`. The first two output samples are
//! `sample2` then `sample1`; the remaining samples come from 4-bit nibbles.

use thiserror::Error;

/// ADPCM decoding failures.
#[derive(Debug, Error)]
pub enum AdpcmError {
    /// No channels or too many.
    #[error("invalid channel count {0}")]
    InvalidChannels(u16),
    /// A block cannot hold the per-channel header.
    #[error("block alignment {block_align} is too small for {channels} channels")]
    BlockTooSmall {
        /// Block alignment in bytes.
        block_align: u16,
        /// Channel count.
        channels: u16,
    },
    /// Data does not contain whole blocks.
    #[error("ADPCM data is not aligned to whole blocks")]
    NotBlockAligned,
    /// Predictor index is outside the standard table.
    #[error("invalid ADPCM predictor {0}")]
    InvalidPredictor(u8),
}

const COEFFICIENTS: [(i32, i32); 7] = [
    (256, 0),
    (512, -256),
    (0, 0),
    (192, 64),
    (240, 0),
    (460, -208),
    (392, -232),
];

const ADAPTATION: [i32; 16] = [
    230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230,
];

/// Decodes Microsoft ADPCM into interleaved `i16` samples.
pub fn decode_ms_adpcm(
    data: &[u8],
    channels: u16,
    block_align: u16,
) -> Result<Vec<i16>, AdpcmError> {
    if !(1..=8).contains(&channels) {
        return Err(AdpcmError::InvalidChannels(channels));
    }
    let channels = usize::from(channels);
    let block_align = usize::from(block_align);
    let header = 7 * channels;
    if block_align <= header {
        return Err(AdpcmError::BlockTooSmall {
            block_align: block_align as u16,
            channels: channels as u16,
        });
    }
    if !data.len().is_multiple_of(block_align) {
        return Err(AdpcmError::NotBlockAligned);
    }
    let mut out = Vec::new();
    for block in data.chunks_exact(block_align) {
        let mut position = 0;
        let mut predictors = vec![0u8; channels];
        for predictor in &mut predictors {
            *predictor = block[position];
            position += 1;
        }
        let mut deltas = vec![0i32; channels];
        for delta in &mut deltas {
            *delta = i32::from(read_i16(block, position));
            position += 2;
        }
        let mut sample1 = vec![0i32; channels];
        for sample in &mut sample1 {
            *sample = i32::from(read_i16(block, position));
            position += 2;
        }
        let mut sample2 = vec![0i32; channels];
        for sample in &mut sample2 {
            *sample = i32::from(read_i16(block, position));
            position += 2;
        }
        for predictor in &predictors {
            if usize::from(*predictor) >= COEFFICIENTS.len() {
                return Err(AdpcmError::InvalidPredictor(*predictor));
            }
        }

        for sample in &sample2 {
            out.push(clamp_i16(*sample));
        }
        for sample in &sample1 {
            out.push(clamp_i16(*sample));
        }

        let mut channel = 0;
        for byte in &block[position..] {
            for nibble in [byte >> 4, byte & 0x0f] {
                let (coefficient1, coefficient2) = COEFFICIENTS[usize::from(predictors[channel])];
                let predicted =
                    (sample1[channel] * coefficient1 + sample2[channel] * coefficient2) / 256;
                let value = predicted + i32::from(sign_extend(nibble)) * deltas[channel];
                let value = clamp_i16(value);
                sample2[channel] = sample1[channel];
                sample1[channel] = i32::from(value);
                deltas[channel] = (deltas[channel] * ADAPTATION[usize::from(nibble)] / 256).max(16);
                out.push(value);
                channel = (channel + 1) % channels;
            }
        }
    }
    Ok(out)
}

fn read_i16(data: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([data[offset], data[offset + 1]])
}

fn sign_extend(nibble: u8) -> i8 {
    if nibble & 8 != 0 {
        (nibble as i8) - 16
    } else {
        nibble as i8
    }
}

fn clamp_i16(value: i32) -> i16 {
    value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_samples_are_emitted_sample2_then_sample1() {
        let mut block = vec![0u8]; // predictor 0
        block.extend_from_slice(&16i16.to_le_bytes());
        block.extend_from_slice(&1000i16.to_le_bytes());
        block.extend_from_slice(&500i16.to_le_bytes());
        block.extend_from_slice(&[0x00]); // two zero nibbles
        let decoded = decode_ms_adpcm(&block, 1, 8).unwrap();
        assert_eq!(decoded, [500, 1000, 1000, 1000]);
    }

    #[test]
    fn predictor_one_extrapolates() {
        let mut block = vec![1u8]; // predictor 1: 2*s1 - s2
        block.extend_from_slice(&16i16.to_le_bytes());
        block.extend_from_slice(&1000i16.to_le_bytes());
        block.extend_from_slice(&500i16.to_le_bytes());
        block.extend_from_slice(&[0x00]);
        let decoded = decode_ms_adpcm(&block, 1, 8).unwrap();
        assert_eq!(decoded, [500, 1000, 1500, 2000]);
    }

    #[test]
    fn stereo_header_is_grouped_by_field() {
        let mut block = vec![0u8, 1u8]; // predictors
        block.extend_from_slice(&16i16.to_le_bytes());
        block.extend_from_slice(&16i16.to_le_bytes());
        block.extend_from_slice(&100i16.to_le_bytes());
        block.extend_from_slice(&200i16.to_le_bytes());
        block.extend_from_slice(&50i16.to_le_bytes());
        block.extend_from_slice(&60i16.to_le_bytes());
        block.push(0x00);
        let decoded = decode_ms_adpcm(&block, 2, 15).unwrap();
        assert_eq!(decoded, [50, 60, 100, 200, 100, 340]);
    }

    #[test]
    fn invalid_predictor_is_rejected() {
        let mut block = vec![9u8];
        block.extend_from_slice(&[0; 7]);
        assert!(matches!(
            decode_ms_adpcm(&block, 1, 8),
            Err(AdpcmError::InvalidPredictor(9))
        ));
    }

    #[test]
    fn misaligned_data_is_rejected() {
        assert!(matches!(
            decode_ms_adpcm(&[0; 9], 1, 8),
            Err(AdpcmError::NotBlockAligned)
        ));
    }
}
