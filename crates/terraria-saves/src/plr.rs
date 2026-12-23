//! Terraria player save (`.plr`) header.
//!
//! The file is AES-128-CBC encrypted; the key and IV are the public string
//! `h3y_gUyZ` encoded as UTF-16 LE. Only the format version and (from version
//! 135) the metadata block are parsed so far; later sections are not
//! implemented yet. The format has no official specification; the layout
//! follows public community documentation of the original format.

use aes::Aes128;
use cbc::cipher::block_padding::Pkcs7;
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

/// Mask of the metadata magic in the word.
const MAGIC_MASK: u64 = 0x00FF_FFFF_FFFF_FFFF;

/// First format version with the metadata block.
const METADATA_VERSION: i32 = 135;

/// Parsed player header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlrHeader {
    /// Save format version, not the game version.
    pub version: i32,
    /// File type byte from the metadata word (always 3 here).
    pub file_type: u8,
    /// Number of times the file was saved.
    pub revision: u32,
    /// Whether the character is marked favorite.
    pub favorite: bool,
}

/// Decrypts a player save.
///
/// # Errors
///
/// Fails when the ciphertext length or padding is invalid.
pub fn decrypt(bytes: &[u8]) -> Result<Vec<u8>, SaveError> {
    let decryptor =
        Decryptor::<Aes128>::new_from_slices(&KEY, &KEY).map_err(|_| SaveError::BadPadding)?;
    let mut buffer = bytes.to_vec();
    let plain = decryptor
        .decrypt_padded_mut::<Pkcs7>(&mut buffer)
        .map_err(|_| SaveError::BadPadding)?;
    Ok(plain.to_vec())
}

/// Encrypts player data with the same public key.
///
/// # Errors
///
/// Fails only on an invalid buffer length, which cannot happen here.
pub fn encrypt(data: &[u8]) -> Result<Vec<u8>, SaveError> {
    let encryptor =
        Encryptor::<Aes128>::new_from_slices(&KEY, &KEY).map_err(|_| SaveError::BadPadding)?;
    let mut buffer = vec![0u8; data.len() + 16];
    buffer[..data.len()].copy_from_slice(data);
    let ciphertext = encryptor
        .encrypt_padded_mut::<Pkcs7>(&mut buffer, data.len())
        .map_err(|_| SaveError::BadPadding)?;
    Ok(ciphertext.to_vec())
}

/// Parses the header of a player save.
///
/// # Errors
///
/// Fails on invalid encryption, a truncated header or non-player metadata.
pub fn parse(bytes: &[u8]) -> Result<PlrHeader, SaveError> {
    let data = decrypt(bytes)?;
    let mut reader = ByteReader::new(&data);
    let version = reader.i32()?;
    if version < METADATA_VERSION {
        return Ok(PlrHeader {
            version,
            file_type: PLAYER_FILE_TYPE,
            revision: 0,
            favorite: false,
        });
    }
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
    Ok(PlrHeader {
        version,
        file_type,
        revision: reader.u32()?,
        favorite: reader.bool()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header_bytes(version: i32, file_type: u8, revision: u32, favorite: bool) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&version.to_le_bytes());
        if version >= METADATA_VERSION {
            let word = MAGIC | (u64::from(file_type) << 56);
            data.extend_from_slice(&word.to_le_bytes());
            data.extend_from_slice(&revision.to_le_bytes());
            data.push(u8::from(favorite));
        }
        data
    }

    #[test]
    fn a_modern_header_roundtrips() {
        let data = header_bytes(279, PLAYER_FILE_TYPE, 7, true);
        let encrypted = encrypt(&data).unwrap();
        let header = parse(&encrypted).unwrap();
        assert_eq!(
            header,
            PlrHeader {
                version: 279,
                file_type: PLAYER_FILE_TYPE,
                revision: 7,
                favorite: true,
            }
        );
    }

    #[test]
    fn an_old_header_has_no_metadata() {
        let data = header_bytes(100, 0, 0, false);
        let encrypted = encrypt(&data).unwrap();
        let header = parse(&encrypted).unwrap();
        assert_eq!(header.version, 100);
    }

    #[test]
    fn a_non_player_file_is_rejected() {
        let data = header_bytes(279, 2, 0, false);
        let encrypted = encrypt(&data).unwrap();
        assert!(matches!(
            parse(&encrypted),
            Err(SaveError::BadPlayerFileType(2))
        ));
    }

    #[test]
    fn garbage_is_rejected() {
        assert!(parse(&[0u8; 8]).is_err());
        // A valid ciphertext of the wrong magic.
        let mut data = 279i32.to_le_bytes().to_vec();
        data.extend_from_slice(&[0u8; 13]);
        let encrypted = encrypt(&data).unwrap();
        assert!(matches!(
            parse(&encrypted),
            Err(SaveError::BadPlayerMagic(_))
        ));
    }
}
