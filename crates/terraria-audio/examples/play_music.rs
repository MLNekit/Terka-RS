//! Decodes the first wave-bank entry and plays two seconds of it.

use std::sync::Arc;

use terraria_assets::TerrariaInstall;
use terraria_audio::xwb::WaveBank;
use terraria_audio::{AudioEngine, Sound};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let install = TerrariaInstall::discover(None)?;
    let path = install.content_dir().join("Wave Bank.xwb");
    let mut bank = WaveBank::open(&path)?;
    let decoded = bank.decode(0)?;
    let channels = usize::from(decoded.channels());
    let keep = (decoded.sample_rate() as usize * channels * 2).min(decoded.samples().len());
    let short = Sound::from_samples(
        decoded.samples()[..keep].to_vec(),
        decoded.channels(),
        decoded.sample_rate(),
    )?;
    let engine = AudioEngine::new()?;
    engine.play(Arc::new(short), 0.3);
    std::thread::sleep(std::time::Duration::from_secs(2));
    if let Some(error) = engine.take_error() {
        return Err(error.into());
    }
    Ok(())
}
