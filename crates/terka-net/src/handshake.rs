//! Minimal Terraria connection handshake.
//!
//! Client sends `ConnectRequest` with `Terraria<release>`; the server validates
//! the release and answers `ContinueConnecting` with the player slot and a
//! server-flags byte. Later login messages are outside this first slice.

use crate::frame::Frame;
use crate::packet::{PacketError, PacketReader, PacketWriter};
use thiserror::Error;

/// Message id: client version request.
pub const CONNECT_REQUEST: u8 = 1;
/// Message id: server disconnect.
pub const DISCONNECT: u8 = 2;
/// Message id: server accepted the connection and assigned a slot.
pub const CONTINUE_CONNECTING: u8 = 3;

/// Handshake failures.
#[derive(Debug, Error)]
pub enum HandshakeError {
    /// Payload is malformed.
    #[error(transparent)]
    Packet(#[from] PacketError),
    /// A different message id arrived.
    #[error("expected message {expected}, got {found}")]
    UnexpectedMessage {
        /// Id the state machine expected.
        expected: u8,
        /// Id that arrived.
        found: u8,
    },
    /// The client's release string is not the accepted one.
    #[error("unsupported client version {0}")]
    UnsupportedVersion(String),
    /// The handshake step was already performed.
    #[error("handshake is already complete")]
    AlreadyComplete,
}

/// Terraria version string for a release number.
#[must_use]
pub fn version_string(release: i32) -> String {
    format!("Terraria{release}")
}

/// Builds a `ConnectRequest` frame.
#[must_use]
pub fn connect_request(version: &str) -> Frame {
    let mut writer = PacketWriter::new();
    writer.string(version);
    Frame::new(CONNECT_REQUEST, writer.into_inner())
}

/// Parses a `ConnectRequest` payload.
pub fn parse_connect_request(frame: &Frame) -> Result<String, HandshakeError> {
    expect_id(frame, CONNECT_REQUEST)?;
    let mut reader = PacketReader::new(&frame.payload);
    let version = reader.string()?;
    reader.finish()?;
    Ok(version)
}

/// Builds a `ContinueConnecting` frame.
#[must_use]
pub fn continue_connecting(slot: u8, server_flags: u8) -> Frame {
    let mut writer = PacketWriter::new();
    writer.u8(slot);
    writer.u8(server_flags);
    Frame::new(CONTINUE_CONNECTING, writer.into_inner())
}

/// Parses a `ContinueConnecting` payload, returning `(slot, server_flags)`.
pub fn parse_continue_connecting(frame: &Frame) -> Result<(u8, u8), HandshakeError> {
    expect_id(frame, CONTINUE_CONNECTING)?;
    let mut reader = PacketReader::new(&frame.payload);
    let slot = reader.u8()?;
    let flags = if reader.remaining() > 0 {
        reader.u8()?
    } else {
        0
    };
    reader.finish()?;
    Ok((slot, flags))
}

fn expect_id(frame: &Frame, expected: u8) -> Result<(), HandshakeError> {
    if frame.id != expected {
        return Err(HandshakeError::UnexpectedMessage {
            expected,
            found: frame.id,
        });
    }
    Ok(())
}

/// Client side of the handshake.
#[derive(Debug, Clone)]
pub struct ClientHandshake {
    version: String,
    slot: Option<u8>,
}

impl ClientHandshake {
    /// Creates a client for `version`.
    #[must_use]
    pub fn new(version: String) -> Self {
        Self {
            version,
            slot: None,
        }
    }

    /// First frame to send.
    #[must_use]
    pub fn start(&self) -> Frame {
        connect_request(&self.version)
    }

    /// Processes the server's `ContinueConnecting`; returns the slot.
    pub fn handle(&mut self, frame: &Frame) -> Result<Option<u8>, HandshakeError> {
        if self.slot.is_some() {
            return Err(HandshakeError::AlreadyComplete);
        }
        let (slot, _flags) = parse_continue_connecting(frame)?;
        self.slot = Some(slot);
        Ok(Some(slot))
    }
}

/// Server side of the handshake.
#[derive(Debug, Clone)]
pub struct ServerHandshake {
    slot: u8,
    release: i32,
    done: bool,
}

impl ServerHandshake {
    /// Creates a server that assigns `slot` and accepts `release`.
    #[must_use]
    pub fn new(slot: u8, release: i32) -> Self {
        Self {
            slot,
            release,
            done: false,
        }
    }

    /// Processes `ConnectRequest`; returns the response frame.
    pub fn handle(&mut self, frame: &Frame) -> Result<Option<Frame>, HandshakeError> {
        if self.done {
            return Err(HandshakeError::AlreadyComplete);
        }
        let version = parse_connect_request(frame)?;
        let expected = version_string(self.release);
        if version != expected {
            return Err(HandshakeError::UnsupportedVersion(version));
        }
        self.done = true;
        Ok(Some(continue_connecting(self.slot, 0)))
    }
}
