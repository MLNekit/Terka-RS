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
    put_u32(&mut data, 33, 0x40); // categories
    put_u32(&mut data, 37, 0x60); // variables
    put_u32(&mut data, 41, 0); // blob1
    put_u32(&mut data, 45, 0x80); // category name index
    put_u32(&mut data, 49, 0); // blob2
    put_u32(&mut data, 53, 0); // variable name index
    put_u32(&mut data, 57, 0x90); // category names
    put_u32(&mut data, 61, 0); // variable names
    put_u32(&mut data, 65, u32::MAX); // RPC
    put_u32(&mut data, 69, u32::MAX); // DSP presets
    put_u32(&mut data, 73, u32::MAX); // DSP params

    data[0x40] = 10;
    put_u16(&mut data, 0x41, 100);
    put_u16(&mut data, 0x43, 200);
    data[0x45] = 0x08; // behavior 1
    put_u16(&mut data, 0x46, u16::MAX);
    data[0x48] = 0xb4;
    data[0x49] = 1;

    data[0x4a] = 5;
    put_u16(&mut data, 0x4b, 0);
    put_u16(&mut data, 0x4d, 0);
    data[0x4f] = 0;
    put_u16(&mut data, 0x50, 0);
    data[0x52] = 0xb4;
    data[0x53] = 2;

    put_u32(&mut data, 0x80, 0x90);
    put_u16(&mut data, 0x84, u16::MAX);
    put_u32(&mut data, 0x86, 0x98);
    put_u16(&mut data, 0x8a, u16::MAX);
    data[0x90..0x97].copy_from_slice(b"Global\0");
    data[0x98..0x9e].copy_from_slice(b"Music\0");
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
}
