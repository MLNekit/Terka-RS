//! XACT Global Settings (`XGSF`) category parser.
//!
//! Category entries are 10 bytes: instance limit, fade-in, fade-out, max
//! instance behaviour, parent, volume byte and visibility. The volume byte is
//! converted with the same XACT logarithmic curve used by the runtime.

use std::path::Path;

use thiserror::Error;

const HEADER_MIN: usize = 77;
const MAX_CATEGORIES: u16 = 1024;

/// XGS parsing failures.
#[derive(Debug, Error)]
pub enum XgsError {
    /// File I/O failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Signature is not `XGSF`.
    #[error("not an XGS settings file")]
    BadMagic,
    /// The header layout is not the supported version.
    #[error("unsupported XGS header version {0}")]
    UnsupportedVersion(u16),
    /// An offset or count is outside the file.
    #[error("malformed XGS: {0}")]
    Malformed(&'static str),
    /// A category name is not UTF-8.
    #[error("category name at {0} is not UTF-8")]
    InvalidName(usize),
}

/// One XACT audio category.
#[derive(Debug, Clone, PartialEq)]
pub struct XgsCategory {
    /// Friendly name.
    pub name: String,
    /// Maximum simultaneous instances.
    pub instance_limit: u8,
    /// Fade-in milliseconds.
    pub fade_in_ms: u16,
    /// Fade-out milliseconds.
    pub fade_out_ms: u16,
    /// Behaviour when the instance limit is reached.
    pub max_instance_behavior: u8,
    /// Parent category index.
    pub parent: Option<usize>,
    /// Linear amplitude ratio.
    pub volume: f32,
    /// Visibility flag.
    pub visibility: u8,
}

/// One XACT global variable.
#[derive(Debug, Clone, PartialEq)]
pub struct XgsVariable {
    /// Friendly name.
    pub name: String,
    /// Accessibility flag.
    pub accessibility: u8,
    /// Initial value.
    pub initial: f32,
    /// Minimum value.
    pub min: f32,
    /// Maximum value.
    pub max: f32,
}

/// One point of a runtime parameter control curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct XgsRpcPoint {
    /// Input value.
    pub x: f32,
    /// Output value.
    pub y: f32,
    /// Interpolation/curve type.
    pub kind: u8,
}

/// Runtime parameter control attached to a variable.
#[derive(Debug, Clone, PartialEq)]
pub struct XgsRpc {
    /// Variable index.
    pub variable: usize,
    /// Parameter id.
    pub parameter: u16,
    /// Control points.
    pub points: Vec<XgsRpcPoint>,
}

/// Parsed global settings.
#[derive(Debug, Clone, PartialEq)]
pub struct XgsSettings {
    /// Categories in file order.
    pub categories: Vec<XgsCategory>,
    /// Global variables.
    pub variables: Vec<XgsVariable>,
    /// Runtime parameter controls.
    pub rpcs: Vec<XgsRpc>,
}

impl XgsSettings {
    /// Opens and parses an XGS file.
    pub fn open(path: &Path) -> Result<Self, XgsError> {
        Self::parse(&std::fs::read(path)?)
    }

    /// Parses an XGS buffer.
    pub fn parse(data: &[u8]) -> Result<Self, XgsError> {
        if data.get(..4) != Some(b"XGSF") {
            return Err(XgsError::BadMagic);
        }
        let _content_version = u16_at(data, 4)?;
        let tool_version = u16_at(data, 6)?;
        if tool_version != 42 {
            return Err(XgsError::UnsupportedVersion(tool_version));
        }
        if data.len() < HEADER_MIN {
            return Err(XgsError::Malformed("header"));
        }
        let category_count = u16_at(data, 19)?;
        if category_count > MAX_CATEGORIES {
            return Err(XgsError::Malformed("category count"));
        }
        let variable_count = u16_at(data, 21)?;
        let rpc_count = u16_at(data, 27)?;
        if variable_count > MAX_CATEGORIES || rpc_count > MAX_CATEGORIES {
            return Err(XgsError::Malformed("variable/RPC count"));
        }
        let category_offset = u32_at(data, 33)? as usize;
        let category_name_index = u32_at(data, 45)? as usize;
        let variable_offset = u32_at(data, 37)? as usize;
        let variable_name_index = u32_at(data, 53)? as usize;
        let rpc_offset = u32_at(data, 65)? as usize;

        let categories =
            parse_categories(data, category_count, category_offset, category_name_index)?;
        let variables =
            parse_variables(data, variable_count, variable_offset, variable_name_index)?;
        let rpcs = parse_rpcs(data, rpc_count, rpc_offset, variables.len())?;
        Ok(Self {
            categories,
            variables,
            rpcs,
        })
    }

    /// Category by name.
    #[must_use]
    pub fn category(&self, name: &str) -> Option<&XgsCategory> {
        self.categories.iter().find(|item| item.name == name)
    }

    /// Linear volume of a category.
    #[must_use]
    pub fn volume(&self, name: &str) -> Option<f32> {
        self.category(name).map(|category| category.volume)
    }

    /// Variable by name.
    #[must_use]
    pub fn variable(&self, name: &str) -> Option<&XgsVariable> {
        self.variables.iter().find(|item| item.name == name)
    }
}

/// Converts the XACT volume byte to a linear amplitude ratio.
#[must_use]
pub fn volume_from_byte(byte: u8) -> f32 {
    let decibel = 3969.0 * (f64::from(byte) / 28240.0).log10() + 8715.0;
    let decibel = decibel as f32;
    10f32.powf(decibel / 2000.0)
}

fn parse_categories(
    data: &[u8],
    count: u16,
    offset: usize,
    name_index: usize,
) -> Result<Vec<XgsCategory>, XgsError> {
    let mut categories = Vec::with_capacity(usize::from(count));
    for index in 0..usize::from(count) {
        let base = offset
            .checked_add(index * 10)
            .ok_or(XgsError::Malformed("category offset"))?;
        let parent_raw = u16_at(data, base + 6)?;
        let name_index_offset = name_index
            .checked_add(index * 6)
            .ok_or(XgsError::Malformed("name index"))?;
        let name_offset = u32_at(data, name_index_offset)? as usize;
        categories.push(XgsCategory {
            name: read_name(data, name_offset)?,
            instance_limit: u8_at(data, base)?,
            fade_in_ms: u16_at(data, base + 1)?,
            fade_out_ms: u16_at(data, base + 3)?,
            max_instance_behavior: u8_at(data, base + 5)? >> 3,
            parent: (parent_raw != u16::MAX).then_some(usize::from(parent_raw)),
            volume: volume_from_byte(u8_at(data, base + 8)?),
            visibility: u8_at(data, base + 9)?,
        });
    }
    for category in &categories {
        if let Some(parent) = category.parent
            && parent >= categories.len()
        {
            return Err(XgsError::Malformed("parent category"));
        }
    }
    Ok(categories)
}

fn parse_variables(
    data: &[u8],
    count: u16,
    offset: usize,
    name_index: usize,
) -> Result<Vec<XgsVariable>, XgsError> {
    let mut variables = Vec::with_capacity(usize::from(count));
    for index in 0..usize::from(count) {
        let base = offset
            .checked_add(index * 13)
            .ok_or(XgsError::Malformed("variable offset"))?;
        let name_index_offset = name_index
            .checked_add(index * 6)
            .ok_or(XgsError::Malformed("variable name index"))?;
        let name_offset = u32_at(data, name_index_offset)? as usize;
        variables.push(XgsVariable {
            name: read_name(data, name_offset)?,
            accessibility: u8_at(data, base)?,
            initial: f32_at(data, base + 1)?,
            min: f32_at(data, base + 5)?,
            max: f32_at(data, base + 9)?,
        });
    }
    Ok(variables)
}

fn parse_rpcs(
    data: &[u8],
    count: u16,
    offset: usize,
    variable_count: usize,
) -> Result<Vec<XgsRpc>, XgsError> {
    let mut rpcs = Vec::with_capacity(usize::from(count));
    let mut cursor = offset;
    for _ in 0..count {
        let variable = usize::from(u16_at(data, cursor)?);
        cursor += 2;
        let point_count = u8_at(data, cursor)?;
        cursor += 1;
        let parameter = u16_at(data, cursor)?;
        cursor += 2;
        if variable >= variable_count {
            return Err(XgsError::Malformed("RPC variable"));
        }
        let mut points = Vec::with_capacity(usize::from(point_count));
        for _ in 0..point_count {
            points.push(XgsRpcPoint {
                x: f32_at(data, cursor)?,
                y: f32_at(data, cursor + 4)?,
                kind: u8_at(data, cursor + 8)?,
            });
            cursor += 9;
        }
        rpcs.push(XgsRpc {
            variable,
            parameter,
            points,
        });
    }
    Ok(rpcs)
}

fn read_name(data: &[u8], offset: usize) -> Result<String, XgsError> {
    let tail = data
        .get(offset..)
        .ok_or(XgsError::Malformed("name offset"))?;
    let end = tail
        .iter()
        .take(257)
        .position(|byte| *byte == 0)
        .ok_or(XgsError::Malformed("name terminator"))?;
    std::str::from_utf8(&tail[..end])
        .map(str::to_owned)
        .map_err(|_| XgsError::InvalidName(offset))
}

fn u8_at(data: &[u8], offset: usize) -> Result<u8, XgsError> {
    data.get(offset).copied().ok_or(XgsError::Malformed("u8"))
}

fn u16_at(data: &[u8], offset: usize) -> Result<u16, XgsError> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or(XgsError::Malformed("u16"))?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32, XgsError> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or(XgsError::Malformed("u32"))?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn f32_at(data: &[u8], offset: usize) -> Result<f32, XgsError> {
    Ok(f32::from_bits(u32_at(data, offset)?))
}
