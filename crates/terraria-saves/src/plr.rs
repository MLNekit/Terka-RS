//! Terraria player save (`.plr`) core data.
//!
//! The file is AES-128-CBC encrypted; the key and IV are the public string
//! `h3y_gUyZ` encoded as UTF-16 LE, and the payload is zero-padded to a block
//! boundary. This module parses the format version, the metadata block and the
//! character core up to and including armor, dye and the main inventory. The
//! format has no official specification; the layout follows public community
//! parsers of the original format.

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

/// Parsed player header and core character data.
#[derive(Debug, Clone, PartialEq, Eq)]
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

    /// A full modern payload with known values.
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
        // v>=229 flags: biome torches, using, artisan, reserved, six crystals.
        data.extend_from_slice(&[0; 2]);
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
        assert_eq!(plr.armor[19].item, 20);
        assert_eq!(plr.dye.len(), DYE_SLOTS);
        assert_eq!(plr.dye[0].item, 21);
        assert_eq!(plr.inventory.len(), INVENTORY_SLOTS);
        assert_eq!(plr.inventory[0].item, 31);
        assert_eq!(plr.inventory[0].stack, 2);
        assert_eq!(plr.inventory[57].item, 88);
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
        let encrypted = encrypt(&data).unwrap();
        let plr = parse(&encrypted).unwrap();
        assert_eq!(plr.version, 40);
        assert_eq!(plr.name, "Old");
    }
}
