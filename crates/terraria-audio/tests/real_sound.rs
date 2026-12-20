//! Real Terraria sound decoding.

use std::path::Path;

use terraria_assets::xnb::Xnb;

#[test]
fn loads_a_real_terraria_sound() {
    let Some(directory) = std::env::var_os("TERRARIA_DIR") else {
        eprintln!("skipping loads_a_real_terraria_sound: TERRARIA_DIR not set");
        return;
    };
    let path = Path::new(&directory)
        .join("Content")
        .join("Sounds")
        .join("Coin_0.xnb");
    let xnb = Xnb::from_path(&path).unwrap();
    let effect = xnb.sound_effect().unwrap();
    let sound = terraria_audio::Sound::from_effect(&effect).unwrap();
    assert!(sound.sample_rate() > 0);
    assert!(sound.channels() >= 1);
    assert!(sound.frame_count() > 0);
    eprintln!(
        "Coin_0: {} Hz, {} ch, {} frames",
        sound.sample_rate(),
        sound.channels(),
        sound.frame_count()
    );
}
