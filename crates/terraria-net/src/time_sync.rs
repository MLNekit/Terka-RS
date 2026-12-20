//! World time synchronization (extension message).

use thiserror::Error;

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};

/// Message id for world time.
pub const TIME_SYNC: u8 = 244;

/// Time sync failures.
#[derive(Debug, Error)]
pub enum TimeSyncError {
    /// The frame carries another message.
    #[error("expected Time Sync ({TIME_SYNC}), got {0}")]
    UnexpectedMessage(u8),
    /// The payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// The time is not finite or is negative.
    #[error("invalid world time")]
    InvalidTime,
}

/// World time in seconds since the cycle start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeSync {
    /// Simulation time.
    pub time: f32,
}

impl TimeSync {
    /// Parses the message.
    pub fn parse(frame: &Frame) -> Result<Self, TimeSyncError> {
        if frame.id != TIME_SYNC {
            return Err(TimeSyncError::UnexpectedMessage(frame.id));
        }
        let mut reader = PacketReader::new(&frame.payload);
        let sync = Self {
            time: reader.f32()?,
        };
        reader.finish()?;
        if !sync.time.is_finite() || sync.time < 0.0 {
            return Err(TimeSyncError::InvalidTime);
        }
        Ok(sync)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.f32(self.time);
        Frame::new(TIME_SYNC, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_roundtrips() {
        let sync = TimeSync { time: 42.5 };
        assert_eq!(TimeSync::parse(&sync.to_frame()).unwrap(), sync);
    }

    #[test]
    fn invalid_times_are_rejected() {
        for time in [-1.0, f32::NAN, f32::INFINITY] {
            assert!(matches!(
                TimeSync::parse(&TimeSync { time }.to_frame()),
                Err(TimeSyncError::InvalidTime)
            ));
        }
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(TIME_SYNC, vec![1, 2]);
        assert!(TimeSync::parse(&frame).is_err());
    }
}
