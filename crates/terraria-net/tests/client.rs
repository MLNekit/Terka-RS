//! In-process TCP: `NetClient` against `SessionServer`.

use std::thread;
use std::time::{Duration, Instant};

use terraria_net::client::{NetClient, ServerMessage};
use terraria_net::npc_sync::NpcSync;
use terraria_net::player_sync::PlayerSync;
use terraria_net::server::{ServerConfig, SessionServer};
use terraria_net::session::SessionRegistry;

const RELEASE: i32 = 329;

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
        RELEASE,
    )
    .unwrap()
}

fn wait_for_player(server: &SessionServer, slot: u8, x: f32, y: f32) {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let position = server
            .sessions()
            .lock()
            .unwrap()
            .player(slot)
            .map(|player| (player.x, player.y));
        if position == Some((x, y)) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "player state not applied: {position:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn client_receives_the_snapshot_and_sends_player_state() {
    let mut server = server();
    server
        .broadcast_npc(&NpcSync::new(0, 2, 100.0, 200.0))
        .unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let mut client = client.join().unwrap();
    assert_eq!(client.slot(), 0);

    let message = client.recv().unwrap().expect("snapshot NPC");
    match message {
        ServerMessage::Npc(npc) => {
            assert_eq!(npc.npc_id, 0);
            assert_eq!(npc.net_id, 2);
            assert_eq!((npc.x, npc.y), (100.0, 200.0));
        }
        other => panic!("unexpected {other:?}"),
    }

    client.send_player(&PlayerSync::new(0, 42.0, 84.0)).unwrap();
    wait_for_player(&server, 0, 42.0, 84.0);
    let echo = client.recv().unwrap().expect("echoed player frame");
    assert!(matches!(echo, ServerMessage::Player(sync) if (sync.x, sync.y) == (42.0, 84.0)));
    drop(client);
    handle.join().unwrap().unwrap();
}

#[test]
fn split_client_receives_over_the_channel() {
    let mut server = server();
    server
        .broadcast_npc(&NpcSync::new(0, 3, 10.0, 20.0))
        .unwrap();
    let address = server.local_addr().unwrap().to_string();
    let client = thread::spawn(move || NetClient::connect(&address, RELEASE).unwrap());
    let handle = server.spawn_one(0.0).unwrap().unwrap();
    let client = client.join().unwrap();
    let (mut sender, receiver) = client.into_split().unwrap();
    assert_eq!(sender.slot(), 0);

    let message = receiver.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(matches!(message, ServerMessage::Npc(_)));
    sender.send_player(&PlayerSync::new(0, 1.0, 2.0)).unwrap();
    wait_for_player(&server, 0, 1.0, 2.0);
    let echo = receiver.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(matches!(echo, ServerMessage::Player(_)));
    sender.shutdown().unwrap();
    handle.join().unwrap().unwrap();
}
