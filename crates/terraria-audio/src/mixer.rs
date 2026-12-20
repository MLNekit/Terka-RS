//! Software voice mixer.

// Sample positions are f64; per-frame interpolation is intentionally f32.
#![allow(clippy::cast_precision_loss)]

use std::sync::Arc;

use crate::dsp::DspChain;
use crate::sound::Sound;

#[derive(Debug, Clone)]
struct Voice {
    sound: Arc<Sound>,
    position: f64,
    volume: f32,
    loop_region: Option<(usize, usize)>,
}

/// Mixes overlapping sounds into an interleaved output buffer.
#[derive(Debug, Clone)]
pub struct Mixer {
    sample_rate: u32,
    channels: u16,
    voices: Vec<Voice>,
    dsp: DspChain,
}

impl Mixer {
    /// Creates a mixer for the output device format.
    #[must_use]
    pub fn new(sample_rate: u32, channels: u16) -> Self {
        Self {
            sample_rate,
            channels: channels.max(1),
            voices: Vec::new(),
            dsp: DspChain::new(),
        }
    }

    /// Mutable DSP chain applied to the mixed output.
    pub fn dsp_mut(&mut self) -> &mut DspChain {
        &mut self.dsp
    }

    /// Replaces the DSP chain.
    pub fn set_dsp(&mut self, dsp: DspChain) {
        self.dsp = dsp;
    }

    /// Number of active voices.
    #[must_use]
    pub fn voice_count(&self) -> usize {
        self.voices.len()
    }

    /// Starts playing `sound`.
    pub fn play(&mut self, sound: Arc<Sound>, volume: f32) {
        self.play_looping(sound, volume, 0, 0);
    }

    /// Starts playing `sound`, looping `[start, end)` frames when valid.
    pub fn play_looping(
        &mut self,
        sound: Arc<Sound>,
        volume: f32,
        loop_start: usize,
        loop_end: usize,
    ) {
        if sound.frame_count() == 0 {
            return;
        }
        let loop_region = if loop_start < loop_end && loop_end <= sound.frame_count() {
            Some((loop_start, loop_end))
        } else {
            None
        };
        self.voices.push(Voice {
            sound,
            position: 0.0,
            volume: volume.max(0.0),
            loop_region,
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
                if let Some((start, end)) = voice.loop_region
                    && position >= end as f64
                {
                    let length = (end - start) as f64;
                    position = start as f64 + (position - end as f64) % length;
                }
            }
            voice.position = position;
        }
        self.dsp.process(output, self.channels);
        self.voices.retain(|voice| {
            voice.loop_region.is_some() || (voice.position as usize) < voice.sound.frame_count()
        });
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
    fn looping_voice_wraps_at_the_loop_end() {
        let mut mixer = Mixer::new(44_100, 1);
        mixer.play_looping(mono(vec![0.0, 1.0, 2.0, 3.0], 44_100), 1.0, 1, 3);
        let mut output = [0.0; 6];
        mixer.mix(&mut output);
        assert_eq!(output, [0.0, 1.0, 2.0, 1.0, 2.0, 1.0]);
    }

    #[test]
    fn mixer_applies_its_dsp_chain() {
        let mut mixer = Mixer::new(44_100, 1);
        let mut chain = DspChain::new();
        chain.push(crate::dsp::DspEffect::Echo(crate::dsp::Echo::new(
            1, 0.0, 1.0, 1,
        )));
        mixer.set_dsp(chain);
        mixer.play(mono(vec![1.0], 44_100), 1.0);
        let mut output = [0.0; 3];
        mixer.mix(&mut output);
        assert!(output[1] > 0.0);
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
