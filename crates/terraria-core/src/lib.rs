//! Shared Terraria domain types.
//!
//! This crate has no rendering, I/O or engine dependencies: it is the bottom
//! of the dependency graph.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod tile;

pub use tile::{LiquidKind, Tile};
