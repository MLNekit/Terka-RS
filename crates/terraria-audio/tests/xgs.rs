//! XGS category parsing tests.

use std::path::Path;

use terraria_audio::xgs::{XgsSettings, volume_from_byte};

fn put_u16(data: &mut [u8], offset: usize, value: u16) {
    data[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn put_u32(data: &mut [u8], offset: usize, value: u32) {
    data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn synthetic_xgs() -> Vec<u8> {
    let mut data = vec![0u8; 0x100];
    data[..4].copy_from_slice(b"XGSF");
    put_u16(&mut data, 4, 46);
    put_u16(&mut data, 6, 42);
    data[18] = 3; // platform
    put_u16(&mut data, 19, 2); // categories
    put_u16(&mut data, 21, 1); // variables
    put_u16(&mut data, 27, 1); // RPCs
    put_u16(&mut data, 29, 1); // DSP presets
    put_u16(&mut data, 31, 1); // DSP parameters
    put_u32(&mut data, 33, 0x50); // categories
    put_u32(&mut data, 37, 0x70); // variables
    put_u32(&mut data, 41, 0); // blob1
    put_u32(&mut data, 45, 0x80); // category name index
    put_u32(&mut data, 49, 0); // blob2
    put_u32(&mut data, 53, 0xa0); // variable name index
    put_u32(&mut data, 57, 0x90); // category names
    put_u32(&mut data, 61, 0xb0); // variable names
    put_u32(&mut data, 65, 0xc0); // RPC
    put_u32(&mut data, 69, 0xe0); // DSP presets
    put_u32(&mut data, 73, 0xf0); // DSP params

    data[0x50] = 10;
    put_u16(&mut data, 0x51, 100);
    put_u16(&mut data, 0x53, 200);
    data[0x55] = 0x08; // behavior 1
    put_u16(&mut data, 0x56, u16::MAX);
    data[0x58] = 0xb4;
    data[0x59] = 1;

    data[0x5a] = 5;
    put_u16(&mut data, 0x5b, 0);
    put_u16(&mut data, 0x5d, 0);
    data[0x5f] = 0;
    put_u16(&mut data, 0x60, 0);
    data[0x62] = 0xb4;
    data[0x63] = 2;

    put_u32(&mut data, 0x80, 0x90);
    put_u16(&mut data, 0x84, u16::MAX);
    put_u32(&mut data, 0x86, 0x98);
    put_u16(&mut data, 0x8a, u16::MAX);
    data[0x90..0x97].copy_from_slice(b"Global\0");
    data[0x98..0x9e].copy_from_slice(b"Music\0");

    data[0x70] = 1; // accessibility
    put_u32(&mut data, 0x71, 1.0f32.to_bits());
    put_u32(&mut data, 0x75, 0.0f32.to_bits());
    put_u32(&mut data, 0x79, 2.0f32.to_bits());
    put_u32(&mut data, 0xa0, 0xb0);
    put_u16(&mut data, 0xa4, u16::MAX);
    data[0xb0..0xb7].copy_from_slice(b"Volume\0");
    put_u16(&mut data, 0xc0, 0); // variable
    data[0xc2] = 2; // point count
    put_u16(&mut data, 0xc3, 4); // parameter
    put_u32(&mut data, 0xc5, 0.0f32.to_bits());
    put_u32(&mut data, 0xc9, (-2500.0f32).to_bits());
    data[0xcd] = 0; // point type
    put_u32(&mut data, 0xce, 1.0f32.to_bits());
    put_u32(&mut data, 0xd2, 600.0f32.to_bits());
    data[0xd6] = 0;

    data[0xe0] = 1; // DSP accessibility
    put_u16(&mut data, 0xe1, 1); // parameter count
    put_u16(&mut data, 0xe3, 0);
    data[0xf0] = 1; // parameter type
    put_u32(&mut data, 0xf1, 0.5f32.to_bits());
    put_u32(&mut data, 0xf5, 0.0f32.to_bits());
    put_u32(&mut data, 0xf9, 1.0f32.to_bits());
    put_u16(&mut data, 0xfd, 0);
    data
}

#[test]
fn synthetic_categories_parse() {
    let settings = XgsSettings::parse(&synthetic_xgs()).unwrap();
    assert_eq!(settings.categories.len(), 2);
    let global = settings.category("Global").unwrap();
    assert_eq!(global.instance_limit, 10);
    assert_eq!(global.fade_in_ms, 100);
    assert_eq!(global.fade_out_ms, 200);
    assert_eq!(global.max_instance_behavior, 1);
    assert_eq!(global.parent, None);
    assert_eq!(global.visibility, 1);
    let music = settings.category("Music").unwrap();
    assert_eq!(music.parent, Some(0));
    assert_eq!(music.volume, volume_from_byte(0xb4));
    assert!(music.volume > 0.9);
    assert_eq!(settings.variables.len(), 1);
    let volume = settings.variable("Volume").unwrap();
    assert_eq!(volume.initial, 1.0);
    assert_eq!(volume.min, 0.0);
    assert_eq!(volume.max, 2.0);
    assert_eq!(settings.rpcs.len(), 1);
    assert_eq!(settings.rpcs[0].variable, 0);
    assert_eq!(settings.rpcs[0].parameter, 4);
    assert_eq!(settings.rpcs[0].points.len(), 2);
    assert!((settings.evaluate_rpc(0, 0.5).unwrap() - (-950.0)).abs() < 0.01);
    assert!((settings.volume_rpc_gain(1.0).unwrap() - 1.995).abs() < 0.01);
    assert_eq!(settings.dsp_presets.len(), 1);
    assert_eq!(settings.dsp_presets[0].accessibility, 1);
    assert_eq!(settings.dsp_presets[0].parameters[0].value, 0.5);
    assert_eq!(settings.dsp_presets[0].parameters[0].max, 1.0);
}

#[test]
fn bad_magic_is_rejected() {
    let mut data = synthetic_xgs();
    data[0] = b'Y';
    assert!(XgsSettings::parse(&data).is_err());
}

#[test]
fn unsupported_version_is_rejected() {
    let mut data = synthetic_xgs();
    put_u16(&mut data, 6, 41);
    assert!(XgsSettings::parse(&data).is_err());
}

#[test]
fn out_of_range_offsets_are_rejected() {
    let mut data = synthetic_xgs();
    put_u32(&mut data, 33, 0xffff);
    assert!(XgsSettings::parse(&data).is_err());
}

#[test]
fn real_music_settings_have_three_categories() {
    let Some(directory) = std::env::var_os("TERRARIA_DIR") else {
        eprintln!("skipping real_music_settings_have_three_categories: TERRARIA_DIR not set");
        return;
    };
    let path = Path::new(&directory)
        .join("Content")
        .join("TerrariaMusic.xgs");
    let settings = XgsSettings::open(&path).unwrap();
    assert_eq!(settings.categories.len(), 3);
    assert_eq!(settings.categories[0].name, "Global");
    assert_eq!(settings.categories[1].name, "Default");
    assert_eq!(settings.categories[2].name, "Music");
    assert_eq!(settings.categories[1].parent, Some(0));
    assert_eq!(settings.categories[2].parent, Some(0));
    assert!(settings.volume("Music").unwrap() > 0.9);
    assert_eq!(settings.variables.len(), 8);
    assert!(settings.variable("Volume").is_some());
    assert_eq!(settings.rpcs.len(), 1);
    assert_ne!(settings.rpcs[0].points, Vec::new());
    assert_eq!(settings.dsp_presets, Vec::new());
    let gain_at_max = settings.volume_rpc_gain(1.0).unwrap();
    let gain_at_min = settings.volume_rpc_gain(0.0).unwrap();
    assert!((gain_at_max - 1.995).abs() < 0.01);
    assert!((gain_at_min - 0.0562).abs() < 0.001);
}
