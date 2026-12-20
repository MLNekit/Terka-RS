//! Handshake state-machine and TCP round-trip tests.

use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use terraria_net::handshake::{ClientHandshake, ServerHandshake, version_string};
use terraria_net::tcp::{client_handshake, server_handshake};

#[test]
fn in_memory_handshake_completes() {
    let mut client = ClientHandshake::new(version_string(329));
    let mut server = ServerHandshake::new(0, 329);
    let request = client.start();
    let response = server.handle(&request).unwrap().unwrap();
    assert_eq!(client.handle(&response).unwrap(), Some(0));
}

#[test]
fn version_mismatch_is_rejected() {
    let client = ClientHandshake::new(version_string(328));
    let mut server = ServerHandshake::new(0, 329);
    let request = client.start();
    assert!(server.handle(&request).is_err());
}

#[test]
fn wrong_client_message_is_rejected() {
    let mut server = ServerHandshake::new(0, 329);
    let frame = terraria_net::Frame::new(3, vec![0]);
    assert!(server.handle(&frame).is_err());
}

#[test]
fn truncated_connect_request_is_rejected() {
    let mut server = ServerHandshake::new(0, 329);
    let frame = terraria_net::Frame::new(1, vec![10, b'x']);
    assert!(server.handle(&frame).is_err());
}

#[test]
fn trailing_bytes_in_continue_connecting_are_rejected() {
    let mut client = ClientHandshake::new(version_string(329));
    let frame = terraria_net::Frame::new(3, vec![0, 0, 9]);
    assert!(client.handle(&frame).is_err());
}

#[test]
fn tcp_handshake_roundtrips() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        server_handshake(&mut stream, 0, 329)
    });
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let slot = client_handshake(&mut stream, 329).unwrap();
    assert_eq!(slot, 0);
    assert_eq!(server.join().unwrap().unwrap(), 0);
}
