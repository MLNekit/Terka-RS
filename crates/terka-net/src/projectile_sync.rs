//! Projectile spawn messages.
//!
//! This is our own extension payload (`PROJECTILE_SPAWN`), not Terraria's
//! full message 27: it carries only what the authoritative server needs to
//! recreate a player's shot.

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for a projectile spawn.
pub const PROJECTILE_SPAWN: u8 = 252;
/// Message id for a projectile removal.
pub const PROJECTILE_REMOVE: u8 = 246;

/// Projectile message failures.
#[derive(Debug, Error)]
pub enum ProjectileSyncError {
    /// The frame carries another message.
    #[error("expected Projectile Spawn ({PROJECTILE_SPAWN}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// A field is not finite or out of range.
    #[error("invalid projectile field")]
    InvalidValue,
}

/// A projectile spawned by a player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectileSpawn {
    /// Server projectile id; clients send 0 until the server assigns one.
    pub id: i16,
    /// Owner player slot.
    pub owner: u8,
    /// Position X.
    pub x: f32,
    /// Position Y.
    pub y: f32,
    /// Velocity X.
    pub vx: f32,
    /// Velocity Y.
    pub vy: f32,
    /// Damage per hit.
    pub damage: i32,
    /// Projectile kind id (`ProjectileType`); 0 is unclassified.
    pub kind: u16,
}

impl ProjectileSpawn {
    /// Parses the message, rejecting non-finite geometry and negative damage.
    pub fn parse(frame: &Frame) -> Result<Self, ProjectileSyncError> {
        if frame.id != PROJECTILE_SPAWN {
            return Err(ProjectileSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let spawn = Self {
            id: reader.i16()?,
            owner: reader.u8()?,
            x: reader.f32()?,
            y: reader.f32()?,
            vx: reader.f32()?,
            vy: reader.f32()?,
            damage: reader.i32()?,
            kind: reader.u16()?,
        };
        reader.finish()?;
        if ![spawn.x, spawn.y, spawn.vx, spawn.vy]
            .iter()
            .all(|value| value.is_finite())
            || spawn.damage < 0
        {
            return Err(ProjectileSyncError::InvalidValue);
        }
        Ok(spawn)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.i16(self.id);
        writer.u8(self.owner);
        writer.f32(self.x);
        writer.f32(self.y);
        writer.f32(self.vx);
        writer.f32(self.vy);
        writer.i32(self.damage);
        writer.u16(self.kind);
        Frame::new(PROJECTILE_SPAWN, writer.into_inner())
    }
}

/// A projectile that left the server simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectileRemove {
    /// Server projectile id.
    pub id: i16,
}

impl ProjectileRemove {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, ProjectileSyncError> {
        if frame.id != PROJECTILE_REMOVE {
            return Err(ProjectileSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let removal = Self { id: reader.i16()? };
        reader.finish()?;
        Ok(removal)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.i16(self.id);
        Frame::new(PROJECTILE_REMOVE, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spawn_roundtrips() {
        let spawn = ProjectileSpawn {
            id: 0,
            owner: 3,
            x: 10.5,
            y: -4.0,
            vx: 120.0,
            vy: -30.0,
            damage: 25,
            kind: 1,
        };
        let frame = spawn.to_frame();
        assert_eq!(ProjectileSpawn::parse(&frame).unwrap(), spawn);
    }

    #[test]
    fn wrong_id_is_rejected() {
        let mut frame = ProjectileSpawn {
            id: 0,
            owner: 0,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            damage: 1,
            kind: 0,
        }
        .to_frame();
        frame.id = 13;
        assert!(matches!(
            ProjectileSpawn::parse(&frame),
            Err(ProjectileSyncError::UnexpectedMessage(13))
        ));
    }

    #[test]
    fn invalid_values_are_rejected() {
        let mut spawn = ProjectileSpawn {
            id: 0,
            owner: 0,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            damage: 1,
            kind: 0,
        };
        spawn.damage = -1;
        assert!(matches!(
            ProjectileSpawn::parse(&spawn.to_frame()),
            Err(ProjectileSyncError::InvalidValue)
        ));
        spawn.damage = 1;
        spawn.x = f32::NAN;
        assert!(matches!(
            ProjectileSpawn::parse(&spawn.to_frame()),
            Err(ProjectileSyncError::InvalidValue)
        ));
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(PROJECTILE_SPAWN, vec![0; 5]);
        assert!(ProjectileSpawn::parse(&frame).is_err());
    }

    #[test]
    fn removal_roundtrips() {
        let removal = ProjectileRemove { id: 42 };
        assert_eq!(
            ProjectileRemove::parse(&removal.to_frame()).unwrap(),
            removal
        );
        let mut frame = removal.to_frame();
        frame.id = 13;
        assert!(matches!(
            ProjectileRemove::parse(&frame),
            Err(ProjectileSyncError::UnexpectedMessage(13))
        ));
    }
}
