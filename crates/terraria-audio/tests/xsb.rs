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

fn base_complex_xsb(flags: u8, target: u32) -> Vec<u8> {
    let mut data = vec![0u8; 0x200];
    data[..4].copy_from_slice(b"SDBK");
    put_u16(&mut data, 4, 46);
    put_u16(&mut data, 0x13, 0); // simple cues
    put_u16(&mut data, 0x15, 1); // complex cues
    data[0x1b] = 1;
    put_u16(&mut data, 0x1c, 1); // sounds
    put_u32(&mut data, 0x22, 0x80);
    put_u32(&mut data, 0x26, 0x80);
    put_u32(&mut data, 0x2a, 0x180);
    put_u32(&mut data, 0x3a, 0x100);
    put_u32(&mut data, 0x42, 0x90);
    put_u32(&mut data, 0x46, 0xd0);
    put_u32(&mut data, 0x90, 0x180);
    put_u16(&mut data, 0x94, u16::MAX);
    data[0x80] = flags;
    put_u32(&mut data, 0x81, target);
    data[0x180..0x18a].copy_from_slice(b"Music_Var\0");
    data
}

#[test]
fn variation_waves_map_to_multiple_targets() {
    let mut data = base_complex_xsb(0, 0xc0);
    put_u32(&mut data, 0xc0, 2); // two entries, type 0
    let mut offset = 0xc8;
    for wave in [4i16, 5] {
        data[offset..offset + 2].copy_from_slice(&wave.to_le_bytes());
        offset += 5;
    }
    let map = CueMap::parse(&data).unwrap();
    let cues = map.cues("Music_Var").unwrap();
    assert_eq!(cues.len(), 2);
    assert_eq!(cues[0].wave_index, 4);
    assert_eq!(cues[1].wave_index, 5);
    assert_eq!(map.wave_for("Music_Var"), Some(4));
}

#[test]
fn complex_cue_can_point_directly_to_a_sound() {
    let mut data = base_complex_xsb(4, 0xd0);
    data[0xd0] = 0; // simple sound
    data[0xd9..0xdb].copy_from_slice(&7i16.to_le_bytes());
    let map = CueMap::parse(&data).unwrap();
    assert_eq!(map.wave_for("Music_Var"), Some(7));
}

#[test]
fn variation_can_point_to_a_sound() {
    let mut data = base_complex_xsb(0, 0xc0);
    put_u32(&mut data, 0xc0, 1 | (1 << 19)); // one entry, type 1
    put_u32(&mut data, 0xc8, 0xe0); // sound offset
    data[0xe0] = 0; // simple sound
    data[0xe9..0xeb].copy_from_slice(&9i16.to_le_bytes());
    let map = CueMap::parse(&data).unwrap();
    assert_eq!(map.wave_for("Music_Var"), Some(9));
}

#[test]
fn unsupported_variation_type_is_rejected() {
    let mut data = base_complex_xsb(0, 0xc0);
    put_u32(&mut data, 0xc0, 1 | (2 << 19)); // type 2
    assert!(CueMap::parse(&data).is_err());
}

#[test]
fn implausible_variation_count_is_rejected() {
    let mut data = base_complex_xsb(0, 0xc0);
    put_u32(&mut data, 0xc0, 0xffff);
    assert!(CueMap::parse(&data).is_err());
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
