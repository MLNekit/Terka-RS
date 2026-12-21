//! World file header, section table and round-trip tests.

use std::path::PathBuf;
use terraria_saves::world::{ChestItem, WorldFile};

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

fn world_header_section() -> Vec<u8> {
    let mut section = Vec::new();
    string("TestWorld", &mut section);
    string("12345", &mut section);
    section.extend_from_slice(&0u64.to_le_bytes()); // worldgen version
    section.extend_from_slice(&[0u8; 16]); // guid
    for value in [42i32, 0, 4200, 0, 1200, 1200, 4200] {
        section.extend_from_slice(&value.to_le_bytes());
    }
    // All remaining version-329 fields with zero/empty values: one game-mode
    // int, fixed scalars, booleans, eight empty collections and an empty
    // manifest string.
    section.extend_from_slice(&[0u8; 391]);
    section
}

fn world_file() -> Vec<u8> {
    let header = world_header_section();
    let extra = vec![9, 8, 7];
    let header_len = 4 + 7 + 1 + 4 + 8 + 2 + 2 * 4 + 2 + 1;
    let mut out = Vec::new();
    out.extend_from_slice(&329i32.to_le_bytes());
    out.extend_from_slice(b"relogic");
    out.push(2);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&0u64.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&(header_len as u32).to_le_bytes());
    out.extend_from_slice(&((header_len + header.len()) as u32).to_le_bytes());
    out.extend_from_slice(&3i16.to_le_bytes());
    out.push(0b101);
    out.extend_from_slice(&header);
    out.extend_from_slice(&extra);
    out
}

#[test]
fn parses_the_world_header_prefix() {
    let world = WorldFile::parse(&world_file()).unwrap();
    assert_eq!(world.format_header().version(), 329);
    assert_eq!(world.format_header().file_type(), 2);
    assert_eq!(world.info().name(), "TestWorld");
    assert_eq!(world.info().seed(), "12345");
    assert_eq!(world.info().id(), 42);
    assert_eq!(world.info().max_tiles_x(), 4200);
    assert_eq!(world.info().max_tiles_y(), 1200);
    assert_eq!(world.info().unparsed_header_bytes(), 0);
    assert_eq!(world.sections().len(), 2);
}

#[test]
fn roundtrips_unchanged_sections() {
    let bytes = world_file();
    let world = WorldFile::parse(&bytes).unwrap();
    assert_eq!(world.to_bytes().unwrap(), bytes);
}

#[test]
fn parses_a_real_world_header_when_available() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!("skipping parses_a_real_world_header_when_available: TERRARIA_WORLD not set");
        return;
    };
    let bytes = std::fs::read(PathBuf::from(path)).unwrap();
    let world = WorldFile::parse(&bytes).unwrap();
    let info = world.info();
    assert_eq!(info.game_mode(), 0);
    assert!((0..info.max_tiles_x()).contains(&info.spawn_x()));
    assert!((0..info.max_tiles_y()).contains(&info.spawn_y()));
    assert!(info.world_surface() > 0.0);
    assert!(info.rock_layer() > info.world_surface());
    assert!((0..info.max_tiles_x()).contains(&info.dungeon_x()));
    assert!((0..info.max_tiles_y()).contains(&info.dungeon_y()));
    let variations = info.tree_top_variations();
    // The original has a fixed 13 tree areas.
    assert_eq!(variations.len(), 13);
    eprintln!("background styles: {:?}", info.background_styles());
    eprintln!(
        "weather: rain={} time={} max={} sandstorm={} left={} severity={} intended={}",
        info.raining(),
        info.rain_time(),
        info.max_rain(),
        info.sandstorm(),
        info.sandstorm_time_left(),
        info.sandstorm_severity(),
        info.sandstorm_intended_severity()
    );
    eprintln!(
        "spawn=({}, {}) surface={} rock={} dungeon=({}, {}) unparsed header={} tree tops={variations:?}",
        info.spawn_x(),
        info.spawn_y(),
        info.world_surface(),
        info.rock_layer(),
        info.dungeon_x(),
        info.dungeon_y(),
        info.unparsed_header_bytes()
    );
}

#[test]
fn parses_chests_signs_and_footer_when_available() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!("skipping parses_chests_signs_and_footer_when_available: TERRARIA_WORLD not set");
        return;
    };
    let bytes = std::fs::read(PathBuf::from(path)).unwrap();
    let world = WorldFile::parse(&bytes).unwrap();
    let chests = world.chests().unwrap();
    assert!(!chests.is_empty());
    assert!(chests.iter().all(|chest| !chest.items().is_empty()));
    let signs = world.signs().unwrap();
    assert!(signs.is_empty());
    let footer = world.footer().unwrap();
    assert!(footer.signoff1());
    assert_eq!(footer.signoff2(), "RustTest");
    eprintln!(
        "chests={} signs={} footer=({}, {:?}, {})",
        chests.len(),
        signs.len(),
        footer.signoff1(),
        footer.signoff2(),
        footer.signoff3()
    );
}

#[test]
fn parses_remaining_world_sections_when_available() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!(
            "skipping parses_remaining_world_sections_when_available: TERRARIA_WORLD not set"
        );
        return;
    };
    let bytes = std::fs::read(PathBuf::from(path)).unwrap();
    let world = WorldFile::parse(&bytes).unwrap();
    let npcs = world.npcs().unwrap();
    assert!(!npcs.town.is_empty());
    assert!(npcs.pillars.is_empty());
    let plates = world.pressure_plates().unwrap();
    assert!(plates.is_empty());
    let rooms = world.town_rooms().unwrap();
    assert!(rooms.is_empty());
    let bestiary = world.bestiary().unwrap();
    assert_eq!(bestiary.kills, vec![]);
    let powers = world.creative_powers().unwrap();
    assert!(!powers.freeze_time);
    assert_eq!(powers.modify_time_rate, 0.0);
    eprintln!(
        "npcs={} shimmered={} pillars={} plates={} rooms={} bestiary={} powers={:?}",
        npcs.town.len(),
        npcs.shimmered_ids.len(),
        npcs.pillars.len(),
        plates.len(),
        rooms.len(),
        bestiary.kills.len() + bestiary.sightings.len() + bestiary.chats.len(),
        powers
    );
}

#[test]
fn writes_tiles_back_into_a_real_world_when_available() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!(
            "skipping writes_tiles_back_into_a_real_world_when_available: TERRARIA_WORLD not set"
        );
        return;
    };
    let bytes = std::fs::read(PathBuf::from(path)).unwrap();
    let mut world = WorldFile::parse(&bytes).unwrap();
    let tiles = world.tiles().unwrap();
    world.set_tiles(&tiles).unwrap();
    let written = world.to_bytes().unwrap();
    let reparsed = WorldFile::parse(&written).unwrap();
    assert_eq!(reparsed.tiles().unwrap(), tiles);
}

#[test]
fn edits_tiles_and_chests_roundtrip_through_a_real_world() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!(
            "skipping edits_tiles_and_chests_roundtrip_through_a_real_world: TERRARIA_WORLD not set"
        );
        return;
    };
    let bytes = std::fs::read(PathBuf::from(path)).unwrap();
    let mut world = WorldFile::parse(&bytes).unwrap();
    let mut tiles = world.tiles().unwrap();

    // Change the first active tile's block type.
    let index = tiles
        .tiles()
        .iter()
        .position(terraria_core::Tile::is_active)
        .unwrap();
    // The grid is stored column-major (x outer, y inner).
    let height = tiles.height();
    let (x, y) = (index / height, index % height);
    let mut edited = *tiles.tile(x, y).unwrap();
    edited.block = u16::from(edited.block != 1);
    edited.active = true;
    assert!(tiles.set_tile(x, y, edited));
    world.set_tiles(&tiles).unwrap();

    // Change one chest slot.
    let mut chests = world.chests().unwrap();
    assert!(!chests.is_empty());
    let changed = ChestItem::new(2, 5, 0);
    if let Some(slot) = chests[0].items_mut().first_mut() {
        *slot = Some(changed);
    } else {
        chests[0].items_mut().push(Some(changed));
    }
    world.set_chests(&chests).unwrap();

    let written = world.to_bytes().unwrap();
    let reparsed = WorldFile::parse(&written).unwrap();
    let after = reparsed.tiles().unwrap();
    assert_eq!(after, tiles);
    assert_eq!(after.tile(x, y), Some(&edited));
    assert_eq!(reparsed.chests().unwrap()[0].items()[0], Some(changed));
}

#[test]
fn parses_a_real_world_when_available() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!("skipping parses_a_real_world_when_available: TERRARIA_WORLD not set");
        return;
    };
    let path = PathBuf::from(path);
    let bytes = std::fs::read(&path).unwrap();
    let world = WorldFile::parse(&bytes).unwrap();
    assert_eq!(world.format_header().version(), 329);
    assert_eq!(world.info().name(), "RustTest");
    assert_eq!(world.info().max_tiles_x(), 4200);
    assert_eq!(world.info().max_tiles_y(), 1200);
    assert_eq!(world.to_bytes().unwrap(), bytes);
}

#[test]
fn decodes_a_real_world_when_available() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!("skipping decodes_a_real_world_when_available: TERRARIA_WORLD not set");
        return;
    };
    let bytes = std::fs::read(PathBuf::from(path)).unwrap();
    let world = WorldFile::parse(&bytes).unwrap();
    let tiles = world.tiles().unwrap();
    assert_eq!(tiles.width(), 4200);
    assert_eq!(tiles.height(), 1200);
    assert_eq!(tiles.tiles().len(), 4200 * 1200);
    let solid = tiles.tiles().iter().filter(|tile| tile.is_active()).count();
    assert!(solid > 0);
    let dirt = tiles
        .tiles()
        .iter()
        .filter(|tile| tile.is_active() && tile.block == 0)
        .count();
    assert!(dirt > 0, "tile type 0 (Dirt) must decode as active");
    eprintln!("decoded {solid} non-empty tiles, {dirt} dirt");

    let encoded = world.encode_tiles(&tiles);
    let redecoded = world.decode_tiles(&encoded).unwrap();
    assert_eq!(redecoded, tiles);
}

#[test]
fn time_can_be_overridden_and_restored_byte_exactly() {
    let Some(path) = std::env::var_os("TERRARIA_WORLD") else {
        eprintln!(
            "skipping time_can_be_overridden_and_restored_byte_exactly: TERRARIA_WORLD not set"
        );
        return;
    };
    let bytes = std::fs::read(PathBuf::from(path)).unwrap();
    let mut world = WorldFile::parse(&bytes).unwrap();
    let (time, day) = (world.info().time(), world.info().day());
    // Move to night.
    assert!(world.set_time(16_200.0, false));
    let written = world.to_bytes().unwrap();
    let mut reparsed = WorldFile::parse(&written).unwrap();
    assert!(!reparsed.info().day());
    assert_eq!(reparsed.info().time(), 16_200.0);
    // Restoring the original time reproduces the original bytes.
    assert!(reparsed.set_time(time, day));
    assert_eq!(reparsed.to_bytes().unwrap(), bytes);
}
