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

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut encoder, data).unwrap();
    encoder.finish().unwrap()
}

fn tile_stream() -> Vec<u8> {
    let mut stream = PacketWriter::new();
    stream.u8(0x02 | 0x40); // active + one-byte RLE
    stream.u8(1); // block
    stream.u8(1); // one extra repeat -> two tiles
    stream.u8(0x02); // active
    stream.u8(2);
    stream.u8(0x04); // wall
    stream.u8(5);
    // chests
    stream.i16(1);
    stream.i16(0);
    stream.i16(1);
    stream.i16(2);
    stream.string("c");
    // signs
    stream.i16(1);
    stream.i16(0);
    stream.i16(2);
    stream.i16(3);
    stream.string("s");
    // tile entities
    stream.i16(1);
    stream.bytes(&[0xaa, 0xbb]);
    stream.into_inner()
}

fn tile_section_frame(compressed: bool) -> Frame {
    let data = tile_stream();
    let stored = if compressed { zlib(&data) } else { data };
    let mut payload = PacketWriter::new();
    payload.u8(u8::from(compressed));
    payload.i32(100);
    payload.i32(200);
    payload.i16(2);
    payload.i16(2);
    payload.bytes(&stored);
    Frame::new(10, payload.into_inner())
}

fn assert_decoded(section: &TileSection) {
    assert_eq!((section.start_x, section.start_y), (100, 200));
    assert_eq!((section.width, section.height), (2, 2));
    assert_eq!(section.tiles.len(), 4);
    assert_eq!(section.tiles[0].block, 1);
    assert_eq!(section.tiles[1].block, 1);
    assert_eq!(section.tiles[2].block, 2);
    assert_eq!(section.tiles[3].wall, 5);
    assert_eq!(section.chests[0].name, "c");
    assert_eq!(section.signs[0].text, "s");
    assert_eq!(section.tile_entity_count, 1);
    assert_eq!(section.tile_entity_data(), [0xaa, 0xbb]);
}

#[test]
fn uncompressed_tile_section_decodes() {
    let frame = tile_section_frame(false);
    let section = TileSection::parse(&frame, &[]).unwrap();
    assert!(!section.compressed);
    assert_decoded(&section);
    assert_eq!(section.to_frame().unwrap(), frame);
}

#[test]
fn compressed_tile_section_decodes_and_is_preserved() {
    let frame = tile_section_frame(true);
    let section = TileSection::parse(&frame, &[]).unwrap();
    assert!(section.compressed);
    assert_decoded(&section);
    assert_eq!(section.to_frame().unwrap(), frame);
}

#[test]
fn rebuild_matches_uncompressed_input() {
    let frame = tile_section_frame(false);
    let mut section = TileSection::parse(&frame, &[]).unwrap();
    section.rebuild().unwrap();
    assert_eq!(section.to_frame().unwrap(), frame);
}

#[test]
fn rebuild_preserves_semantics_when_compressed() {
    let frame = tile_section_frame(true);
    let mut section = TileSection::parse(&frame, &[]).unwrap();
    section.rebuild().unwrap();
    let reparsed = TileSection::parse(&section.to_frame().unwrap(), &[]).unwrap();
    assert_eq!(reparsed.tiles, section.tiles);
    assert_eq!(reparsed.chests, section.chests);
    assert_eq!(reparsed.signs, section.signs);
    assert_eq!(reparsed.tile_entity_count, section.tile_entity_count);
    assert_eq!(reparsed.tile_entity_data(), section.tile_entity_data());
}

#[test]
fn long_run_uses_two_byte_rle() {
    let mut stream = PacketWriter::new();
    stream.u8(0x02 | 0x80); // active + two-byte RLE
    stream.u8(1);
    stream.i16(299); // 300 tiles
    stream.i16(0);
    stream.i16(0);
    stream.i16(0);
    let mut payload = PacketWriter::new();
    payload.u8(0);
    payload.i32(0);
    payload.i32(0);
    payload.i16(300);
    payload.i16(1);
    payload.bytes(&stream.into_inner());
    let frame = Frame::new(10, payload.into_inner());
    let mut section = TileSection::parse(&frame, &[]).unwrap();
    assert_eq!(section.tiles.len(), 300);
    section.rebuild().unwrap();
    let reparsed = TileSection::parse(&section.to_frame().unwrap(), &[]).unwrap();
    assert_eq!(reparsed.tiles.len(), 300);
}

#[test]
fn mutated_tile_sections_do_not_panic() {
    let frame = tile_section_frame(false);
    let original = frame.payload.clone();
    let mut seed = 0x1234_5678u32;
    for _ in 0..500 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let index = seed as usize % original.len();
        let mut payload = original.clone();
        payload[index] ^= (seed >> 8) as u8;
        let mutated = Frame::new(10, payload);
        let _ = TileSection::parse(&mutated, &[]);
    }
}

#[test]
fn frame_important_block_reads_its_frame() {
    let mut stream = PacketWriter::new();
    stream.u8(0x02); // active
    stream.u8(3); // block
    stream.i16(18);
    stream.i16(36);
    stream.i16(0); // chests
    stream.i16(0); // signs
    stream.i16(0); // entities
    let mut payload = PacketWriter::new();
    payload.u8(0);
    payload.i32(0);
    payload.i32(0);
    payload.i16(1);
    payload.i16(1);
    payload.bytes(&stream.into_inner());
    let frame = Frame::new(10, payload.into_inner());
    let section = TileSection::parse(&frame, &[0b0000_1000]).unwrap();
    assert_eq!(section.tiles[0].block, 3);
    assert_eq!(section.tiles[0].frame_x, 18);
    assert_eq!(section.tiles[0].frame_y, 36);
}

#[test]
fn run_overflow_is_rejected() {
    let mut stream = PacketWriter::new();
    stream.u8(0x02 | 0x40); // active + RLE
    stream.u8(1);
    stream.u8(5); // six tiles for a 1x1 section
    let mut payload = PacketWriter::new();
    payload.u8(0);
    payload.i32(0);
    payload.i32(0);
    payload.i16(1);
    payload.i16(1);
    payload.bytes(&stream.into_inner());
    let frame = Frame::new(10, payload.into_inner());
    assert!(TileSection::parse(&frame, &[]).is_err());
}

#[test]
fn truncated_tile_stream_is_rejected() {
    let mut stream = PacketWriter::new();
    stream.u8(0x02);
    stream.u8(1); // one tile, but the section claims two
    let mut payload = PacketWriter::new();
    payload.u8(0);
    payload.i32(0);
    payload.i32(0);
    payload.i16(2);
    payload.i16(1);
    payload.bytes(&stream.into_inner());
    let frame = Frame::new(10, payload.into_inner());
    assert!(TileSection::parse(&frame, &[]).is_err());
}

#[test]
fn negative_chest_count_is_rejected() {
    let mut stream = PacketWriter::new();
    stream.u8(0x00); // empty tile
    stream.i16(-1);
    let mut payload = PacketWriter::new();
    payload.u8(0);
    payload.i32(0);
    payload.i32(0);
    payload.i16(1);
    payload.i16(1);
    payload.bytes(&stream.into_inner());
    let frame = Frame::new(10, payload.into_inner());
    assert!(TileSection::parse(&frame, &[]).is_err());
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
    assert!(TileSection::parse(&frame, &[]).is_err());
}

#[test]
fn truncated_tile_section_header_is_rejected() {
    let frame = Frame::new(10, vec![0, 1, 2]);
    assert!(TileSection::parse(&frame, &[]).is_err());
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
    assert!(TileSection::parse(&frame, &[]).is_err());
}
