//! Software voice mixer.

// Sample positions are f64; per-frame interpolation is intentionally f32.
#![allow(clippy::cast_precision_loss)]

use std::sync::Arc;

use crate::sound::Sound;

#[derive(Debug, Clone)]
struct Voice {
    sound: Arc<Sound>,
    position: f64,
    volume: f32,
}

/// Mixes overlapping sounds into an interleaved output buffer.
#[derive(Debug, Clone)]
pub struct Mixer {
    sample_rate: u32,
    channels: u16,
    voices: Vec<Voice>,
}

impl Mixer {
    /// Creates a mixer for the output device format.
    #[must_use]
    pub fn new(sample_rate: u32, channels: u16) -> Self {
        Self {
            sample_rate,
            channels: channels.max(1),
            voices: Vec::new(),
        }
    }

    /// Number of active voices.
    #[must_use]
    pub fn voice_count(&self) -> usize {
        self.voices.len()
    }

    /// Starts playing `sound`.
    pub fn play(&mut self, sound: Arc<Sound>, volume: f32) {
        if sound.frame_count() == 0 {
            return;
        }
        self.voices.push(Voice {
            sound,
            position: 0.0,
            volume: volume.max(0.0),
        });
    }

    /// Fills `output` with mixed samples and drops finished voices.
    pub fn mix(&mut self, output: &mut [f32]) {
        output.fill(0.0);
        let channels = usize::from(self.channels);
        for voice in &mut self.voices {
            let source_channels = usize::from(voice.sound.channels());
            let frames = voice.sound.frame_count();
            let step = f64::from(voice.sound.sample_rate()) / f64::from(self.sample_rate);
            let mut position = voice.position;
            for frame in output.chunks_mut(channels) {
                let index = position as usize;
                if index >= frames {
                    break;
                }
                let fraction = (position - index as f64) as f32;
                let next = (index + 1).min(frames - 1);
                for (channel, out) in frame.iter_mut().enumerate() {
                    let source_channel = if source_channels == 1 {
                        0
                    } else {
                        channel.min(source_channels - 1)
                    };
                    let current_sample =
                        voice.sound.samples()[index * source_channels + source_channel];
                    let next_sample =
                        voice.sound.samples()[next * source_channels + source_channel];
                    *out +=
                        (current_sample + (next_sample - current_sample) * fraction) * voice.volume;
                }
                position += step;
            }
            voice.position = position;
        }
        self.voices
            .retain(|voice| (voice.position as usize) < voice.sound.frame_count());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mono(samples: Vec<f32>, rate: u32) -> Arc<Sound> {
        Arc::new(Sound::from_samples(samples, 1, rate).unwrap())
    }

    #[test]
    fn mono_is_duplicated_to_stereo() {
        let mut mixer = Mixer::new(44_100, 2);
        mixer.play(mono(vec![1.0, -1.0], 44_100), 1.0);
        let mut output = [0.0; 4];
        mixer.mix(&mut output);
        assert_eq!(output, [1.0, 1.0, -1.0, -1.0]);
    }

    #[test]
    fn a_voice_stops_at_the_end() {
        let mut mixer = Mixer::new(44_100, 1);
        mixer.play(mono(vec![0.5], 44_100), 1.0);
        let mut output = [0.0; 4];
        mixer.mix(&mut output);
        assert_eq!(output[0], 0.5);
        assert_eq!(output[1..], [0.0, 0.0, 0.0]);
        assert_eq!(mixer.voice_count(), 0);
    }

    #[test]
    fn volume_scales_the_voice() {
        let mut mixer = Mixer::new(44_100, 1);
        mixer.play(mono(vec![1.0], 44_100), 0.25);
        let mut output = [0.0; 1];
        mixer.mix(&mut output);
        assert_eq!(output[0], 0.25);
    }

    #[test]
    fn resampling_interpolates() {
        let mut mixer = Mixer::new(44_100, 1);
        mixer.play(mono(vec![1.0, 0.0], 22_050), 1.0);
        let mut output = [0.0; 3];
        mixer.mix(&mut output);
        assert_eq!(output, [1.0, 0.5, 0.0]);
    }

    #[test]
    fn voices_sum() {
        let mut mixer = Mixer::new(44_100, 1);
        mixer.play(mono(vec![0.5], 44_100), 1.0);
        mixer.play(mono(vec![0.25], 44_100), 1.0);
        let mut output = [0.0; 1];
        mixer.mix(&mut output);
        assert_eq!(output[0], 0.75);
    }
}
