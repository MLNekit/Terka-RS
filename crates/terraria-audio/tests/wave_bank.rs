//! XWB parsing and decoding tests.

use std::path::Path;

use terraria_audio::adpcm::decode_ms_adpcm;
use terraria_audio::xwb::{WaveBank, WaveFormatTag};

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn synthetic_bank() -> Vec<u8> {
    let mut header = Vec::new();
    header.extend_from_slice(b"WBND");
    push_u32(&mut header, 46); // tool version
    push_u32(&mut header, 44); // header version
    push_u32(&mut header, 52); // bank data
    push_u32(&mut header, 96);
    push_u32(&mut header, 148); // entry metadata
    push_u32(&mut header, 24);
    push_u32(&mut header, 0); // seek tables
    push_u32(&mut header, 0);
    push_u32(&mut header, 0); // names
    push_u32(&mut header, 0);
    push_u32(&mut header, 176); // wave data
    push_u32(&mut header, 4);
    assert_eq!(header.len(), 52);

    let mut bank = Vec::new();
    push_u32(&mut bank, 1); // streaming
    push_u32(&mut bank, 1); // entry count
    let mut name = [0u8; 64];
    name[..9].copy_from_slice(b"Test Bank");
    bank.extend_from_slice(&name);
    push_u32(&mut bank, 24); // entry size
    push_u32(&mut bank, 0); // name size
    push_u32(&mut bank, 16); // alignment
    push_u32(&mut bank, 0); // compact format
    bank.extend_from_slice(&[0; 8]); // build time
    assert_eq!(bank.len(), 96);

    let mut entry = Vec::new();
    push_u32(&mut entry, 4 << 4); // duration 4 samples
    let format = (1u32 << 2) | (44_100u32 << 5) | (2u32 << 23) | (1u32 << 31);
    push_u32(&mut entry, format);
    push_u32(&mut entry, 0); // play offset
    push_u32(&mut entry, 4); // play length
    push_u32(&mut entry, 0); // loop start
    push_u32(&mut entry, 0); // loop length
    assert_eq!(entry.len(), 24);

    let mut out = header;
    out.extend_from_slice(&bank);
    out.extend_from_slice(&entry);
    out.extend_from_slice(&[0; 4]); // pad to the 176-byte wave offset
    out.extend_from_slice(&[0, 0, 0, 64]); // i16 0, 16384
    assert_eq!(out.len(), 180);
    out
}

#[test]
fn synthetic_pcm_bank_parses_and_decodes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("test.xwb");
    std::fs::write(&path, synthetic_bank()).unwrap();
    let mut bank = WaveBank::open(&path).unwrap();
    assert_eq!(bank.bank_name(), "Test Bank");
    assert_eq!(bank.len(), 1);
    let entry = *bank.entry(0).unwrap();
    assert_eq!(entry.format.tag, WaveFormatTag::Pcm);
    assert_eq!(entry.format.channels, 1);
    assert_eq!(entry.format.sample_rate, 44_100);
    assert_eq!(bank.wave(0).unwrap(), [0, 0, 0, 64]);
    let sound = bank.decode(0).unwrap();
    assert_eq!(sound.samples(), [0.0, 0.5]);
}

#[test]
fn real_wave_bank_metadata_and_first_block_decode() {
    let Some(directory) = std::env::var_os("TERRARIA_DIR") else {
        eprintln!("skipping real_wave_bank_metadata_and_first_block_decode: TERRARIA_DIR not set");
        return;
    };
    let path = Path::new(&directory).join("Content").join("Wave Bank.xwb");
    let mut bank = WaveBank::open(&path).unwrap();
    assert_eq!(bank.bank_name(), "Wave Bank");
    assert_eq!(bank.len(), 104);
    let entry = *bank.entry(0).unwrap();
    assert_eq!(entry.format.tag, WaveFormatTag::Adpcm);
    assert_eq!(entry.format.channels, 2);
    assert!(entry.format.sample_rate > 0);
    assert!(entry.format.block_align > 0);
    let wave = bank.wave(0).unwrap();
    assert_eq!(wave.len(), entry.play_length as usize);
    let block = (u32::from(entry.format.block_align) + 22) * u32::from(entry.format.channels);
    let block = block as usize;
    let pcm = decode_ms_adpcm(
        &wave[..block],
        entry.format.channels,
        u16::try_from(block).unwrap(),
    )
    .unwrap();
    assert_eq!(pcm.len(), 256);
    eprintln!(
        "wave 0: {} Hz, {} ch, {} bytes, first block {} PCM samples",
        entry.format.sample_rate,
        entry.format.channels,
        wave.len(),
        pcm.len()
    );
}
