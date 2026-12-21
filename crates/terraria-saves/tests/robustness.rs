//! The world parser must reject corrupted saves without panicking.

use std::path::PathBuf;

use terraria_saves::world::WorldFile;

/// Deterministic pseudo-random value below `bound`, so failures reproduce.
#[allow(clippy::cast_possible_truncation)] // bounded by the buffer length
fn random(state: &mut u64, bound: usize) -> usize {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*state >> 33) as usize % bound
}

fn real_world(name: &str) -> Option<Vec<u8>> {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!("skipping {name}: TERRARIA_WORLD not set");
        return None;
    };
    Some(std::fs::read(PathBuf::from(path)).unwrap())
}

#[test]
fn corrupted_worlds_never_panic() {
    let Some(bytes) = real_world("corrupted_worlds_never_panic") else {
        return;
    };
    let mut state = 0x5eed_u64;
    for round in 0..32 {
        let mut corrupted = bytes.clone();
        for _ in 0..=random(&mut state, 8) {
            let index = random(&mut state, corrupted.len());
            corrupted[index] ^= 1u8 << random(&mut state, 8);
        }
        // Rejections are fine; a lucky parse must decode and re-encode without
        // panicking. A panic fails the test by itself.
        if let Ok(world) = WorldFile::parse(&corrupted) {
            let _ = world.tiles();
            let _ = world.footer();
            let _ = world.to_bytes();
        }
        let _ = round;
    }
}

#[test]
fn truncated_worlds_are_rejected() {
    let Some(bytes) = real_world("truncated_worlds_are_rejected") else {
        return;
    };
    for cut in [0, 10, 100, 1000, bytes.len() / 2, bytes.len() - 1] {
        // Parsing is lazy, so a truncated file is only rejected once its
        // sections are actually decoded.
        let rejected = match WorldFile::parse(&bytes[..cut]) {
            Err(_) => true,
            Ok(world) => world.tiles().is_err() || world.footer().is_err(),
        };
        assert!(rejected, "truncation at {cut} was accepted");
    }
}
