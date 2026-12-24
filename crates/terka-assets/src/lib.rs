//! Structural installation detection and decoding of Terraria's original assets.
//!
//! The crate never ships game assets. [`TerrariaInstall`] checks that a
//! Terraria installation directory has the expected layout markers (Steam app
//! id file or app manifest, executable, `Content` folder). It does not verify
//! ownership or Steam entitlement; files can be forged. The [`xnb`] module
//! decodes XNA content files from a user-supplied installation.
//!
//! # Example
//!
//! ```no_run
//! use std::path::Path;
//! use terka_assets::TerrariaInstall;
//!
//! let install = TerrariaInstall::open(Path::new(r"D:\SteamLibrary\steamapps\common\Terraria"))?;
//! println!("{} content files", install.evidence().content_entries);
//! # Ok::<(), terka_assets::InstallError>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod catalog;
pub mod install;
pub mod xnb;

pub use catalog::{Asset, AssetCache, AssetCatalog, AssetError};
pub use install::{InstallError, InstallEvidence, TerrariaInstall};
pub use xnb::{
    DynamicSpriteFont, Effect, FontPage, Platform, ReaderInfo, Rectangle, SoundEffect,
    SurfaceFormat, Texture2D, TextureMip, Vector3, Xnb, XnbError,
};
