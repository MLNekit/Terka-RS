//! NPC Update message (id 23).

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id.
pub const NPC_UPDATE: u8 = 23;

/// NPC sync parsing failures.
#[derive(Debug, Error)]
pub enum NpcSyncError {
    /// The frame carries another message.
    #[error("expected NPC Update (23), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// Life width is not 1, 2 or 4 bytes.
    #[error("invalid NPC life width {0}")]
    InvalidLifeSize(u8),
}

/// Synchronized hostile NPC state.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcSync {
    /// NPC slot.
    pub npc_id: i16,
    /// Position X.
    pub x: f32,
    /// Position Y.
    pub y: f32,
    /// Velocity X.
    pub vx: f32,
    /// Velocity Y.
    pub vy: f32,
    /// Player target id.
    pub target: u16,
    /// Flags 1 (AI presence, direction, life-max).
    pub flags1: u8,
    /// Flags 2 (stats scaling).
    pub flags2: u8,
    /// AI floats for each set AI flag.
    pub ai: Vec<f32>,
    /// NPC net id (type).
    pub net_id: i16,
    /// Multiplayer difficulty player count.
    pub player_count: Option<u8>,
    /// Strength multiplier.
    pub strength: Option<f32>,
    /// Life value, when present.
    pub life: Option<i32>,
    life_size: u8,
    remainder: Vec<u8>,
}

impl NpcSync {
    /// Creates a sync with no optional fields.
    #[must_use]
    pub fn new(npc_id: i16, net_id: i16, x: f32, y: f32) -> Self {
        Self {
            npc_id,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            target: 0,
            flags1: 0,
            flags2: 0,
            ai: Vec::new(),
            net_id,
            player_count: None,
            strength: None,
            life: None,
            life_size: 0,
            remainder: Vec::new(),
        }
    }

    /// Fields after the modelled prefix.
    #[must_use]
    pub fn remainder(&self) -> &[u8] {
        &self.remainder
    }

    /// Attaches a life value, choosing the narrowest signed width.
    #[must_use]
    pub fn with_life(mut self, life: i32) -> Self {
        self.life = Some(life);
        self.life_size = if i8::try_from(life).is_ok() {
            1
        } else if i16::try_from(life).is_ok() {
            2
        } else {
            4
        };
        self
    }

    /// Parses message 23.
    pub fn parse(frame: &Frame) -> Result<Self, NpcSyncError> {
        if frame.id != NPC_UPDATE {
            return Err(NpcSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let npc_id = reader.i16()?;
        let x = reader.f32()?;
        let y = reader.f32()?;
        let vx = reader.f32()?;
        let vy = reader.f32()?;
        let target = reader.u16()?;
        let flags1 = reader.u8()?;
        let flags2 = reader.u8()?;
        let ai_count = usize::try_from(((flags1 >> 2) & 0xf).count_ones()).unwrap_or(0);
        let mut ai = Vec::with_capacity(ai_count);
        for _ in 0..ai_count {
            ai.push(reader.f32()?);
        }
        let net_id = reader.i16()?;
        let player_count = if flags2 & 1 != 0 {
            Some(reader.u8()?)
        } else {
            None
        };
        let strength = if flags2 & 4 != 0 {
            Some(reader.f32()?)
        } else {
            None
        };
        let (life, life_size) = if flags1 & 0x80 == 0 {
            let size = reader.u8()?;
            let life = match size {
                1 => i32::from(i8::from_le_bytes([reader.u8()?])),
                2 => i32::from(reader.i16()?),
                4 => reader.i32()?,
                other => return Err(NpcSyncError::InvalidLifeSize(other)),
            };
            (Some(life), size)
        } else {
            (None, 0)
        };
        let remainder = reader.take(reader.remaining())?.to_vec();
        Ok(Self {
            npc_id,
            x,
            y,
            vx,
            vy,
            target,
            flags1,
            flags2,
            ai,
            net_id,
            player_count,
            strength,
            life,
            life_size,
            remainder,
        })
    }

    /// Serializes message 23.
    pub fn to_frame(&self) -> Frame {
        let mut flags1 = self.flags1 & !0x3c;
        let ai_count = self.ai.len().min(4);
        flags1 |= ((1u8 << ai_count) - 1) << 2;
        if self.life.is_some() {
            flags1 &= !0x80;
        } else {
            flags1 |= 0x80;
        }
        let mut flags2 = self.flags2 & !0x05;
        if self.player_count.is_some() {
            flags2 |= 1;
        }
        if self.strength.is_some() {
            flags2 |= 4;
        }
        let mut writer = PacketWriter::new();
        writer.i16(self.npc_id);
        writer.f32(self.x);
        writer.f32(self.y);
        writer.f32(self.vx);
        writer.f32(self.vy);
        writer.u16(self.target);
        writer.u8(flags1);
        writer.u8(flags2);
        for value in self.ai.iter().take(4) {
            writer.f32(*value);
        }
        writer.i16(self.net_id);
        if let Some(count) = self.player_count {
            writer.u8(count);
        }
        if let Some(strength) = self.strength {
            writer.f32(strength);
        }
        if let Some(life) = self.life {
            writer.u8(self.life_size);
            match self.life_size {
                1 => writer.u8((life as i8) as u8),
                2 => writer.i16(life as i16),
                _ => writer.i32(life),
            }
        }
        writer.bytes(&self.remainder);
        Frame::new(NPC_UPDATE, writer.into_inner())
    }
}
