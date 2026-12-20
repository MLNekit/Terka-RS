//! TCP integration: multi-client sessions and token reconnect.

use std::net::TcpStream;
use std::time::Duration;

use terraria_net::frame::{read_frame, write_frame};
use terraria_net::item_sync::ItemSync;
use terraria_net::npc_sync::NpcSync;
use terraria_net::player_sync::PlayerSync;
use terraria_net::server::{ServerConfig, SessionServer};
use terraria_net::session::{PlayerState, SessionRegistry, SessionRequest, SessionResponse};
use terraria_net::tcp::client_handshake;

fn server() -> SessionServer {
    SessionServer::bind(
        "127.0.0.1:0",
        ServerConfig {
            connection_rate: 100.0,
            connection_burst: 100.0,
            packet_rate: 100.0,
            packet_burst: 100.0,
        },
        SessionRegistry::new(4, 5.0),
        329,
    )
    .unwrap()
}

fn client_session(stream: &mut TcpStream, token: Option<u64>) -> SessionResponse {
    client_handshake(stream, 329).unwrap();
    write_frame(stream, &SessionRequest { token }.to_frame()).unwrap();
    let frame = read_frame(stream).unwrap().unwrap();
    SessionResponse::parse(&frame).unwrap()
}

#[test]
fn npc_and_item_sync_are_broadcast() {
    let mut server = server();
    let address = server.local_addr().unwrap();

    let mut client_a = TcpStream::connect(address).unwrap();
    client_a
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_a = server.spawn_one(0.0).unwrap().unwrap();
    let response_a = client_session(&mut client_a, None);

    let mut client_b = TcpStream::connect(address).unwrap();
    client_b
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_b = server.spawn_one(0.0).unwrap().unwrap();
    let _response_b = client_session(&mut client_b, None);

    let npc = NpcSync::new(1, 2, 30.0, 40.0).with_life(100);
    write_frame(&mut client_a, &npc.to_frame()).unwrap();
    let received = read_frame(&mut client_b).unwrap().unwrap();
    assert_eq!(NpcSync::parse(&received).unwrap(), npc);

    let item = ItemSync {
        item_id: 1,
        x: 5.0,
        y: 6.0,
        vx: 0.0,
        vy: 0.0,
        stack: 1,
        prefix: 0,
        no_delay: 0,
        net_id: 2,
    };
    write_frame(&mut client_a, &item.to_frame()).unwrap();
    let received = read_frame(&mut client_b).unwrap().unwrap();
    assert_eq!(ItemSync::parse(&received).unwrap(), item);

    assert_eq!(response_a.slot, 0);
    drop(client_b);
    drop(client_a);
    handle_b.join().unwrap().unwrap();
    handle_a.join().unwrap().unwrap();
}

#[test]
fn late_client_receives_the_entity_snapshot() {
    let mut server = server();
    let address = server.local_addr().unwrap();

    let mut client_a = TcpStream::connect(address).unwrap();
    client_a
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_a = server.spawn_one(0.0).unwrap().unwrap();
    let _response_a = client_session(&mut client_a, None);

    let mut client_b = TcpStream::connect(address).unwrap();
    client_b
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_b = server.spawn_one(0.0).unwrap().unwrap();
    let _response_b = client_session(&mut client_b, None);

    let npc = NpcSync::new(1, 2, 30.0, 40.0).with_life(100);
    write_frame(&mut client_a, &npc.to_frame()).unwrap();
    let received = read_frame(&mut client_b).unwrap().unwrap();
    assert_eq!(NpcSync::parse(&received).unwrap(), npc);

    let item = ItemSync {
        item_id: 1,
        x: 5.0,
        y: 6.0,
        vx: 0.0,
        vy: 0.0,
        stack: 1,
        prefix: 0,
        no_delay: 0,
        net_id: 2,
    };
    write_frame(&mut client_a, &item.to_frame()).unwrap();
    let received = read_frame(&mut client_b).unwrap().unwrap();
    assert_eq!(ItemSync::parse(&received).unwrap(), item);

    drop(client_b);
    handle_b.join().unwrap().unwrap();

    let mut client_c = TcpStream::connect(address).unwrap();
    client_c
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_c = server.spawn_one(0.0).unwrap().unwrap();
    let _response_c = client_session(&mut client_c, None);
    let first = read_frame(&mut client_c).unwrap().unwrap();
    assert_eq!(NpcSync::parse(&first).unwrap(), npc);
    let second = read_frame(&mut client_c).unwrap().unwrap();
    assert_eq!(ItemSync::parse(&second).unwrap(), item);

    drop(client_c);
    drop(client_a);
    handle_c.join().unwrap().unwrap();
    handle_a.join().unwrap().unwrap();
}

#[test]
fn server_tick_advances_entities_authoritatively() {
    let mut server = server();
    let address = server.local_addr().unwrap();

    let mut client_a = TcpStream::connect(address).unwrap();
    client_a
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_a = server.spawn_one(0.0).unwrap().unwrap();
    let response_a = client_session(&mut client_a, None);

    let mut client_b = TcpStream::connect(address).unwrap();
    client_b
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_b = server.spawn_one(0.0).unwrap().unwrap();
    let _response_b = client_session(&mut client_b, None);

    {
        let mut sessions = server.sessions().lock().unwrap();
        sessions.set_player(
            response_a.slot,
            PlayerState {
                name: "A".to_owned(),
                x: 500.0,
                y: 500.0,
                life: 100,
            },
        );
    }

    let npc = NpcSync::new(1, 2, 100.0, 100.0).with_life(100);
    write_frame(&mut client_a, &npc.to_frame()).unwrap();
    let _ = read_frame(&mut client_b).unwrap().unwrap();

    let item = ItemSync {
        item_id: 1,
        x: 50.0,
        y: 50.0,
        vx: 10.0,
        vy: 0.0,
        stack: 1,
        prefix: 0,
        no_delay: 0,
        net_id: 2,
    };
    write_frame(&mut client_a, &item.to_frame()).unwrap();
    let _ = read_frame(&mut client_b).unwrap().unwrap();

    assert_eq!(server.tick(0.1).unwrap(), 2);

    let npc_frame = read_frame(&mut client_b).unwrap().unwrap();
    let npc_after = NpcSync::parse(&npc_frame).unwrap();
    assert!(npc_after.x > 100.0);
    assert!(npc_after.y > 100.0);
    let item_frame = read_frame(&mut client_b).unwrap().unwrap();
    let item_after = ItemSync::parse(&item_frame).unwrap();
    assert!(item_after.x > 50.0);
    assert!(item_after.vy > 0.0);

    // The tick broadcasts to every client; drain A before closing so the
    // socket ends with a clean EOF instead of a reset.
    let _ = read_frame(&mut client_a).unwrap().unwrap();
    let _ = read_frame(&mut client_a).unwrap().unwrap();

    drop(client_b);
    drop(client_a);
    handle_b.join().unwrap().unwrap();
    handle_a.join().unwrap().unwrap();
}

#[test]
fn two_clients_reconnect_and_sync_over_tcp() {
    let mut server = server();
    let address = server.local_addr().unwrap();

    let mut client_a = TcpStream::connect(address).unwrap();
    client_a
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_a = server.spawn_one(0.0).unwrap().unwrap();
    let response_a = client_session(&mut client_a, None);
    assert!(!response_a.reconnected);

    let mut client_b = TcpStream::connect(address).unwrap();
    client_b
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_b = server.spawn_one(0.0).unwrap().unwrap();
    let response_b = client_session(&mut client_b, None);
    assert_ne!(response_a.slot, response_b.slot);

    let sync = PlayerSync::new(response_a.slot, 111.0, 222.0);
    write_frame(&mut client_a, &sync.to_frame().unwrap()).unwrap();
    // The server echoes player frames to every client; drain A's copy.
    let _ = read_frame(&mut client_a).unwrap().unwrap();
    drop(client_a);
    handle_a.join().unwrap().unwrap();

    {
        let registry = server.sessions().lock().unwrap();
        let player = registry.player(response_a.slot).unwrap();
        assert_eq!(player.x, 111.0);
        assert_eq!(player.y, 222.0);
    }

    let mut client_c = TcpStream::connect(address).unwrap();
    client_c
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let handle_c = server.spawn_one(1.0).unwrap().unwrap();
    let response_c = client_session(&mut client_c, Some(response_a.token));
    assert_eq!(response_c.slot, response_a.slot);
    assert_eq!(response_c.token, response_a.token);
    assert!(response_c.reconnected);

    // B received A's echoed player frame; C receives it in the snapshot.
    let _ = read_frame(&mut client_b).unwrap().unwrap();
    let _ = read_frame(&mut client_c).unwrap().unwrap();
    drop(client_b);
    drop(client_c);
    handle_b.join().unwrap().unwrap();
    handle_c.join().unwrap().unwrap();
}
