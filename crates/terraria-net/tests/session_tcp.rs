//! TCP integration: player sync followed by reconnect within grace.

use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use terraria_net::frame::{read_frame, write_frame};
use terraria_net::player_sync::PlayerSync;
use terraria_net::rate_limit::TokenBucket;
use terraria_net::server::{Server, ServerConfig};
use terraria_net::session::{PlayerState, SessionRegistry};
use terraria_net::tcp::client_handshake;

fn server() -> Server {
    Server::bind(
        "127.0.0.1:0",
        ServerConfig {
            connection_rate: 100.0,
            connection_burst: 100.0,
            packet_rate: 100.0,
            packet_burst: 100.0,
        },
    )
    .unwrap()
}

fn handshake_pair(server: &mut Server, address: SocketAddr) -> (TcpStream, TcpStream, TokenBucket) {
    let client = TcpStream::connect(address).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut handshake_client = client.try_clone().unwrap();
    let handle = std::thread::spawn(move || client_handshake(&mut handshake_client, 329));
    let (mut server_stream, mut packets) = server.accept().unwrap().unwrap();
    server_stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let slot = server
        .serve_handshake(&mut server_stream, &mut packets, 0, 329)
        .unwrap();
    assert_eq!(slot, 0);
    assert_eq!(handle.join().unwrap().unwrap(), 0);
    (client, server_stream, packets)
}

#[test]
fn player_sync_survives_a_reconnect_within_grace() {
    let mut server = server();
    let address = server.local_addr().unwrap();
    let mut sessions = SessionRegistry::new(2, 5.0);

    let (mut client, mut server_stream, _) = handshake_pair(&mut server, address);
    let slot = sessions.connect(0.0).unwrap().slot;
    let sync = PlayerSync::new(slot, 123.0, 456.0);
    write_frame(&mut client, &sync.to_frame().unwrap()).unwrap();
    let received = read_frame(&mut server_stream).unwrap().unwrap();
    let received = PlayerSync::parse(&received).unwrap();
    assert_eq!(received.x, 123.0);
    assert!(sessions.set_player(
        slot,
        PlayerState {
            name: "Tester".to_owned(),
            x: received.x,
            y: received.y,
            life: 100,
        }
    ));
    sessions.disconnect(slot, 10.0);
    drop(client);
    drop(server_stream);

    let (_client, _server_stream, _) = handshake_pair(&mut server, address);
    let reconnected = sessions.connect(11.0).unwrap();
    assert_eq!(reconnected.slot, slot);
    assert!(reconnected.reconnected);
    assert_eq!(sessions.player(slot).unwrap().x, 123.0);

    sessions.disconnect(slot, 20.0);
    let (_client, _server_stream, _) = handshake_pair(&mut server, address);
    let fresh = sessions.connect(30.0).unwrap();
    assert_eq!(fresh.slot, slot);
    assert!(!fresh.reconnected);
    assert!(sessions.player(slot).is_none());
}
