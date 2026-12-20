//! License-gated access to Terraria's original assets.
//!
//! The crate never ships game assets. [`TerrariaInstall`] verifies that a
//! Terraria installation is present and carries Steam ownership evidence,
//! and the [`xnb`] module decodes its XNA content files.
//!
//! # Example
//!
//! ```no_run
//! use std::path::Path;
//! use terraria_assets::TerrariaInstall;
//!
//! let install = TerrariaInstall::open(Path::new(r"D:\SteamLibrary\steamapps\common\Terraria"))?;
//! println!("{} content files", install.evidence().content_entries);
//! # Ok::<(), terraria_assets::InstallError>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod catalog;
pub mod install;
pub mod xnb;

pub use catalog::{Asset, AssetCache, AssetCatalog, AssetError};
pub use install::{InstallError, LicenseEvidence, TerrariaInstall};
pub use xnb::{
    DynamicSpriteFont, Effect, FontPage, Platform, ReaderInfo, Rectangle, SoundEffect,
    SurfaceFormat, Texture2D, TextureMip, Vector3, Xnb, XnbError,
};
