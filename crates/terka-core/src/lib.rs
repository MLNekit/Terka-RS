//! Shared Terraria domain types.
//!
//! This crate has no rendering, I/O or engine dependencies: it is the bottom
//! of the dependency graph.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod math;
pub mod rng;
pub mod tile;
pub mod time;

pub use math::Rect;
pub use rng::SplitMix64;
pub use tile::{LiquidKind, Tile};
