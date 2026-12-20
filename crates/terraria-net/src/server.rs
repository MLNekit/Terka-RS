//! Minimal server loop primitives with connection and packet rate limits.

use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};

use thiserror::Error;

use crate::frame::{FrameError, read_frame, write_frame};
use crate::handshake::{HandshakeError, ServerHandshake};
use crate::rate_limit::{RateLimitError, TokenBucket};

/// Limits for one server instance.
#[derive(Debug, Clone, Copy)]
pub struct ServerConfig {
    /// Sustained connection attempts per second.
    pub connection_rate: f64,
    /// Connection burst.
    pub connection_burst: f64,
    /// Packets per second per connection.
    pub packet_rate: f64,
    /// Packet burst per connection.
    pub packet_burst: f64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            connection_rate: 10.0,
            connection_burst: 20.0,
            packet_rate: 60.0,
            packet_burst: 120.0,
        }
    }
}

/// Server loop failures.
#[derive(Debug, Error)]
pub enum ServerError {
    /// Socket I/O failed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// Rate-limit configuration is invalid.
    #[error(transparent)]
    RateLimit(#[from] RateLimitError),
    /// Frame decoding failed.
    #[error(transparent)]
    Frame(#[from] FrameError),
    /// Handshake messages were invalid.
    #[error(transparent)]
    Handshake(#[from] HandshakeError),
    /// The packet bucket is empty.
    #[error("packet rate limit exceeded")]
    RateLimited,
    /// The peer closed the connection.
    #[error("connection closed")]
    Closed,
}

/// Listening socket with a connection bucket and per-connection packet buckets.
pub struct Server {
    listener: TcpListener,
    connections: TokenBucket,
    config: ServerConfig,
}

impl Server {
    /// Binds `address` and creates the limiter.
    pub fn bind(address: &str, config: ServerConfig) -> Result<Self, ServerError> {
        let listener = TcpListener::bind(address)?;
        let connections = TokenBucket::new(config.connection_rate, config.connection_burst)?;
        Ok(Self {
            listener,
            connections,
            config,
        })
    }

    /// Actual listening address (useful with port 0).
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Advances the connection bucket by elapsed seconds.
    pub fn advance(&mut self, seconds: f32) {
        self.connections.advance(seconds);
    }

    /// Accepts one connection if the connection bucket allows it.
    ///
    /// A rejected connection is closed immediately and `Ok(None)` returned.
    pub fn accept(&mut self) -> Result<Option<(TcpStream, TokenBucket)>, ServerError> {
        let (stream, _) = self.listener.accept()?;
        if !self.connections.try_acquire(1.0) {
            drop(stream);
            return Ok(None);
        }
        stream.set_nodelay(true)?;
        let packets = TokenBucket::new(self.config.packet_rate, self.config.packet_burst)?;
        Ok(Some((stream, packets)))
    }

    /// Serves the version handshake for one accepted connection.
    ///
    /// Each read and write consumes one packet token.
    pub fn serve_handshake(
        &mut self,
        stream: &mut TcpStream,
        packets: &mut TokenBucket,
        slot: u8,
        release: i32,
    ) -> Result<u8, ServerError> {
        if !packets.try_acquire(1.0) {
            return Err(ServerError::RateLimited);
        }
        let request = read_frame(stream)?.ok_or(ServerError::Closed)?;
        let mut handshake = ServerHandshake::new(slot, release);
        let response = handshake.handle(&request)?.ok_or(ServerError::Closed)?;
        if !packets.try_acquire(1.0) {
            return Err(ServerError::RateLimited);
        }
        write_frame(stream, &response)?;
        Ok(slot)
    }
}
