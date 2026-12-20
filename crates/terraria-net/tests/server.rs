//! Server loop rate-limit tests.

use std::net::TcpStream;
use std::time::Duration;

use terraria_net::server::{Server, ServerConfig, ServerError};
use terraria_net::tcp::client_handshake;

fn config(connection_burst: f64, packet_burst: f64) -> ServerConfig {
    ServerConfig {
        connection_rate: 1.0,
        connection_burst,
        packet_rate: 1.0,
        packet_burst,
    }
}

#[test]
fn connection_burst_is_limited() {
    let mut server = Server::bind("127.0.0.1:0", config(1.0, 10.0)).unwrap();
    let address = server.local_addr().unwrap();
    let _first = TcpStream::connect(address).unwrap();
    assert!(server.accept().unwrap().is_some());
    let _second = TcpStream::connect(address).unwrap();
    assert!(server.accept().unwrap().is_none());
    server.advance(1.0);
    let _third = TcpStream::connect(address).unwrap();
    assert!(server.accept().unwrap().is_some());
}

#[test]
fn packet_bucket_is_wired_into_the_handshake() {
    let mut server = Server::bind("127.0.0.1:0", config(10.0, 1.0)).unwrap();
    let address = server.local_addr().unwrap();
    let _client = TcpStream::connect(address).unwrap();
    let (mut stream, mut packets) = server.accept().unwrap().unwrap();
    assert!(packets.try_acquire(1.0));
    stream
        .set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();
    let error = server
        .serve_handshake(&mut stream, &mut packets, 0, 329)
        .unwrap_err();
    assert!(matches!(error, ServerError::RateLimited));
}

#[test]
fn handshake_through_server_succeeds() {
    let mut server = Server::bind("127.0.0.1:0", config(10.0, 2.0)).unwrap();
    let address = server.local_addr().unwrap();
    let client = TcpStream::connect(address).unwrap();
    let (mut stream, mut packets) = server.accept().unwrap().unwrap();
    let handle = std::thread::spawn(move || {
        let mut client = client;
        client
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        client_handshake(&mut client, 329)
    });
    let slot = server
        .serve_handshake(&mut stream, &mut packets, 0, 329)
        .unwrap();
    assert_eq!(slot, 0);
    assert_eq!(handle.join().unwrap().unwrap(), 0);
}
