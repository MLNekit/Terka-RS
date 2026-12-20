//! World Info and Tile Section round-trip/malformed tests.

use terraria_net::Frame;
use terraria_net::packet::PacketWriter;
use terraria_net::tile_section::TileSection;
use terraria_net::world_info::WorldInfo;

fn world_info_frame() -> Frame {
    let mut payload = PacketWriter::new();
    payload.i32(12_345);
    payload.u8(1);
    payload.u8(2);
    payload.i16(4200);
    payload.i16(1200);
    payload.i16(2095);
    payload.i16(232);
    payload.i16(331);
    payload.i16(427);
    payload.i32(42);
    payload.string("RustTest");
    payload.u8(0);
    payload.bytes(&[9, 8, 7]);
    Frame::new(7, payload.into_inner())
}

#[test]
fn world_info_parses_its_prefix_and_roundtrips() {
    let frame = world_info_frame();
    let info = WorldInfo::parse(&frame).unwrap();
    assert_eq!(info.time, 12_345);
    assert_eq!(info.max_tiles_x, 4200);
    assert_eq!(info.max_tiles_y, 1200);
    assert_eq!(info.spawn_x, 2095);
    assert_eq!(info.spawn_y, 232);
    assert_eq!(info.world_surface, 331);
    assert_eq!(info.rock_layer, 427);
    assert_eq!(info.world_name, "RustTest");
    assert_eq!(info.remainder(), [9, 8, 7]);
    assert_eq!(info.to_frame().unwrap(), frame);
}

#[test]
fn world_info_rejects_a_wrong_id() {
    let mut frame = world_info_frame();
    frame.id = 8;
    assert!(WorldInfo::parse(&frame).is_err());
}

#[test]
fn world_info_rejects_a_truncated_name() {
    let mut payload = PacketWriter::new();
    payload.i32(0);
    payload.u8(0);
    payload.u8(0);
    payload.i16(10);
    payload.i16(10);
    payload.i16(0);
    payload.i16(0);
    payload.i16(0);
    payload.i16(0);
    payload.i32(0);
    payload.bytes(&[10, b'x']); // declares 10 name bytes, has 1
    let frame = Frame::new(7, payload.into_inner());
    assert!(WorldInfo::parse(&frame).is_err());
}

fn tile_section_frame(compressed: bool, tile_data: &[u8]) -> Frame {
    let stored = if compressed {
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut encoder, tile_data).unwrap();
        encoder.finish().unwrap()
    } else {
        tile_data.to_vec()
    };
    let mut payload = PacketWriter::new();
    payload.u8(u8::from(compressed));
    payload.i32(100);
    payload.i32(200);
    payload.i16(3);
    payload.i16(2);
    payload.bytes(&stored);
    Frame::new(10, payload.into_inner())
}

#[test]
fn uncompressed_tile_section_roundtrips() {
    let data = [1u8, 2, 3, 4, 5];
    let frame = tile_section_frame(false, &data);
    let section = TileSection::parse(&frame).unwrap();
    assert!(!section.compressed);
    assert_eq!((section.start_x, section.start_y), (100, 200));
    assert_eq!((section.width, section.height), (3, 2));
    assert_eq!(section.tile_data(), data);
    assert_eq!(section.to_frame().unwrap(), frame);
}

#[test]
fn compressed_tile_section_is_decompressed_and_preserved() {
    let data = vec![7u8; 1000];
    let frame = tile_section_frame(true, &data);
    let section = TileSection::parse(&frame).unwrap();
    assert!(section.compressed);
    assert_eq!(section.tile_data(), data);
    assert_eq!(section.to_frame().unwrap(), frame);
}

#[test]
fn invalid_zlib_is_rejected() {
    let mut payload = PacketWriter::new();
    payload.u8(1);
    payload.i32(0);
    payload.i32(0);
    payload.i16(1);
    payload.i16(1);
    payload.bytes(&[0xde, 0xad]);
    let frame = Frame::new(10, payload.into_inner());
    assert!(TileSection::parse(&frame).is_err());
}

#[test]
fn truncated_tile_section_header_is_rejected() {
    let frame = Frame::new(10, vec![0, 1, 2]);
    assert!(TileSection::parse(&frame).is_err());
}

#[test]
fn invalid_dimensions_are_rejected() {
    let mut payload = PacketWriter::new();
    payload.u8(0);
    payload.i32(0);
    payload.i32(0);
    payload.i16(0);
    payload.i16(1);
    let frame = Frame::new(10, payload.into_inner());
    assert!(TileSection::parse(&frame).is_err());
}
