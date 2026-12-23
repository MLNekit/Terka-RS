//! Reading and writing Terraria save files.
//!
//! The formats are versioned and preserve unknown data verbatim so a file can
//! be read, modified and written back without losing fields this crate does not
//! understand yet.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod error;
pub mod map;
pub mod plr;
mod reader;
pub mod tile;
mod writer;

pub mod world;

pub use error::SaveError;
pub use terraria_core::{LiquidKind, Tile};
pub use tile::TileGrid;
