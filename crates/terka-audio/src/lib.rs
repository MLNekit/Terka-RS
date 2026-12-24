//! Terraria sound loading, mixing and playback.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod adpcm;
pub mod dsp;
pub mod engine;
pub mod mixer;
pub mod sound;
pub mod xgs;
pub mod xsb;
pub mod xwb;

pub use engine::AudioEngine;
pub use mixer::Mixer;
pub use sound::Sound;
