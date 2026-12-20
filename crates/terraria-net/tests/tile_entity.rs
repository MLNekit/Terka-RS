//! Tile entity codec round-trips and malformed payloads.

use terraria_net::packet::{PacketReader, PacketWriter};
use terraria_net::tile_entity::{
    DisplayDoll, HatRack, LogicSensor, NetItem, TileEntity, TileEntityData,
};

const VERSION: i32 = 329;

fn item(id: i16) -> NetItem {
    NetItem {
        id,
        prefix: 3,
        stack: 7,
    }
}

fn roundtrip(entity: &TileEntity) {
    let mut writer = PacketWriter::new();
    entity.write(&mut writer, VERSION);
    let bytes = writer.into_inner();
    let mut reader = PacketReader::new(&bytes);
    let parsed = TileEntity::parse(&mut reader, VERSION).unwrap();
    reader.finish().unwrap();
    assert_eq!(&parsed, entity);
}

#[test]
fn simple_entities_roundtrip() {
    let entities = [
        TileEntity {
            id: 1,
            x: 2,
            y: 3,
            data: TileEntityData::TrainingDummy(9),
        },
        TileEntity {
            id: 2,
            x: 3,
            y: 4,
            data: TileEntityData::ItemFrame(item(5)),
        },
        TileEntity {
            id: 3,
            x: 4,
            y: 5,
            data: TileEntityData::LogicSensor(LogicSensor {
                logic_check: 1,
                on: true,
            }),
        },
        TileEntity {
            id: 4,
            x: 5,
            y: 6,
            data: TileEntityData::WeaponsRack(item(6)),
        },
        TileEntity {
            id: 5,
            x: 6,
            y: 7,
            data: TileEntityData::FoodPlatter(item(7)),
        },
        TileEntity {
            id: 6,
            x: 7,
            y: 8,
            data: TileEntityData::Pylon,
        },
        TileEntity {
            id: 7,
            x: 8,
            y: 9,
            data: TileEntityData::DeadCellsDisplayJar(item(8)),
        },
        TileEntity {
            id: 8,
            x: 9,
            y: 10,
            data: TileEntityData::KiteAnchor(11),
        },
        TileEntity {
            id: 9,
            x: 10,
            y: 11,
            data: TileEntityData::CritterAnchor(12),
        },
    ];
    for entity in &entities {
        roundtrip(entity);
    }
}

#[test]
fn display_doll_roundtrips_all_slots() {
    let mut items = [None; 9];
    items[0] = Some(item(1));
    items[8] = Some(item(2));
    let mut dyes = [None; 9];
    dyes[1] = Some(item(3));
    dyes[8] = Some(item(4));
    let entity = TileEntity {
        id: 10,
        x: 1,
        y: 2,
        data: TileEntityData::DisplayDoll(DisplayDoll {
            items,
            dyes,
            misc: Some(item(5)),
            pose: 2,
        }),
    };
    roundtrip(&entity);
}

#[test]
fn hat_rack_roundtrips() {
    let entity = TileEntity {
        id: 11,
        x: 1,
        y: 2,
        data: TileEntityData::HatRack(HatRack {
            items: [Some(item(1)), None],
            dyes: [None, Some(item(2))],
        }),
    };
    roundtrip(&entity);
}

#[test]
fn unknown_type_is_rejected() {
    let bytes = [255u8, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut reader = PacketReader::new(&bytes);
    assert!(TileEntity::parse(&mut reader, VERSION).is_err());
}

#[test]
fn truncated_payload_is_rejected() {
    let bytes = [1u8, 0, 0, 0, 0, 0, 0, 0, 0]; // item frame without item fields
    let mut reader = PacketReader::new(&bytes);
    assert!(TileEntity::parse(&mut reader, VERSION).is_err());
}

#[test]
fn parse_all_rejects_trailing_bytes() {
    let mut writer = PacketWriter::new();
    TileEntity {
        id: 1,
        x: 0,
        y: 0,
        data: TileEntityData::Pylon,
    }
    .write(&mut writer, VERSION);
    let mut bytes = writer.into_inner();
    bytes.push(0xff);
    assert!(TileEntity::parse_all(&bytes, 1, VERSION).is_err());
}
