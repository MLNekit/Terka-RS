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
    /// The rain intensity is not finite or outside `0..=1`.
    #[error("invalid rain intensity")]
    InvalidRain,
    /// The wind speed is not finite or outside `-10..=10`.
    #[error("invalid wind speed")]
    InvalidWind,
}

/// World time in seconds since the cycle start, with the rain intensity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeSync {
    /// Simulation time.
    pub time: f32,
    /// Rain intensity in `0..=1`.
    pub rain: f32,
    /// Wind speed, positive to the right.
    pub wind: f32,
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
            rain: reader.f32()?,
            wind: reader.f32()?,
        };
        reader.finish()?;
        if !sync.time.is_finite() || sync.time < 0.0 {
            return Err(TimeSyncError::InvalidTime);
        }
        if !sync.rain.is_finite() || !(0.0..=1.0).contains(&sync.rain) {
            return Err(TimeSyncError::InvalidRain);
        }
        if !sync.wind.is_finite() || !(-10.0..=10.0).contains(&sync.wind) {
            return Err(TimeSyncError::InvalidWind);
        }
        Ok(sync)
    }

    /// Serializes the message.
    pub fn to_frame(&self) -> Frame {
        let mut writer = PacketWriter::new();
        writer.f32(self.time);
        writer.f32(self.rain);
        writer.f32(self.wind);
        Frame::new(TIME_SYNC, writer.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_roundtrips() {
        let sync = TimeSync {
            time: 42.5,
            rain: 0.25,
            wind: -0.75,
        };
        assert_eq!(TimeSync::parse(&sync.to_frame()).unwrap(), sync);
    }

    #[test]
    fn invalid_times_are_rejected() {
        for time in [-1.0, f32::NAN, f32::INFINITY] {
            assert!(matches!(
                TimeSync::parse(
                    &TimeSync {
                        time,
                        rain: 0.0,
                        wind: 0.0
                    }
                    .to_frame()
                ),
                Err(TimeSyncError::InvalidTime)
            ));
        }
    }

    #[test]
    fn invalid_rain_is_rejected() {
        for rain in [-0.1, 1.1, f32::NAN] {
            assert!(matches!(
                TimeSync::parse(
                    &TimeSync {
                        time: 1.0,
                        rain,
                        wind: 0.0
                    }
                    .to_frame()
                ),
                Err(TimeSyncError::InvalidRain)
            ));
        }
    }

    #[test]
    fn invalid_wind_is_rejected() {
        for wind in [-11.0, 11.0, f32::NAN] {
            assert!(matches!(
                TimeSync::parse(
                    &TimeSync {
                        time: 1.0,
                        rain: 0.0,
                        wind
                    }
                    .to_frame()
                ),
                Err(TimeSyncError::InvalidWind)
            ));
        }
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let frame = Frame::new(TIME_SYNC, vec![1, 2]);
        assert!(TimeSync::parse(&frame).is_err());
    }
}
