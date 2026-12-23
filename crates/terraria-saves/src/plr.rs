//! Terraria player save (`.plr`) core data.
//!
//! The file is AES-128-CBC encrypted; the key and IV are the public string
//! `h3y_gUyZ` encoded as UTF-16 LE, and the payload is zero-padded to a block
//! boundary. This module parses the format version, the metadata block and the
//! character data up to the miscellaneous state flags: appearance, stats,
//! equipment, inventory, banks, buffs and spawn points. Journey powers and
//! loadouts are not parsed yet. The format has no official specification; the
//! layout follows public community parsers of the original format.

use aes::Aes128;
use cbc::cipher::block_padding::NoPadding;
use cbc::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use cbc::{Decryptor, Encryptor};

use crate::error::SaveError;
use crate::reader::ByteReader;

/// Public AES key and IV: `h3y_gUyZ` in UTF-16 LE.
pub const KEY: [u8; 16] = [
    0x68, 0x00, 0x33, 0x00, 0x79, 0x00, 0x5F, 0x00, 0x67, 0x00, 0x55, 0x00, 0x79, 0x00, 0x5A, 0x00,
];

/// Metadata magic `relogic` in the low seven bytes of the word.
pub const MAGIC: u64 = u64::from_le_bytes([0x72, 0x65, 0x6C, 0x6F, 0x67, 0x69, 0x63, 0x00]);

/// Metadata file-type byte of player files.
pub const PLAYER_FILE_TYPE: u8 = 3;

/// Number of armor, accessory and vanity slots.
pub const ARMOR_SLOTS: usize = 20;
/// Number of dye slots.
pub const DYE_SLOTS: usize = 10;
/// Number of main inventory slots.
pub const INVENTORY_SLOTS: usize = 58;
/// Number of miscellaneous equipment slots (pet, light, mount, hook, cart).
pub const MISC_SLOTS: usize = 5;
/// Number of slots per storage bank.
pub const BANK_SLOTS: usize = 40;
/// Largest number of saved spawn points.
pub const MAX_SPAWN_POINTS: usize = 200;

/// Mask of the metadata magic in the word.
const MAGIC_MASK: u64 = 0x00FF_FFFF_FFFF_FFFF;
/// First format version with the metadata block.
const METADATA_VERSION: i32 = 135;
/// First format version with the current equipment layout.
const ARMOR_VERSION: i32 = 124;

/// One saved item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlrItem {
    /// Item type id, zero when empty.
    pub item: i32,
    /// Stack size.
    pub stack: i32,
    /// Prefix byte.
    pub prefix: u8,
    /// Whether the item is favorited.
    pub favorited: bool,
}

impl PlrItem {
    /// An empty slot.
    pub const EMPTY: Self = Self {
        item: 0,
        stack: 0,
        prefix: 0,
        favorited: false,
    };
}

/// One saved spawn point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlrSpawnPoint {
    /// Tile X.
    pub x: i32,
    /// Tile Y.
    pub y: i32,
    /// World index.
    pub world_id: i32,
    /// World name.
    pub world_name: String,
}

/// One Journey mode power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlrPower {
    /// Power id.
    pub id: u16,
    /// Numeric value; booleans are stored as 0 or 1.
    pub value: f32,
}

/// One saved equipment loadout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlrLoadout {
    /// Armor and accessories.
    pub armor: Vec<PlrItem>,
    /// Dyes.
    pub dye: Vec<PlrItem>,
    /// Hidden slot flags.
    pub hide: Vec<bool>,
}

/// Parsed player header and core character data.
#[derive(Debug, Clone, PartialEq)]
pub struct PlrFile {
    /// Save format version, not the game version.
    pub version: i32,
    /// File type byte from the metadata word (always 3 here).
    pub file_type: u8,
    /// Number of times the file was saved.
    pub revision: u32,
    /// Whether the character is marked favorite.
    pub favorite: bool,
    /// Character name.
    pub name: String,
    /// Difficulty: 0 Classic, 1 Mediumcore, 2 Hardcore, 3 Journey.
    pub difficulty: u8,
    /// Play time in .NET `TimeSpan` ticks.
    pub play_time: i64,
    /// Hair style.
    pub hair: i32,
    /// Hair dye id.
    pub hair_dye: u8,
    /// Skin variant id.
    pub skin_variant: u8,
    /// Current life.
    pub life: i32,
    /// Maximum life.
    pub life_max: i32,
    /// Current mana.
    pub mana: i32,
    /// Maximum mana.
    pub mana_max: i32,
    /// Seven appearance colors as RGB: hair, skin, eyes, shirt, under-shirt,
    /// pants, shoes.
    pub colors: [[u8; 3]; 7],
    /// Armor, accessories and vanity equipment.
    pub armor: Vec<PlrItem>,
    /// Dye slots.
    pub dye: Vec<PlrItem>,
    /// Main inventory (coins and ammo included).
    pub inventory: Vec<PlrItem>,
    /// Pet, light, mount, hook and cart equipment.
    pub misc_equips: Vec<PlrItem>,
    /// Matching miscellaneous dyes.
    pub misc_dyes: Vec<PlrItem>,
    /// Piggy Bank slots.
    pub bank1: Vec<PlrItem>,
    /// Safe slots.
    pub bank2: Vec<PlrItem>,
    /// Defender's Forge slots.
    pub bank3: Vec<PlrItem>,
    /// Void Vault slots.
    pub bank4: Vec<PlrItem>,
    /// Void Vault info byte.
    pub void_vault: u8,
    /// Active buffs as `(type, ticks left)`, one per raw slot.
    pub buffs: Vec<(i32, i32)>,
    /// Saved spawn points.
    pub spawn_points: Vec<PlrSpawnPoint>,
    /// Journey mode powers.
    pub powers: Vec<PlrPower>,
    /// Super cart bits.
    pub super_cart: u8,
    /// Saved equipment loadouts.
    pub loadouts: Vec<PlrLoadout>,
    /// Crafting refund items.
    pub crafting_refunds: Vec<PlrItem>,
    /// One-time dialogue keys seen.
    pub dialogues: Vec<String>,
}

/// Decrypts a player save.
///
/// # Errors
///
/// Fails when the ciphertext length is not a whole number of blocks.
pub fn decrypt(bytes: &[u8]) -> Result<Vec<u8>, SaveError> {
    let decryptor =
        Decryptor::<Aes128>::new_from_slices(&KEY, &KEY).map_err(|_| SaveError::BadPadding)?;
    let mut buffer = bytes.to_vec();
    let plain = decryptor
        .decrypt_padded_mut::<NoPadding>(&mut buffer)
        .map_err(|_| SaveError::BadPadding)?;
    Ok(plain.to_vec())
}

/// Encrypts player data with the same public key, zero-padding the last block.
///
/// # Errors
///
/// Fails only on an invalid buffer length, which cannot happen here.
pub fn encrypt(data: &[u8]) -> Result<Vec<u8>, SaveError> {
    let encryptor =
        Encryptor::<Aes128>::new_from_slices(&KEY, &KEY).map_err(|_| SaveError::BadPadding)?;
    let padded = data.len().div_ceil(16) * 16;
    let mut buffer = vec![0u8; padded];
    buffer[..data.len()].copy_from_slice(data);
    let ciphertext = encryptor
        .encrypt_padded_mut::<NoPadding>(&mut buffer, padded)
        .map_err(|_| SaveError::BadPadding)?;
    Ok(ciphertext.to_vec())
}

/// Reads one armor or dye slot.
fn read_equip(reader: &mut ByteReader<'_>, version: i32) -> Result<PlrItem, SaveError> {
    let item = reader.i32()?;
    let prefix = reader.u8()?;
    let favorited = version >= 322 && reader.bool()?;
    Ok(PlrItem {
        item,
        stack: i32::from(item != 0),
        prefix,
        favorited,
    })
}

/// Reads one main inventory slot.
fn read_inventory(reader: &mut ByteReader<'_>, version: i32) -> Result<PlrItem, SaveError> {
    let item = reader.i32()?;
    let stack = reader.i32()?;
    let prefix = reader.u8()?;
    let favorited = version >= 114 && reader.bool()?;
    Ok(PlrItem {
        item,
        stack,
        prefix,
        favorited,
    })
}

/// Reads one loadout slot.
fn read_loadout_item(reader: &mut ByteReader<'_>, version: i32) -> Result<PlrItem, SaveError> {
    let item = reader.i32()?;
    let stack = reader.i32()?;
    let prefix = reader.u8()?;
    let favorited = version >= 322 && reader.bool()?;
    Ok(PlrItem {
        item,
        stack,
        prefix,
        favorited,
    })
}

/// Reads one bank slot; the favorite flag exists only from `favorite_gate`.
fn read_bank(
    reader: &mut ByteReader<'_>,
    version: i32,
    favorite_gate: i32,
) -> Result<PlrItem, SaveError> {
    let item = reader.i32()?;
    let stack = reader.i32()?;
    let prefix = reader.u8()?;
    let favorited = version >= favorite_gate && reader.bool()?;
    Ok(PlrItem {
        item,
        stack,
        prefix,
        favorited,
    })
}

/// Reads `count` bank slots.
fn read_bank_slots(
    reader: &mut ByteReader<'_>,
    version: i32,
    count: usize,
    favorite_gate: i32,
) -> Result<Vec<PlrItem>, SaveError> {
    let mut slots = Vec::with_capacity(count);
    for _ in 0..count {
        slots.push(read_bank(reader, version, favorite_gate)?);
    }
    Ok(slots)
}

/// Parses a player save.
///
/// # Errors
///
/// Fails on invalid encryption, a truncated payload or non-player metadata.
#[allow(clippy::too_many_lines)]
pub fn parse(bytes: &[u8]) -> Result<PlrFile, SaveError> {
    let data = decrypt(bytes)?;
    let mut reader = ByteReader::new(&data);
    let version = reader.i32()?;
    let (file_type, revision, favorite) = if version >= METADATA_VERSION {
        let word = reader.u64()?;
        let magic = word & MAGIC_MASK;
        if magic != MAGIC {
            let raw = magic.to_le_bytes();
            return Err(SaveError::BadPlayerMagic([
                raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6],
            ]));
        }
        let file_type = u8::try_from(word >> 56).unwrap_or(0);
        if file_type != PLAYER_FILE_TYPE {
            return Err(SaveError::BadPlayerFileType(file_type));
        }
        let revision = reader.u32()?;
        let flags = reader.u64()?;
        (file_type, revision, flags & 1 == 1)
    } else {
        (PLAYER_FILE_TYPE, 0, false)
    };

    let name = reader.string()?;
    let mut difficulty = 0;
    if version >= 10 {
        if version >= 17 {
            difficulty = reader.u8()?;
        } else if reader.bool()? {
            difficulty = 2;
        }
    }
    let play_time = if version >= 138 {
        i64::from_le_bytes(reader.array::<8>()?)
    } else {
        0
    };
    let hair = reader.i32()?;
    let hair_dye = if version >= 82 { reader.u8()? } else { 0 };
    if version >= 283 {
        let _team = reader.u8()?;
    }
    if version >= ARMOR_VERSION {
        let _hide_visual = (reader.u8()?, reader.u8()?);
    } else if version >= 83 {
        let _hide_visual = reader.u8()?;
    }
    if version >= 119 {
        let _hide_misc = reader.u8()?;
    }
    let skin_variant = if version <= 17 {
        // Derived from hair by the original; not modelled.
        0
    } else if version < 107 {
        if reader.bool()? { 0 } else { 4 }
    } else {
        reader.u8()?
    };
    let life = reader.i32()?;
    let life_max = reader.i32()?;
    let mana = reader.i32()?;
    let mana_max = reader.i32()?;
    if version >= 125 {
        let _extra_accessory = reader.bool()?;
    }
    if version >= 229 {
        let _unlocked_biome_torches = reader.bool()?;
        let _using_biome_torches = reader.bool()?;
        if version >= 256 {
            let _ate_artisan_bread = reader.bool()?;
        }
        if version >= 324 {
            let _reserved = reader.bool()?;
        }
        if version >= 260 {
            for _ in 0..6 {
                let _used_crystal = reader.bool()?;
            }
        }
    }
    if version >= 182 {
        let _downed_dd2 = reader.bool()?;
    }
    if version >= 128 {
        let _tax_money = reader.i32()?;
    }
    if version >= 254 {
        let _deaths_pve = reader.i32()?;
        let _deaths_pvp = reader.i32()?;
    }
    let mut colors = [[0u8; 3]; 7];
    for color in &mut colors {
        *color = [reader.u8()?, reader.u8()?, reader.u8()?];
    }

    let mut armor = Vec::new();
    let mut dye = Vec::new();
    let mut inventory = Vec::new();
    if version >= ARMOR_VERSION {
        for _ in 0..ARMOR_SLOTS {
            armor.push(read_equip(&mut reader, version)?);
        }
        for _ in 0..DYE_SLOTS {
            dye.push(read_equip(&mut reader, version)?);
        }
        for _ in 0..INVENTORY_SLOTS {
            inventory.push(read_inventory(&mut reader, version)?);
        }
    }

    let mut misc_equips = Vec::new();
    let mut misc_dyes = Vec::new();
    if version >= 117 {
        for index in 0..MISC_SLOTS {
            if version < 136 && index == 1 {
                continue;
            }
            misc_equips.push(read_equip(&mut reader, version)?);
            misc_dyes.push(read_equip(&mut reader, version)?);
        }
    }
    let mut bank1 = Vec::new();
    let mut bank2 = Vec::new();
    let mut bank3 = Vec::new();
    let mut bank4 = Vec::new();
    let mut void_vault = 0;
    if version >= 58 {
        bank1 = read_bank_slots(&mut reader, version, BANK_SLOTS, i32::MAX)?;
        bank2 = read_bank_slots(&mut reader, version, BANK_SLOTS, i32::MAX)?;
        if version >= 182 {
            bank3 = read_bank_slots(&mut reader, version, BANK_SLOTS, i32::MAX)?;
        }
        if version >= 198 {
            bank4 = read_bank_slots(&mut reader, version, BANK_SLOTS, 255)?;
        }
        if version >= 199 {
            void_vault = reader.u8()?;
        }
    }

    let mut buffs = Vec::new();
    if version >= 11 {
        let count = if version >= 252 {
            44
        } else if version >= 74 {
            22
        } else {
            10
        };
        for _ in 0..count {
            let kind = reader.i32()?;
            let time = reader.i32()?;
            buffs.push((kind, time));
        }
    }

    let mut spawn_points = Vec::new();
    while spawn_points.len() < MAX_SPAWN_POINTS {
        let x = reader.i32()?;
        if x == -1 {
            break;
        }
        let y = reader.i32()?;
        let world_id = reader.i32()?;
        let world_name = reader.string()?;
        spawn_points.push(PlrSpawnPoint {
            x,
            y,
            world_id,
            world_name,
        });
    }

    if version >= 16 {
        let _hotbar_locked = reader.bool()?;
    }
    if version >= 115 {
        for _ in 0..13 {
            let _hide_info = reader.bool()?;
        }
    }
    if version >= 98 {
        let _angler_quests = reader.i32()?;
    }
    if version >= 162 {
        for _ in 0..4 {
            let _dpad = reader.i32()?;
        }
    }
    if version >= 164 {
        let count = if version >= 230 {
            12
        } else if version >= 197 {
            11
        } else if version >= 167 {
            10
        } else {
            8
        };
        for _ in 0..count {
            let _builder = reader.i32()?;
        }
    }
    if version >= 181 {
        let _bartender = reader.i32()?;
    }
    if version >= 200 {
        let dead = reader.bool()?;
        if dead {
            let _respawn = reader.i32()?;
        }
    }
    if version >= 202 {
        let _last_save = reader.u64()?;
    }
    if version >= 206 {
        let _golfer = reader.i32()?;
    }

    let mut powers = Vec::new();
    if version >= 220 {
        while reader.bool()? {
            let id = reader.u16()?;
            let value = match id {
                8 | 12 | 14 => reader.f32()?,
                0 | 5 | 9 | 10 | 11 | 13 => f32::from(u8::from(reader.bool()?)),
                _ => return Err(SaveError::UnsupportedCreativePower(id)),
            };
            powers.push(PlrPower { id, value });
        }
    }
    let super_cart = if version >= 253 { reader.u8()? } else { 0 };
    let mut loadouts = Vec::new();
    if version >= 262 {
        let _current_loadout = reader.i32()?;
        for _ in 0..3 {
            let mut armor = Vec::with_capacity(ARMOR_SLOTS);
            for _ in 0..ARMOR_SLOTS {
                armor.push(read_loadout_item(&mut reader, version)?);
            }
            let mut dye = Vec::with_capacity(DYE_SLOTS);
            for _ in 0..DYE_SLOTS {
                dye.push(read_loadout_item(&mut reader, version)?);
            }
            let mut hide = Vec::with_capacity(DYE_SLOTS);
            for _ in 0..DYE_SLOTS {
                hide.push(reader.bool()?);
            }
            loadouts.push(PlrLoadout { armor, dye, hide });
        }
    }
    if version >= 280 {
        let _voice_variant = reader.u8()?;
    }
    if version >= 281 {
        let _voice_pitch = reader.f32()?;
    }
    let mut crafting_refunds = Vec::new();
    if version >= 300 {
        let count = reader.i32()?;
        if count < 0 {
            return Err(SaveError::InvalidCollectionCount(count));
        }
        for _ in 0..count {
            let item = reader.i32()?;
            let stack = reader.i32()?;
            let prefix = reader.u8()?;
            crafting_refunds.push(PlrItem {
                item,
                stack,
                prefix,
                favorited: false,
            });
        }
    }
    let mut dialogues = Vec::new();
    if version >= 310 {
        let count = reader.i32()?;
        if count < 0 {
            return Err(SaveError::InvalidCollectionCount(count));
        }
        for _ in 0..count {
            dialogues.push(reader.string()?);
        }
    }

    Ok(PlrFile {
        version,
        file_type,
        revision,
        favorite,
        name,
        difficulty,
        play_time,
        hair,
        hair_dye,
        skin_variant,
        life,
        life_max,
        mana,
        mana_max,
        colors,
        armor,
        dye,
        inventory,
        misc_equips,
        misc_dyes,
        bank1,
        bank2,
        bank3,
        bank4,
        void_vault,
        buffs,
        spawn_points,
        powers,
        super_cart,
        loadouts,
        crafting_refunds,
        dialogues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_equip(data: &mut Vec<u8>, item: i32) {
        data.extend_from_slice(&item.to_le_bytes());
        data.push(0);
        data.push(0); // favorited (v>=322)
    }

    fn push_inventory(data: &mut Vec<u8>, item: i32, stack: i32) {
        data.extend_from_slice(&item.to_le_bytes());
        data.extend_from_slice(&stack.to_le_bytes());
        data.push(0);
        data.push(0); // favorited (v>=114)
    }

    fn push_bank(data: &mut Vec<u8>, item: i32, favorite: bool) {
        data.extend_from_slice(&item.to_le_bytes());
        data.extend_from_slice(&2i32.to_le_bytes());
        data.push(0);
        if favorite {
            data.push(1); // favorited (v>=255)
        }
    }

    /// A full modern payload with known values.
    #[allow(clippy::too_many_lines)]
    fn payload(version: i32) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&version.to_le_bytes());
        if version >= METADATA_VERSION {
            let word = MAGIC | (u64::from(PLAYER_FILE_TYPE) << 56);
            data.extend_from_slice(&word.to_le_bytes());
            data.extend_from_slice(&7u32.to_le_bytes());
            data.extend_from_slice(&1u64.to_le_bytes()); // favorite bit
        }
        data.push(6); // name length
        data.extend_from_slice(b"Tester");
        if version >= 17 {
            data.push(3); // Journey
        }
        data.extend_from_slice(&1234i64.to_le_bytes()); // play time
        data.extend_from_slice(&12i32.to_le_bytes()); // hair
        data.push(2); // hair dye
        data.push(0); // team (v>=283)
        data.extend_from_slice(&[0, 0]); // hide visual
        data.push(0); // hide misc
        data.push(7); // skin variant
        for value in [400i32, 500, 100, 200] {
            data.extend_from_slice(&value.to_le_bytes());
        }
        data.push(1); // extra accessory
        data.extend_from_slice(&[0; 2]); // biome torches
        data.push(0); // artisan (v>=256)
        data.push(0); // reserved (v>=324)
        data.extend_from_slice(&[0; 6]); // crystals (v>=260)
        data.push(0); // DD2 (v>=182)
        data.extend_from_slice(&0i32.to_le_bytes()); // tax (v>=128)
        data.extend_from_slice(&0i32.to_le_bytes()); // deaths PvE (v>=254)
        data.extend_from_slice(&0i32.to_le_bytes()); // deaths PvP
        for value in [10u8, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190, 200, 210] {
            data.push(value);
        }
        for item in 1..=20 {
            push_equip(&mut data, item);
        }
        for item in 21..=30 {
            push_equip(&mut data, item);
        }
        for item in 31..=88 {
            push_inventory(&mut data, item, 2);
        }
        // Misc equips and dyes.
        for item in 90..95 {
            push_equip(&mut data, item);
            push_equip(&mut data, item + 100);
        }
        // Four banks of 40 slots plus the Void Vault byte.
        for bank in 0..4 {
            for slot in 0..BANK_SLOTS {
                let item = 1000 + bank * 100 + slot as i32;
                push_bank(&mut data, item, bank == 3);
            }
        }
        data.push(5); // void vault info
        // Buffs: one lit slot then empty ones.
        data.extend_from_slice(&1i32.to_le_bytes());
        data.extend_from_slice(&100i32.to_le_bytes());
        for _ in 1..44 {
            data.extend_from_slice(&0i32.to_le_bytes());
            data.extend_from_slice(&0i32.to_le_bytes());
        }
        // One spawn point and the sentinel.
        data.extend_from_slice(&10i32.to_le_bytes());
        data.extend_from_slice(&20i32.to_le_bytes());
        data.extend_from_slice(&1i32.to_le_bytes());
        data.push(5);
        data.extend_from_slice(b"World");
        data.extend_from_slice(&(-1i32).to_le_bytes());
        // Misc state.
        data.push(0); // hotbar locked
        data.extend_from_slice(&[0; 13]); // hide info
        data.extend_from_slice(&0i32.to_le_bytes()); // angler quests
        data.extend_from_slice(&[0; 16]); // 4 dpad ints
        data.extend_from_slice(&[0; 48]); // 12 builder ints
        data.extend_from_slice(&0i32.to_le_bytes()); // bartender
        data.push(0); // not dead
        data.extend_from_slice(&0u64.to_le_bytes()); // last save
        data.extend_from_slice(&0i32.to_le_bytes()); // golfer
        // Journey powers: god mode on, time speed half, then end.
        data.push(1);
        data.extend_from_slice(&5u16.to_le_bytes());
        data.push(1);
        data.push(1);
        data.extend_from_slice(&8u16.to_le_bytes());
        data.extend_from_slice(&0.5f32.to_le_bytes());
        data.push(0);
        data.push(3); // super cart bits
        // Three loadouts.
        data.extend_from_slice(&0i32.to_le_bytes()); // current
        for _ in 0..3 {
            for item in 1..=20i32 {
                data.extend_from_slice(&item.to_le_bytes());
                data.extend_from_slice(&1i32.to_le_bytes());
                data.push(0);
                data.push(0);
            }
            for item in 21..=30i32 {
                data.extend_from_slice(&item.to_le_bytes());
                data.extend_from_slice(&1i32.to_le_bytes());
                data.push(0);
                data.push(0);
            }
            data.extend_from_slice(&[0; 10]); // hide flags
        }
        data.push(1); // voice variant
        data.extend_from_slice(&0.0f32.to_le_bytes()); // pitch
        // One crafting refund.
        data.extend_from_slice(&1i32.to_le_bytes());
        data.extend_from_slice(&5i32.to_le_bytes());
        data.extend_from_slice(&1i32.to_le_bytes());
        data.push(0);
        // One dialogue.
        data.extend_from_slice(&1i32.to_le_bytes());
        data.push(5);
        data.extend_from_slice(b"hello");
        data
    }

    #[test]
    fn character_core_roundtrips() {
        let data = payload(326);
        let encrypted = encrypt(&data).unwrap();
        let plr = parse(&encrypted).unwrap();
        assert_eq!(plr.version, 326);
        assert_eq!(plr.file_type, PLAYER_FILE_TYPE);
        assert_eq!(plr.revision, 7);
        assert!(plr.favorite);
        assert_eq!(plr.name, "Tester");
        assert_eq!(plr.difficulty, 3);
        assert_eq!(plr.play_time, 1234);
        assert_eq!(plr.hair, 12);
        assert_eq!(plr.hair_dye, 2);
        assert_eq!(plr.skin_variant, 7);
        assert_eq!((plr.life, plr.life_max, plr.mana, plr.mana_max), (400, 500, 100, 200));
        assert_eq!(plr.colors[0], [10, 20, 30]);
        assert_eq!(plr.colors[6], [190, 200, 210]);
        assert_eq!(plr.armor.len(), ARMOR_SLOTS);
        assert_eq!(plr.armor[0].item, 1);
        assert_eq!(plr.inventory.len(), INVENTORY_SLOTS);
        assert_eq!(plr.inventory[57].item, 88);
        assert_eq!(plr.misc_equips.len(), MISC_SLOTS);
        assert_eq!(plr.misc_equips[0].item, 90);
        assert_eq!(plr.misc_dyes[4].item, 194);
        assert_eq!(plr.bank1.len(), BANK_SLOTS);
        assert_eq!(plr.bank1[0].item, 1000);
        assert_eq!(plr.bank2[0].item, 1100);
        assert_eq!(plr.bank3[0].item, 1200);
        assert_eq!(plr.bank4[0].item, 1300);
        assert!(plr.bank4[0].favorited);
        assert_eq!(plr.void_vault, 5);
        assert_eq!(plr.buffs.len(), 44);
        assert_eq!(plr.buffs[0], (1, 100));
        assert_eq!(plr.spawn_points.len(), 1);
        assert_eq!(plr.spawn_points[0].world_name, "World");
        assert_eq!(plr.powers.len(), 2);
        assert_eq!(plr.powers[0], PlrPower { id: 5, value: 1.0 });
        assert_eq!(plr.powers[1], PlrPower { id: 8, value: 0.5 });
        assert_eq!(plr.super_cart, 3);
        assert_eq!(plr.loadouts.len(), 3);
        assert_eq!(plr.loadouts[0].armor[0].item, 1);
        assert_eq!(plr.loadouts[0].dye[0].item, 21);
        assert_eq!(plr.crafting_refunds[0].item, 5);
        assert_eq!(plr.dialogues, vec!["hello".to_string()]);
    }

    #[test]
    fn a_non_player_file_is_rejected() {
        let mut data = 279i32.to_le_bytes().to_vec();
        let word = MAGIC | (2u64 << 56);
        data.extend_from_slice(&word.to_le_bytes());
        data.extend_from_slice(&[0u8; 32]);
        let encrypted = encrypt(&data).unwrap();
        assert!(matches!(
            parse(&encrypted),
            Err(SaveError::BadPlayerFileType(2))
        ));
    }

    #[test]
    fn garbage_is_rejected() {
        assert!(parse(&[0u8; 8]).is_err());
        let mut data = 279i32.to_le_bytes().to_vec();
        data.extend_from_slice(&[0u8; 13]);
        let encrypted = encrypt(&data).unwrap();
        assert!(matches!(
            parse(&encrypted),
            Err(SaveError::BadPlayerMagic(_))
        ));
    }

    #[test]
    fn an_old_header_parses_without_metadata() {
        let mut data = 40i32.to_le_bytes().to_vec();
        data.push(3);
        data.extend_from_slice(b"Old");
        data.push(0); // difficulty byte
        data.extend_from_slice(&0i32.to_le_bytes()); // hair
        data.push(1); // male (v<107)
        for _ in 0..4 {
            data.extend_from_slice(&0i32.to_le_bytes()); // stats
        }
        data.extend_from_slice(&[0; 21]); // colors
        for _ in 0..10 {
            data.extend_from_slice(&0i32.to_le_bytes()); // buff type
            data.extend_from_slice(&0i32.to_le_bytes()); // buff time
        }
        data.extend_from_slice(&(-1i32).to_le_bytes()); // no spawn points
        data.push(0); // hotbar locked (v>=16)
        let encrypted = encrypt(&data).unwrap();
        let plr = parse(&encrypted).unwrap();
        assert_eq!(plr.version, 40);
        assert_eq!(plr.name, "Old");
    }
}
