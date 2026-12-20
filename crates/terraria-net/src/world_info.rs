//! World Info message (id 7).
//!
//! The prefix below is the stable part shared by public protocol
//! descriptions. Later fields vary between Terraria releases, so they are
//! preserved verbatim and written back unchanged.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id.
pub const WORLD_INFO: u8 = 7;

/// World Info parsing failures.
#[derive(Debug, Error)]
pub enum WorldInfoError {
    /// The frame carries another message.
    #[error("expected World Info (7), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
}

/// Basic world metadata from message 7.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldInfo {
    /// Game time.
    pub time: i32,
    /// Day/blood-moon/eclipse flags.
    pub day_and_moon: u8,
    /// Moon phase.
    pub moon_phase: u8,
    /// World width in tiles.
    pub max_tiles_x: i16,
    /// World height in tiles.
    pub max_tiles_y: i16,
    /// Spawn tile X.
    pub spawn_x: i16,
    /// Spawn tile Y.
    pub spawn_y: i16,
    /// Surface layer.
    pub world_surface: i16,
    /// Rock layer.
    pub rock_layer: i16,
    /// Numeric world id.
    pub world_id: i32,
    /// World name.
    pub world_name: String,
    /// Difficulty / game mode byte.
    pub game_mode: u8,
    remainder: Vec<u8>,
}

impl WorldInfo {
    /// Creates world info with no extra trailing fields.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        time: i32,
        day_and_moon: u8,
        moon_phase: u8,
        max_tiles_x: i16,
        max_tiles_y: i16,
        spawn: (i16, i16),
        world_surface: i16,
        rock_layer: i16,
        world_id: i32,
        world_name: impl Into<String>,
        game_mode: u8,
    ) -> Self {
        Self {
            time,
            day_and_moon,
            moon_phase,
            max_tiles_x,
            max_tiles_y,
            spawn_x: spawn.0,
            spawn_y: spawn.1,
            world_surface,
            rock_layer,
            world_id,
            world_name: world_name.into(),
            game_mode,
            remainder: Vec::new(),
        }
    }

    /// Fields after the modelled prefix, preserved for lossless writing.
    #[must_use]
    pub fn remainder(&self) -> &[u8] {
        &self.remainder
    }

    /// Parses message 7.
    pub fn parse(frame: &Frame) -> Result<Self, WorldInfoError> {
        if frame.id != WORLD_INFO {
            return Err(WorldInfoError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let time = reader.i32()?;
        let day_and_moon = reader.u8()?;
        let moon_phase = reader.u8()?;
        let max_tiles_x = reader.i16()?;
        let max_tiles_y = reader.i16()?;
        let spawn_x = reader.i16()?;
        let spawn_y = reader.i16()?;
        let world_surface = reader.i16()?;
        let rock_layer = reader.i16()?;
        let world_id = reader.i32()?;
        let world_name = reader.string()?;
        let game_mode = reader.u8()?;
        let remainder = reader.take(reader.remaining())?.to_vec();
        Ok(Self {
            time,
            day_and_moon,
            moon_phase,
            max_tiles_x,
            max_tiles_y,
            spawn_x,
            spawn_y,
            world_surface,
            rock_layer,
            world_id,
            world_name,
            game_mode,
            remainder,
        })
    }

    /// Serializes the message back to a frame.
    pub fn to_frame(&self) -> Result<Frame, WorldInfoError> {
        let mut writer = PacketWriter::new();
        writer.i32(self.time);
        writer.u8(self.day_and_moon);
        writer.u8(self.moon_phase);
        writer.i16(self.max_tiles_x);
        writer.i16(self.max_tiles_y);
        writer.i16(self.spawn_x);
        writer.i16(self.spawn_y);
        writer.i16(self.world_surface);
        writer.i16(self.rock_layer);
        writer.i32(self.world_id);
        writer.string(&self.world_name);
        writer.u8(self.game_mode);
        writer.bytes(&self.remainder);
        Ok(Frame::new(WORLD_INFO, writer.into_inner()))
    }
}
