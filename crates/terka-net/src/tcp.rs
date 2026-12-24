//! Blocking TCP handshake transport.

use std::io;
use std::net::TcpStream;

use thiserror::Error;

use crate::frame::{FrameError, read_frame, write_frame};
use crate::handshake::{ClientHandshake, HandshakeError, ServerHandshake, version_string};

/// TCP handshake failures.
#[derive(Debug, Error)]
pub enum TcpError {
    /// Socket I/O failed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// Frame decoding failed.
    #[error(transparent)]
    Frame(#[from] FrameError),
    /// Handshake messages were invalid.
    #[error(transparent)]
    Handshake(#[from] HandshakeError),
    /// The peer closed before the handshake finished.
    #[error("peer closed the connection during the handshake")]
    Closed,
}

/// Sends `ConnectRequest` and waits for the assigned slot.
pub fn client_handshake(stream: &mut TcpStream, release: i32) -> Result<u8, TcpError> {
    let mut handshake = ClientHandshake::new(version_string(release));
    write_frame(stream, &handshake.start())?;
    let response = read_frame(stream)?.ok_or(TcpError::Closed)?;
    handshake.handle(&response)?.ok_or(TcpError::Closed)
}

/// Accepts `ConnectRequest` on an already connected socket and assigns `slot`.
pub fn server_handshake(stream: &mut TcpStream, slot: u8, release: i32) -> Result<u8, TcpError> {
    let mut handshake = ServerHandshake::new(slot, release);
    let request = read_frame(stream)?.ok_or(TcpError::Closed)?;
    let response = handshake.handle(&request)?.ok_or(TcpError::Closed)?;
    write_frame(stream, &response)?;
    Ok(slot)
}
