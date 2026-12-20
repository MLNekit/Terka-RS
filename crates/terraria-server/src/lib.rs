//! Authoritative server simulation for Terraria-RS.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod game;
pub mod server;
pub mod world_sync;

pub use game::GameState;
pub use server::GameServer;
