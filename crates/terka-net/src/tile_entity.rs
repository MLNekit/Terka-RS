//! Tile entity codecs.
//!
//! Each entity is `u8 type`, `i32 id`, `i16 x`, `i16 y`, then a type-specific
//! payload. Layouts follow the version-329 world format; display-doll fields
//! are gated by the game version.

use thiserror::Error;

use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Tile-entity parsing failures.
#[derive(Debug, Error)]
pub enum TileEntityError {
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The entity type has no codec.
    #[error("unknown tile entity type {0}")]
    UnknownType(u8),
    /// The entity count is negative.
    #[error("invalid tile entity count {0}")]
    InvalidCount(i16),
}

/// One item reference inside a tile entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetItem {
    /// Item type id.
    pub id: i16,
    /// Prefix/modifier.
    pub prefix: u8,
    /// Stack size.
    pub stack: i16,
}

/// Logic sensor state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogicSensor {
    /// Logic check type.
    pub logic_check: u8,
    /// Whether the sensor is on.
    pub on: bool,
}

/// Display doll contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayDoll {
    /// Equipment slots 0–8.
    pub items: [Option<NetItem>; 9],
    /// Dye slots 0–8.
    pub dyes: [Option<NetItem>; 9],
    /// Miscellaneous slot.
    pub misc: Option<NetItem>,
    /// Pose index.
    pub pose: u8,
}

/// Hat rack contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HatRack {
    /// Two hat slots.
    pub items: [Option<NetItem>; 2],
    /// Two dye slots.
    pub dyes: [Option<NetItem>; 2],
}

/// Type-specific tile entity data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TileEntityData {
    /// Training dummy with its NPC index.
    TrainingDummy(i16),
    /// Item frame holding one item.
    ItemFrame(NetItem),
    /// Logic sensor.
    LogicSensor(LogicSensor),
    /// Display doll.
    DisplayDoll(DisplayDoll),
    /// Weapons rack holding one item.
    WeaponsRack(NetItem),
    /// Hat rack.
    HatRack(HatRack),
    /// Food platter holding one item.
    FoodPlatter(NetItem),
    /// Teleportation pylon (no extra payload).
    Pylon,
    /// Dead Cells display jar holding one item.
    DeadCellsDisplayJar(NetItem),
    /// Kite anchor with an item id.
    KiteAnchor(i16),
    /// Critter anchor with an item id.
    CritterAnchor(i16),
}

/// A tile entity with its common header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileEntity {
    /// Entity id.
    pub id: i32,
    /// Tile X.
    pub x: i16,
    /// Tile Y.
    pub y: i16,
    /// Type-specific data.
    pub data: TileEntityData,
}

impl TileEntity {
    /// Parses one entity.
    pub fn parse(reader: &mut PacketReader<'_>, version: i32) -> Result<Self, TileEntityError> {
        let kind = reader.u8()?;
        let id = reader.i32()?;
        let x = reader.i16()?;
        let y = reader.i16()?;
        let data = match kind {
            0 => TileEntityData::TrainingDummy(reader.i16()?),
            1 => TileEntityData::ItemFrame(read_item(reader)?),
            2 => TileEntityData::LogicSensor(LogicSensor {
                logic_check: reader.u8()?,
                on: reader.u8()? != 0,
            }),
            3 => TileEntityData::DisplayDoll(read_display_doll(reader, version)?),
            4 => TileEntityData::WeaponsRack(read_item(reader)?),
            5 => TileEntityData::HatRack(read_hat_rack(reader)?),
            6 => TileEntityData::FoodPlatter(read_item(reader)?),
            7 => TileEntityData::Pylon,
            8 => TileEntityData::DeadCellsDisplayJar(read_item(reader)?),
            9 => TileEntityData::KiteAnchor(reader.i16()?),
            10 => TileEntityData::CritterAnchor(reader.i16()?),
            other => return Err(TileEntityError::UnknownType(other)),
        };
        Ok(Self { id, x, y, data })
    }

    /// Writes one entity.
    pub fn write(&self, writer: &mut PacketWriter, version: i32) {
        let kind = match self.data {
            TileEntityData::TrainingDummy(_) => 0,
            TileEntityData::ItemFrame(_) => 1,
            TileEntityData::LogicSensor(_) => 2,
            TileEntityData::DisplayDoll(_) => 3,
            TileEntityData::WeaponsRack(_) => 4,
            TileEntityData::HatRack(_) => 5,
            TileEntityData::FoodPlatter(_) => 6,
            TileEntityData::Pylon => 7,
            TileEntityData::DeadCellsDisplayJar(_) => 8,
            TileEntityData::KiteAnchor(_) => 9,
            TileEntityData::CritterAnchor(_) => 10,
        };
        writer.u8(kind);
        writer.i32(self.id);
        writer.i16(self.x);
        writer.i16(self.y);
        match &self.data {
            TileEntityData::TrainingDummy(npc) => writer.i16(*npc),
            TileEntityData::ItemFrame(item)
            | TileEntityData::WeaponsRack(item)
            | TileEntityData::FoodPlatter(item)
            | TileEntityData::DeadCellsDisplayJar(item) => write_item(writer, *item),
            TileEntityData::LogicSensor(sensor) => {
                writer.u8(sensor.logic_check);
                writer.u8(u8::from(sensor.on));
            }
            TileEntityData::DisplayDoll(doll) => write_display_doll(writer, doll, version),
            TileEntityData::HatRack(rack) => write_hat_rack(writer, rack),
            TileEntityData::Pylon => {}
            TileEntityData::KiteAnchor(item) | TileEntityData::CritterAnchor(item) => {
                writer.i16(*item);
            }
        }
    }

    /// Parses `count` consecutive entities and requires the payload to end.
    pub fn parse_all(data: &[u8], count: i16, version: i32) -> Result<Vec<Self>, TileEntityError> {
        if count < 0 {
            return Err(TileEntityError::InvalidCount(count));
        }
        let mut reader = PacketReader::new(data);
        let mut entities = Vec::with_capacity(count as usize);
        for _ in 0..count {
            entities.push(Self::parse(&mut reader, version)?);
        }
        reader.finish()?;
        Ok(entities)
    }
}

fn read_item(reader: &mut PacketReader<'_>) -> Result<NetItem, TileEntityError> {
    Ok(NetItem {
        id: reader.i16()?,
        prefix: reader.u8()?,
        stack: reader.i16()?,
    })
}

fn write_item(writer: &mut PacketWriter, item: NetItem) {
    writer.i16(item.id);
    writer.u8(item.prefix);
    writer.i16(item.stack);
}

fn read_display_doll(
    reader: &mut PacketReader<'_>,
    version: i32,
) -> Result<DisplayDoll, TileEntityError> {
    let item_bits = reader.u8()?;
    let dye_bits = reader.u8()?;
    let pose = if version >= 307 { reader.u8()? } else { 0 };
    let extra = if version >= 308 { reader.u8()? } else { 0 };
    let mut items = [None; 9];
    for (index, slot) in items.iter_mut().enumerate().take(8) {
        if item_bits & (1 << index) != 0 {
            *slot = Some(read_item(reader)?);
        }
    }
    if extra & 2 != 0 {
        items[8] = Some(read_item(reader)?);
    }
    let mut dyes = [None; 9];
    for (index, slot) in dyes.iter_mut().enumerate().take(8) {
        if dye_bits & (1 << index) != 0 {
            *slot = Some(read_item(reader)?);
        }
    }
    if extra & 4 != 0 {
        dyes[8] = Some(read_item(reader)?);
    }
    let misc = if extra & 1 != 0 {
        Some(read_item(reader)?)
    } else {
        None
    };
    Ok(DisplayDoll {
        items,
        dyes,
        misc,
        pose,
    })
}

fn write_display_doll(writer: &mut PacketWriter, doll: &DisplayDoll, version: i32) {
    let mut item_bits = 0u8;
    for (index, item) in doll.items.iter().enumerate().take(8) {
        if item.is_some() {
            item_bits |= 1 << index;
        }
    }
    let mut dye_bits = 0u8;
    for (index, dye) in doll.dyes.iter().enumerate().take(8) {
        if dye.is_some() {
            dye_bits |= 1 << index;
        }
    }
    writer.u8(item_bits);
    writer.u8(dye_bits);
    if version >= 307 {
        writer.u8(doll.pose);
    }
    if version >= 308 {
        let mut extra = 0u8;
        if doll.misc.is_some() {
            extra |= 1;
        }
        if doll.items[8].is_some() {
            extra |= 2;
        }
        if doll.dyes[8].is_some() {
            extra |= 4;
        }
        writer.u8(extra);
    }
    for item in doll.items.iter().take(8).flatten() {
        write_item(writer, *item);
    }
    if let Some(item) = doll.items[8] {
        write_item(writer, item);
    }
    for dye in doll.dyes.iter().take(8).flatten() {
        write_item(writer, *dye);
    }
    if let Some(dye) = doll.dyes[8] {
        write_item(writer, dye);
    }
    if let Some(misc) = doll.misc {
        write_item(writer, misc);
    }
}

fn read_hat_rack(reader: &mut PacketReader<'_>) -> Result<HatRack, TileEntityError> {
    let slots = reader.u8()?;
    let mut items = [None; 2];
    for (index, slot) in items.iter_mut().enumerate() {
        if slots & (1 << index) != 0 {
            *slot = Some(read_item(reader)?);
        }
    }
    let mut dyes = [None; 2];
    for (index, slot) in dyes.iter_mut().enumerate() {
        if slots & (1 << (index + 2)) != 0 {
            *slot = Some(read_item(reader)?);
        }
    }
    Ok(HatRack { items, dyes })
}

fn write_hat_rack(writer: &mut PacketWriter, rack: &HatRack) {
    let mut slots = 0u8;
    for (index, item) in rack.items.iter().enumerate() {
        if item.is_some() {
            slots |= 1 << index;
        }
    }
    for (index, dye) in rack.dyes.iter().enumerate() {
        if dye.is_some() {
            slots |= 1 << (index + 2);
        }
    }
    writer.u8(slots);
    for item in rack.items.iter().flatten() {
        write_item(writer, *item);
    }
    for dye in rack.dyes.iter().flatten() {
        write_item(writer, *dye);
    }
}
