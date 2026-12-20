//! Update Player message (id 13).

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id.
pub const UPDATE_PLAYER: u8 = 13;

/// Player sync parsing failures.
#[derive(Debug, Error)]
pub enum PlayerSyncError {
    /// The frame carries another message.
    #[error("expected Update Player (13), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The pulley flags request velocity but none is stored.
    #[error("pulley flags request velocity but the message has none")]
    MissingVelocity,
}

/// Synchronized player state.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerSync {
    /// Player slot.
    pub slot: u8,
    /// Control flags.
    pub control: u8,
    /// Pulley/misc movement flags.
    pub pulley: u8,
    /// Misc flags.
    pub misc: u8,
    /// Sleeping flags.
    pub sleeping: u8,
    /// Selected inventory slot.
    pub selected_item: u8,
    /// Position X.
    pub x: f32,
    /// Position Y.
    pub y: f32,
    /// Velocity, present when pulley bit 2 is set.
    pub velocity: Option<(f32, f32)>,
    remainder: Vec<u8>,
}

impl PlayerSync {
    /// Creates a sync with zero flags.
    #[must_use]
    pub fn new(slot: u8, x: f32, y: f32) -> Self {
        Self {
            slot,
            control: 0,
            pulley: 0,
            misc: 0,
            sleeping: 0,
            selected_item: 0,
            x,
            y,
            velocity: None,
            remainder: Vec::new(),
        }
    }

    /// Sets velocity and the corresponding pulley flag.
    #[must_use]
    pub fn with_velocity(mut self, vx: f32, vy: f32) -> Self {
        self.velocity = Some((vx, vy));
        self.pulley |= 4;
        self
    }

    /// Fields after the modelled prefix.
    #[must_use]
    pub fn remainder(&self) -> &[u8] {
        &self.remainder
    }

    /// Replaces the trailing fields, used for extensions such as sequence
    /// numbers.
    #[must_use]
    pub fn with_remainder(mut self, remainder: Vec<u8>) -> Self {
        self.remainder = remainder;
        self
    }

    /// Parses message 13.
    pub fn parse(frame: &Frame) -> Result<Self, PlayerSyncError> {
        if frame.id != UPDATE_PLAYER {
            return Err(PlayerSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let slot = reader.u8()?;
        let control = reader.u8()?;
        let pulley = reader.u8()?;
        let misc = reader.u8()?;
        let sleeping = reader.u8()?;
        let selected_item = reader.u8()?;
        let x = reader.f32()?;
        let y = reader.f32()?;
        let velocity = if pulley & 4 != 0 {
            Some((reader.f32()?, reader.f32()?))
        } else {
            None
        };
        let remainder = reader.take(reader.remaining())?.to_vec();
        Ok(Self {
            slot,
            control,
            pulley,
            misc,
            sleeping,
            selected_item,
            x,
            y,
            velocity,
            remainder,
        })
    }

    /// Serializes message 13.
    pub fn to_frame(&self) -> Result<Frame, PlayerSyncError> {
        if self.pulley & 4 != 0 && self.velocity.is_none() {
            return Err(PlayerSyncError::MissingVelocity);
        }
        let mut writer = PacketWriter::new();
        writer.u8(self.slot);
        writer.u8(self.control);
        writer.u8(self.pulley);
        writer.u8(self.misc);
        writer.u8(self.sleeping);
        writer.u8(self.selected_item);
        writer.f32(self.x);
        writer.f32(self.y);
        if let Some((vx, vy)) = self.velocity {
            writer.f32(vx);
            writer.f32(vy);
        }
        writer.bytes(&self.remainder);
        Ok(Frame::new(UPDATE_PLAYER, writer.into_inner()))
    }
}

/// Length of the sequence extension in the trailing fields.
pub const SEQUENCE_LEN: usize = 4;

/// Stores a prediction sequence in the trailing fields.
#[must_use]
pub fn with_sequence(sync: PlayerSync, sequence: u32) -> PlayerSync {
    sync.with_remainder(sequence.to_le_bytes().to_vec())
}

/// Reads a prediction sequence from the trailing fields.
#[must_use]
pub fn sequence(sync: &PlayerSync) -> Option<u32> {
    let bytes: [u8; SEQUENCE_LEN] = sync.remainder().get(..SEQUENCE_LEN)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}
