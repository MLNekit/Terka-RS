//! cpal output backend.

use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use thiserror::Error;

use crate::mixer::Mixer;
use crate::sound::Sound;

/// Playback initialization failures.
#[derive(Debug, Error)]
pub enum EngineError {
    /// The host has no default output device.
    #[error("no audio output device")]
    NoDevice,
    /// The audio backend reported an error.
    #[error("audio backend: {0}")]
    Backend(String),
    /// The device's sample format is not supported.
    #[error("unsupported sample format {0:?}")]
    UnsupportedFormat(SampleFormat),
}

/// Open audio output stream with a software mixer.
pub struct AudioEngine {
    _stream: Stream,
    mixer: Arc<Mutex<Mixer>>,
    errors: Arc<Mutex<Option<String>>>,
    sample_rate: u32,
    channels: u16,
}

impl AudioEngine {
    /// Opens the default output device and starts the stream.
    pub fn new() -> Result<Self, EngineError> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or(EngineError::NoDevice)?;
        let supported = device
            .default_output_config()
            .map_err(|err| EngineError::Backend(err.to_string()))?;
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let mixer = Arc::new(Mutex::new(Mixer::new(config.sample_rate, config.channels)));
        let errors = Arc::new(Mutex::new(None));
        let stream = match sample_format {
            SampleFormat::F32 => build_stream::<f32>(&device, &config, &mixer, &errors),
            SampleFormat::I16 => build_stream::<i16>(&device, &config, &mixer, &errors),
            SampleFormat::U16 => build_stream::<u16>(&device, &config, &mixer, &errors),
            other => Err(EngineError::UnsupportedFormat(other)),
        }?;
        stream
            .play()
            .map_err(|err| EngineError::Backend(err.to_string()))?;
        Ok(Self {
            _stream: stream,
            mixer,
            errors,
            sample_rate: config.sample_rate,
            channels: config.channels,
        })
    }

    /// Plays a decoded sound.
    pub fn play(&self, sound: Arc<Sound>, volume: f32) {
        self.play_looping(sound, volume, 0, 0);
    }

    /// Plays a decoded sound, looping `[loop_start, loop_end)` when valid.
    pub fn play_looping(&self, sound: Arc<Sound>, volume: f32, loop_start: usize, loop_end: usize) {
        if let Ok(mut mixer) = self.mixer.lock() {
            mixer.play_looping(sound, volume, loop_start, loop_end);
        }
    }

    /// Device sample rate.
    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Device channel count.
    #[must_use]
    pub fn channels(&self) -> u16 {
        self.channels
    }

    /// Takes the last stream error, if any.
    pub fn take_error(&self) -> Option<String> {
        self.errors.lock().ok().and_then(|mut slot| slot.take())
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    mixer: &Arc<Mutex<Mixer>>,
    errors: &Arc<Mutex<Option<String>>>,
) -> Result<Stream, EngineError>
where
    T: SizedSample + FromSample<f32>,
{
    let mixer = Arc::clone(mixer);
    let errors = Arc::clone(errors);
    let mut scratch = Vec::<f32>::new();
    device
        .build_output_stream(
            *config,
            move |data: &mut [T], _| {
                if scratch.len() < data.len() {
                    scratch.resize(data.len(), 0.0);
                }
                let buffer = &mut scratch[..data.len()];
                if let Ok(mut mixer) = mixer.lock() {
                    mixer.mix(buffer);
                } else {
                    buffer.fill(0.0);
                }
                for (out, sample) in data.iter_mut().zip(buffer.iter()) {
                    *out = T::from_sample(*sample);
                }
            },
            move |err| {
                if let Ok(mut slot) = errors.lock() {
                    *slot = Some(err.to_string());
                }
            },
            None,
        )
        .map_err(|err| EngineError::Backend(err.to_string()))
}
