//! Plays Terraria's `Coin_0` sound for one second.

use std::sync::Arc;

use terraria_assets::TerrariaInstall;
use terraria_assets::xnb::Xnb;
use terraria_audio::{AudioEngine, Sound};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let install = TerrariaInstall::discover(None)?;
    let path = install.content_dir().join("Sounds").join("Coin_0.xnb");
    let xnb = Xnb::from_path(&path)?;
    let effect = xnb.sound_effect()?;
    let sound = Arc::new(Sound::from_effect(&effect)?);
    let engine = AudioEngine::new()?;
    engine.play(sound, 0.5);
    std::thread::sleep(std::time::Duration::from_secs(1));
    if let Some(error) = engine.take_error() {
        return Err(error.into());
    }
    Ok(())
}
