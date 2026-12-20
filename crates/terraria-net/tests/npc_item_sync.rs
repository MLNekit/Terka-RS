//! NPC and item sync codecs plus a TCP round-trip.

use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use terraria_net::frame::{read_frame, write_frame};
use terraria_net::item_sync::ItemSync;
use terraria_net::npc_sync::NpcSync;

fn npc() -> NpcSync {
    let mut npc = NpcSync::new(5, 7, 100.0, 200.0).with_life(80);
    npc.flags1 = 0b0000_1100; // AI[0] and AI[1]
    npc.flags2 = 0b0000_0101; // stats scaled + strength
    npc.ai = vec![1.0, 2.0];
    npc.player_count = Some(2);
    npc.strength = Some(1.5);
    npc
}

fn item() -> ItemSync {
    ItemSync {
        item_id: 3,
        x: 10.0,
        y: 20.0,
        vx: 1.0,
        vy: -2.0,
        stack: 7,
        prefix: 2,
        no_delay: 0,
        net_id: 23,
    }
}

#[test]
fn npc_sync_roundtrips() {
    let npc = npc();
    let frame = npc.to_frame();
    let parsed = NpcSync::parse(&frame).unwrap();
    assert_eq!(parsed.ai, npc.ai);
    assert_eq!(parsed.player_count, npc.player_count);
    assert_eq!(parsed.strength, npc.strength);
    assert_eq!(parsed.life, npc.life);
    assert_eq!(parsed.flags1, npc.flags1);
    assert_eq!(parsed.flags2, npc.flags2);
}

#[test]
fn item_sync_roundtrips() {
    let item = item();
    let frame = item.to_frame();
    assert_eq!(ItemSync::parse(&frame).unwrap(), item);
}

#[test]
fn truncated_npc_sync_is_rejected() {
    let mut frame = npc().to_frame();
    frame.payload.truncate(8);
    assert!(NpcSync::parse(&frame).is_err());
}

#[test]
fn invalid_npc_life_width_is_rejected() {
    let mut frame = NpcSync::new(1, 2, 0.0, 0.0).to_frame();
    frame.payload[20] &= !0x80; // clear life-max flag
    frame.payload.push(3); // life width 3
    assert!(NpcSync::parse(&frame).is_err());
}

#[test]
fn truncated_item_sync_is_rejected() {
    let mut frame = item().to_frame();
    frame.payload.truncate(5);
    assert!(ItemSync::parse(&frame).is_err());
}

#[test]
fn wrong_ids_are_rejected() {
    assert!(NpcSync::parse(&item().to_frame()).is_err());
    assert!(ItemSync::parse(&npc().to_frame()).is_err());
}

#[test]
fn npc_and_item_sync_over_tcp() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let expected_npc = npc();
    let expected_item = item();
    let server_npc = expected_npc.clone();
    let server_item = expected_item;
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let npc_frame = read_frame(&mut stream).unwrap().unwrap();
        let item_frame = read_frame(&mut stream).unwrap().unwrap();
        assert_eq!(NpcSync::parse(&npc_frame).unwrap(), server_npc);
        assert_eq!(ItemSync::parse(&item_frame).unwrap(), server_item);
    });
    let mut client = TcpStream::connect(address).unwrap();
    write_frame(&mut client, &expected_npc.to_frame()).unwrap();
    write_frame(&mut client, &expected_item.to_frame()).unwrap();
    handle.join().unwrap();
}
