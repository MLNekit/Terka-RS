//! Terraria's `DynamicSpriteFont` asset.
//!
//! `ReLogic.Graphics.DynamicSpriteFontReader` writes:
//! `Single` spacing, `Int32` line spacing, one `Char` default character,
//! `Int32` page count, then per page a nested `Texture2D`, two
//! `List<Rectangle>` tables (glyphs and cropping), a `List<Char>` and a
//! `List<Vector3>` of kerning. Every nested list starts with its 7-bit type id.
//! The four per-page tables have the same length.
//!
//! The format was established from the installed game's data and documented
//! in `docs/reference/`; no original code was used.

use super::reader::ByteReader;
use super::texture::Texture2D;
use super::{Xnb, XnbError};

/// Upper bound on atlas pages; the installed fonts use 160.
const MAX_FONT_PAGES: usize = 1024;
/// Upper bound on entries in a per-page table.
const MAX_TABLE_ENTRIES: usize = 1_000_000;

/// An integer rectangle, as stored by XNA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rectangle {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width in pixels.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
}

/// A three-component float vector, as stored by XNA.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    /// First component.
    pub x: f32,
    /// Second component.
    pub y: f32,
    /// Third component.
    pub z: f32,
}

/// One atlas page and its character metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct FontPage {
    texture: Texture2D,
    glyphs: Vec<Rectangle>,
    cropping: Vec<Rectangle>,
    characters: Vec<char>,
    kerning: Vec<Vector3>,
}

impl FontPage {
    /// Atlas texture for this page.
    #[must_use]
    pub fn texture(&self) -> &Texture2D {
        &self.texture
    }

    /// Source rectangles of the glyphs in the atlas.
    #[must_use]
    pub fn glyphs(&self) -> &[Rectangle] {
        &self.glyphs
    }

    /// Cropping rectangles applied after drawing a glyph.
    #[must_use]
    pub fn cropping(&self) -> &[Rectangle] {
        &self.cropping
    }

    /// Characters mapped to the glyphs, in the same order.
    #[must_use]
    pub fn characters(&self) -> &[char] {
        &self.characters
    }

    /// Kerning vectors for each character.
    #[must_use]
    pub fn kerning(&self) -> &[Vector3] {
        &self.kerning
    }
}

/// A decoded `DynamicSpriteFont`.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicSpriteFont {
    spacing: f32,
    line_spacing: i32,
    default_character: char,
    pages: Vec<FontPage>,
}

impl DynamicSpriteFont {
    /// Parses the payload written by `DynamicSpriteFontReader`.
    pub fn parse(data: &[u8]) -> Result<Self, XnbError> {
        let mut r = ByteReader::new(data);
        let spacing = r.f32()?;
        let line_spacing = r.i32()?;
        let default_character = read_character(&mut r)?;
        let page_count = r.i32()?;
        if page_count < 0 || page_count as usize > MAX_FONT_PAGES {
            return Err(XnbError::InvalidListCount {
                kind: "font page",
                count: page_count,
            });
        }
        let mut pages = Vec::with_capacity(page_count as usize);
        for _ in 0..page_count {
            read_type_id(&mut r)?;
            let texture = Texture2D::read(&mut r)?;
            let glyphs = read_rectangles(&mut r, "glyph")?;
            let cropping = read_rectangles(&mut r, "cropping")?;
            let characters = read_characters(&mut r)?;
            let kerning = read_kerning(&mut r)?;
            if glyphs.len() != cropping.len()
                || glyphs.len() != characters.len()
                || glyphs.len() != kerning.len()
            {
                return Err(XnbError::FontTableLengthMismatch {
                    glyphs: glyphs.len(),
                    cropping: cropping.len(),
                    characters: characters.len(),
                    kerning: kerning.len(),
                });
            }
            pages.push(FontPage {
                texture,
                glyphs,
                cropping,
                characters,
                kerning,
            });
        }
        if !r.is_empty() {
            return Err(XnbError::TrailingBytes(r.remaining()));
        }
        Ok(Self {
            spacing,
            line_spacing,
            default_character,
            pages,
        })
    }

    /// Extra spacing between characters, in pixels.
    #[must_use]
    pub fn spacing(&self) -> f32 {
        self.spacing
    }

    /// Baseline-to-baseline distance.
    #[must_use]
    pub fn line_spacing(&self) -> i32 {
        self.line_spacing
    }

    /// Character substituted for missing glyphs.
    #[must_use]
    pub fn default_character(&self) -> char {
        self.default_character
    }

    /// Atlas pages.
    #[must_use]
    pub fn pages(&self) -> &[FontPage] {
        &self.pages
    }
}

impl Xnb {
    /// Parses the primary object as a Terraria `DynamicSpriteFont`.
    pub fn dynamic_sprite_font(&self) -> Result<DynamicSpriteFont, XnbError> {
        let reader = self.primary_reader().type_name();
        if reader != "DynamicSpriteFontReader" {
            return Err(XnbError::WrongReader {
                expected: "DynamicSpriteFontReader",
                found: reader.to_owned(),
            });
        }
        DynamicSpriteFont::parse(self.primary_data())
    }
}

fn read_type_id(r: &mut ByteReader<'_>) -> Result<usize, XnbError> {
    let id = r.seven_bit_int()?;
    if id == 0 {
        return Err(XnbError::NullNestedObject);
    }
    Ok(id)
}

fn read_count(r: &mut ByteReader<'_>, kind: &'static str) -> Result<usize, XnbError> {
    let count = r.i32()?;
    if count < 0 || count as usize > MAX_TABLE_ENTRIES {
        return Err(XnbError::InvalidListCount { kind, count });
    }
    Ok(count as usize)
}

fn read_rectangles(r: &mut ByteReader<'_>, kind: &'static str) -> Result<Vec<Rectangle>, XnbError> {
    read_type_id(r)?;
    let count = read_count(r, kind)?;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(Rectangle {
            x: r.i32()?,
            y: r.i32()?,
            width: r.i32()?,
            height: r.i32()?,
        });
    }
    Ok(out)
}

fn read_character(r: &mut ByteReader<'_>) -> Result<char, XnbError> {
    let character = r.char()?;
    if u32::from(character) > 0xFFFF {
        return Err(XnbError::SupplementaryCharacter(u32::from(character)));
    }
    Ok(character)
}

fn read_characters(r: &mut ByteReader<'_>) -> Result<Vec<char>, XnbError> {
    read_type_id(r)?;
    let count = read_count(r, "character")?;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(read_character(r)?);
    }
    Ok(out)
}

fn read_kerning(r: &mut ByteReader<'_>) -> Result<Vec<Vector3>, XnbError> {
    read_type_id(r)?;
    let count = read_count(r, "kerning")?;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(Vector3 {
            x: r.f32()?,
            y: r.f32()?,
            z: r.f32()?,
        });
    }
    Ok(out)
}
