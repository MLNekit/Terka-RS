//! `Effect` asset decoding.
//!
//! XNA stores a compiled effect as an `i32` byte count followed by the
//! platform-specific compiled effect bytecode. The bytes are kept opaque:
//! compiling or executing shaders belongs to the renderer, not the asset layer.

use super::reader::ByteReader;
use super::{Xnb, XnbError};

/// Largest accepted compiled effect; real Terraria shaders are far smaller.
const MAX_EFFECT_BYTES: usize = 64 << 20;

/// A compiled effect asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    bytecode: Vec<u8>,
}

impl Effect {
    /// Parses the payload written by XNA's `EffectReader`.
    pub fn parse(data: &[u8]) -> Result<Self, XnbError> {
        let mut r = ByteReader::new(data);
        let length = r.i32()?;
        if length < 0 {
            return Err(XnbError::InvalidLength(length));
        }
        let length = length as usize;
        if length > MAX_EFFECT_BYTES {
            return Err(XnbError::AssetTooLarge {
                kind: "effect",
                size: length,
            });
        }
        let bytecode = r.take(length)?.to_vec();
        if !r.is_empty() {
            return Err(XnbError::TrailingBytes(r.remaining()));
        }
        Ok(Self { bytecode })
    }

    /// Compiled effect bytecode exactly as stored in the XNB.
    #[must_use]
    pub fn bytecode(&self) -> &[u8] {
        &self.bytecode
    }
}

impl Xnb {
    /// Parses the primary object as an `Effect`.
    pub fn effect(&self) -> Result<Effect, XnbError> {
        let reader = self.primary_reader().type_name();
        if reader != "EffectReader" {
            return Err(XnbError::WrongReader {
                expected: "EffectReader",
                found: reader.to_owned(),
            });
        }
        Effect::parse(self.primary_data())
    }
}
