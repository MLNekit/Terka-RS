//! Decodes the first wave-bank entry and plays two seconds of it.

use std::sync::Arc;

use terraria_assets::TerrariaInstall;
use terraria_audio::AudioEngine;
use terraria_audio::xsb::CueMap;
use terraria_audio::xwb::WaveBank;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let install = TerrariaInstall::discover(None)?;
    let cues = CueMap::open(&install.content_dir().join("Sound Bank.xsb"))?;
    let wave = cues.wave_for("Music_1").unwrap_or(0);
    let path = install.content_dir().join("Wave Bank.xwb");
    let mut bank = WaveBank::open(&path)?;
    let entry = *bank.entry(wave).ok_or("wave entry")?;
    let decoded = bank.decode(wave)?;
    let engine = AudioEngine::new()?;
    let loop_start = entry.loop_start as usize;
    let loop_end = loop_start + entry.loop_length as usize;
    if entry.loop_length > 0 && loop_end <= decoded.frame_count() {
        engine.play_looping(Arc::new(decoded), 0.3, loop_start, loop_end);
    } else {
        engine.play(Arc::new(decoded), 0.3);
    }
    std::thread::sleep(std::time::Duration::from_secs(2));
    if let Some(error) = engine.take_error() {
        return Err(error.into());
    }
    Ok(())
}
