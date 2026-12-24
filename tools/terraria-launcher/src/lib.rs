//! Launcher support library: discovery, license checks, asset extraction,
//! building the client and launching it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod build;
pub mod config;
pub mod detect;
pub mod extract;
pub mod launch;
