//! XNB container and `Texture2D` parsing on synthetic files, no game install needed.

use terraria_assets::xnb::{Platform, SurfaceFormat, Xnb, XnbError};

const TEXTURE_READER: &str = "Microsoft.Xna.Framework.Content.Texture2DReader, \
Microsoft.Xna.Framework.Graphics, Version=4.0.0.0, Culture=neutral, \
PublicKeyToken=842cf8be1de50553";
const EFFECT_READER: &str = "Microsoft.Xna.Framework.Content.EffectReader, \
Microsoft.Xna.Framework.Graphics, Version=4.0.0.0, Culture=neutral, \
PublicKeyToken=842cf8be1de50553";
const SOUND_READER: &str = "Microsoft.Xna.Framework.Content.SoundEffectReader, \
Microsoft.Xna.Framework.Audio, Version=4.0.0.0, Culture=neutral, \
PublicKeyToken=842cf8be1de50553";
const DYNAMIC_FONT_READER: &str = "ReLogic.Graphics.DynamicSpriteFontReader, \
ReLogic, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null";

/// Builds an uncompressed XNB with one type reader and a raw primary payload.
fn single_reader_xnb(reader: &str, payload: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    seven_bit(1, &mut body);
    string(reader, &mut body);
    body.extend_from_slice(&0i32.to_le_bytes());
    seven_bit(0, &mut body); // shared resources
    seven_bit(1, &mut body); // primary object type id
    body.extend_from_slice(payload);

    let total = 10 + body.len();
    let mut file = Vec::with_capacity(total);
    file.extend_from_slice(b"XNB");
    file.extend_from_slice(&[b'w', 5, 0]);
    file.extend_from_slice(&(total as u32).to_le_bytes());
    file.extend_from_slice(&body);
    file
}

#[test]
fn parses_effect() {
    let bytecode = vec![0xde, 0xad, 0xbe, 0xef];
    let mut payload = Vec::new();
    payload.extend_from_slice(&(bytecode.len() as i32).to_le_bytes());
    payload.extend_from_slice(&bytecode);
    let file = single_reader_xnb(EFFECT_READER, &payload);
    let xnb = Xnb::parse(&file).unwrap();
    let effect = xnb.effect().unwrap();
    assert_eq!(effect.bytecode(), bytecode);
}

#[test]
fn parses_sound_effect() {
    let format = [
        1u8, 0, 1, 0, 0x44, 0xac, 0, 0, 0x88, 0x58, 0x01, 0, 2, 0, 16, 0, 0, 0,
    ];
    let samples = vec![0x10, 0x20, 0x30, 0x40];
    let mut payload = Vec::new();
    payload.extend_from_slice(&(format.len() as i32).to_le_bytes());
    payload.extend_from_slice(&format);
    payload.extend_from_slice(&(samples.len() as i32).to_le_bytes());
    payload.extend_from_slice(&samples);
    payload.extend_from_slice(&12i32.to_le_bytes()); // loop start
    payload.extend_from_slice(&34i32.to_le_bytes()); // loop length
    payload.extend_from_slice(&56i32.to_le_bytes()); // duration ms
    let file = single_reader_xnb(SOUND_READER, &payload);
    let xnb = Xnb::parse(&file).unwrap();
    let sound = xnb.sound_effect().unwrap();
    assert_eq!(sound.format(), format);
    assert_eq!(sound.samples(), samples);
    assert_eq!(sound.loop_start(), 12);
    assert_eq!(sound.loop_length(), 34);
    assert_eq!(sound.duration_ms(), 56);
}

#[test]
fn parses_dynamic_sprite_font() {
    let mut payload = Vec::new();
    payload.extend_from_slice(&1.5f32.to_le_bytes()); // spacing
    payload.extend_from_slice(&20i32.to_le_bytes()); // line spacing
    payload.push(b'?'); // default character
    payload.extend_from_slice(&1i32.to_le_bytes()); // page count

    seven_bit(5, &mut payload); // Texture2D type id
    payload.extend_from_slice(&0i32.to_le_bytes()); // Color
    payload.extend_from_slice(&1i32.to_le_bytes()); // width
    payload.extend_from_slice(&1i32.to_le_bytes()); // height
    payload.extend_from_slice(&1i32.to_le_bytes()); // mip count
    payload.extend_from_slice(&4i32.to_le_bytes()); // mip size
    payload.extend_from_slice(&[1, 2, 3, 4]);

    for _ in 0..2 {
        seven_bit(3, &mut payload); // List<Rectangle> type id
        payload.extend_from_slice(&2i32.to_le_bytes());
        for value in [0i32, 1, 2, 3, 4, 5, 6, 7] {
            payload.extend_from_slice(&value.to_le_bytes());
        }
    }

    seven_bit(5, &mut payload); // List<Char> type id
    payload.extend_from_slice(&2i32.to_le_bytes());
    payload.extend_from_slice(b"AB");

    seven_bit(7, &mut payload); // List<Vector3> type id
    payload.extend_from_slice(&2i32.to_le_bytes());
    for value in [0.0f32, 1.0, 2.0, 3.0, 4.0, 5.0] {
        payload.extend_from_slice(&value.to_le_bytes());
    }

    let file = single_reader_xnb(DYNAMIC_FONT_READER, &payload);
    let xnb = Xnb::parse(&file).unwrap();
    let font = xnb.dynamic_sprite_font().unwrap();
    assert_eq!(font.spacing(), 1.5);
    assert_eq!(font.line_spacing(), 20);
    assert_eq!(font.default_character(), '?');
    assert_eq!(font.pages().len(), 1);
    let page = &font.pages()[0];
    assert_eq!(page.texture().width(), 1);
    assert_eq!(page.glyphs().len(), 2);
    assert_eq!(page.glyphs()[1].width, 6);
    assert_eq!(page.cropping()[0].x, 0);
    assert_eq!(page.characters(), ['A', 'B']);
    assert_eq!(page.kerning()[1].z, 5.0);
}

fn seven_bit(mut value: u32, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn string(value: &str, out: &mut Vec<u8>) {
    seven_bit(value.len() as u32, out);
    out.extend_from_slice(value.as_bytes());
}

/// Builds an uncompressed XNB holding a `Texture2D`.
fn texture_xnb(format: i32, width: i32, height: i32, mips: &[Vec<u8>]) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&format.to_le_bytes());
    payload.extend_from_slice(&width.to_le_bytes());
    payload.extend_from_slice(&height.to_le_bytes());
    payload.extend_from_slice(&(mips.len() as i32).to_le_bytes());
    for mip in mips {
        payload.extend_from_slice(&(mip.len() as i32).to_le_bytes());
        payload.extend_from_slice(mip);
    }

    let mut body = Vec::new();
    seven_bit(1, &mut body);
    string(TEXTURE_READER, &mut body);
    body.extend_from_slice(&0i32.to_le_bytes());
    seven_bit(0, &mut body); // shared resources
    seven_bit(1, &mut body); // primary object type id
    body.extend_from_slice(&payload);

    let total = 10 + body.len();
    let mut file = Vec::with_capacity(total);
    file.extend_from_slice(b"XNB");
    file.push(b'w');
    file.push(5);
    file.push(0);
    file.extend_from_slice(&(total as u32).to_le_bytes());
    file.extend_from_slice(&body);
    file
}

#[test]
fn parses_texture2d() {
    let pixels = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let file = texture_xnb(0, 2, 1, std::slice::from_ref(&pixels));
    let xnb = Xnb::parse(&file).unwrap();
    assert_eq!(xnb.platform(), Platform::Windows);
    assert_eq!(xnb.primary_reader().type_name(), "Texture2DReader");
    let texture = xnb.texture2d().unwrap();
    assert_eq!(texture.width(), 2);
    assert_eq!(texture.height(), 1);
    assert_eq!(texture.format(), SurfaceFormat::Color);
    assert_eq!(texture.mipmaps().len(), 1);
    assert_eq!(texture.to_rgba8(), pixels);
}

#[test]
fn parses_multiple_mips() {
    let file = texture_xnb(0, 2, 2, &[vec![0; 16], vec![0; 4], vec![0; 4]]);
    let xnb = Xnb::parse(&file).unwrap();
    let texture = xnb.texture2d().unwrap();
    assert_eq!(texture.mipmaps().len(), 3);
    assert_eq!(texture.mipmaps()[1].width(), 1);
    assert_eq!(texture.mipmaps()[2].width(), 1);
}

#[test]
fn roundtrips_through_uncompressed_file() {
    let file = texture_xnb(0, 1, 1, &[vec![9, 9, 9, 9]]);
    let xnb = Xnb::parse(&file).unwrap();
    let rebuilt = xnb.to_uncompressed_file().unwrap();
    let reparsed = Xnb::parse(&rebuilt).unwrap();
    assert_eq!(reparsed.primary_data(), xnb.primary_data());
}

#[test]
fn rejects_bad_magic() {
    let mut file = texture_xnb(0, 1, 1, &[vec![0; 4]]);
    file[0] = b'Y';
    let err = Xnb::parse(&file).unwrap_err();
    assert!(matches!(err, XnbError::BadMagic(_)));
}

#[test]
fn rejects_size_mismatch() {
    let mut file = texture_xnb(0, 1, 1, &[vec![0; 4]]);
    let last = file.len() - 1;
    file.truncate(last);
    let err = Xnb::parse(&file).unwrap_err();
    assert!(matches!(err, XnbError::FileSizeMismatch { .. }));
}

#[test]
fn rejects_truncated_payload() {
    let mut file = texture_xnb(0, 2, 2, &[vec![0; 16]]);
    let last = file.len() - 1;
    file.truncate(last);
    // Fix the size field so the container check passes and the texture parser
    // is the one that notices.
    let size = (file.len() as u32).to_le_bytes();
    file[6..10].copy_from_slice(&size);
    let xnb = Xnb::parse(&file).unwrap();
    let err = xnb.texture2d().unwrap_err();
    assert!(matches!(err, XnbError::UnexpectedEof { .. }));
}

#[test]
fn rejects_shared_resources() {
    let mut body = Vec::new();
    seven_bit(1, &mut body);
    string(TEXTURE_READER, &mut body);
    body.extend_from_slice(&0i32.to_le_bytes());
    seven_bit(1, &mut body); // shared resources present
    seven_bit(1, &mut body);
    let total = 10 + body.len();
    let mut file = Vec::new();
    file.extend_from_slice(b"XNB");
    file.extend_from_slice(&[b'w', 5, 0]);
    file.extend_from_slice(&(total as u32).to_le_bytes());
    file.extend_from_slice(&body);
    let err = Xnb::parse(&file).unwrap_err();
    assert!(matches!(err, XnbError::SharedResources(1)));
}

#[test]
fn rejects_unsupported_surface_format() {
    let file = texture_xnb(99, 1, 1, &[vec![0; 4]]);
    let xnb = Xnb::parse(&file).unwrap();
    let err = xnb.texture2d().unwrap_err();
    assert!(matches!(err, XnbError::UnsupportedSurfaceFormat(99)));
}

#[test]
fn rejects_wrong_reader() {
    let mut body = Vec::new();
    seven_bit(1, &mut body);
    string(
        "Microsoft.Xna.Framework.Content.StringReader, Microsoft.Xna.Framework",
        &mut body,
    );
    body.extend_from_slice(&0i32.to_le_bytes());
    seven_bit(0, &mut body);
    seven_bit(1, &mut body);
    seven_bit(2, &mut body); // string length
    body.extend_from_slice(b"hi");
    let total = 10 + body.len();
    let mut file = Vec::new();
    file.extend_from_slice(b"XNB");
    file.extend_from_slice(&[b'w', 5, 0]);
    file.extend_from_slice(&(total as u32).to_le_bytes());
    file.extend_from_slice(&body);
    let xnb = Xnb::parse(&file).unwrap();
    let err = xnb.texture2d().unwrap_err();
    assert!(matches!(err, XnbError::WrongReader { .. }));
}
