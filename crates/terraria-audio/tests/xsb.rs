//! XSB cue mapping tests.

use std::path::Path;

use terraria_audio::xsb::CueMap;

fn put_u16(data: &mut [u8], offset: usize, value: u16) {
    data[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn put_u32(data: &mut [u8], offset: usize, value: u32) {
    data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn synthetic_xsb() -> Vec<u8> {
    let mut data = vec![0u8; 0x200];
    data[..4].copy_from_slice(b"SDBK");
    put_u16(&mut data, 4, 46);
    put_u16(&mut data, 0x13, 2); // simple cues
    put_u16(&mut data, 0x15, 0); // complex cues
    data[0x1b] = 1; // wave banks
    put_u16(&mut data, 0x1c, 2); // sounds
    put_u32(&mut data, 0x1e, 16); // cue names size
    put_u32(&mut data, 0x22, 0x80); // simple cues
    put_u32(&mut data, 0x26, u32::MAX); // complex cues
    put_u32(&mut data, 0x2a, 0x180); // cue names
    put_u32(&mut data, 0x3a, 0x100); // wave banks
    put_u32(&mut data, 0x42, 0x90); // name offsets
    put_u32(&mut data, 0x46, 0xa0); // sounds

    put_u32(&mut data, 0x81, 0xa0); // cue 0 sound
    put_u32(&mut data, 0x86, 0xb0); // cue 1 sound
    put_u32(&mut data, 0x90, 0x180); // name 0
    put_u32(&mut data, 0x96, 0x188); // name 1
    data[0xaf] = 0; // sound 0 flags
    data[0xb0] = 0; // sound 1 flags
    data[0xa9..0xab].copy_from_slice(&3i16.to_le_bytes());
    data[0xb9..0xbb].copy_from_slice(&7i16.to_le_bytes());
    data[0x180..0x190].copy_from_slice(b"Music_A\0Music_B\0");
    data
}

#[test]
fn synthetic_cues_map_to_waves() {
    let map = CueMap::parse(&synthetic_xsb()).unwrap();
    assert_eq!(map.len(), 2);
    assert_eq!(map.wave_for("Music_A"), Some(3));
    assert_eq!(map.wave_for("Music_B"), Some(7));
    assert_eq!(map.wave_for("missing"), None);
}

#[test]
fn bad_magic_is_rejected() {
    let mut data = synthetic_xsb();
    data[0] = b'X';
    assert!(CueMap::parse(&data).is_err());
}

#[test]
fn unsupported_version_is_rejected() {
    let mut data = synthetic_xsb();
    put_u16(&mut data, 4, 45);
    assert!(CueMap::parse(&data).is_err());
}

#[test]
fn out_of_range_offsets_are_rejected() {
    let mut data = synthetic_xsb();
    put_u32(&mut data, 0x42, 0xffff_fff0);
    assert!(CueMap::parse(&data).is_err());
}

#[test]
fn real_sound_bank_maps_music_cues() {
    let Some(directory) = std::env::var_os("TERRARIA_DIR") else {
        eprintln!("skipping real_sound_bank_maps_music_cues: TERRARIA_DIR not set");
        return;
    };
    let path = Path::new(&directory).join("Content").join("Sound Bank.xsb");
    let map = CueMap::open(&path).unwrap();
    assert_eq!(map.len(), 104);
    assert_eq!(map.wave_for("Music_1"), Some(2));
    assert_eq!(map.wave_for("Music_2"), Some(1));
    assert_eq!(map.wave_for("Music_3"), Some(0));
}
