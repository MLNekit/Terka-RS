//! Terraria TCP framing and protocol messages.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod boss_summon;
pub mod buff_sync;
pub mod chest_sync;
pub mod client;
pub mod consumable_use;
pub mod equip_sync;
pub mod event_status;
pub mod fishing_sync;
pub mod frame;
pub mod handshake;
pub mod inventory_sync;
pub mod item_sync;
pub mod npc_sync;
pub mod packet;
pub mod player_hp;
pub mod player_sync;
pub mod projectile_sync;
pub mod rate_limit;
pub mod remote_equip;
pub mod server;
pub mod session;
pub mod shop_sync;
pub mod tcp;
pub mod tile_edit;
pub mod tile_entity;
pub mod tile_frames;
pub mod tile_section;
pub mod time_sync;
pub mod wire_toggle;
pub mod world_info;

pub use frame::{Frame, read_frame, write_frame};
