//! Server message dispatch by frame id.

use terraria_net::client::ServerMessage;
use terraria_net::inventory_sync::{InventoryItem, InventorySync};
use terraria_net::player_sync::PlayerSync;

#[test]
fn a_player_frame_dispatches_as_player() {
    let frame = PlayerSync::new(1, 10.0, 20.0).to_frame().unwrap();
    assert!(matches!(
        ServerMessage::parse(frame),
        Ok(ServerMessage::Player(_))
    ));
}

#[test]
fn an_inventory_frame_dispatches_as_inventory() {
    let inventory = InventorySync {
        slot: 0,
        sequence: 0,
        selected: 0,
        items: vec![InventoryItem::EMPTY],
    };
    let frame = inventory.to_frame().unwrap();
    assert!(matches!(
        ServerMessage::parse(frame),
        Ok(ServerMessage::Inventory(_))
    ));
}

#[test]
fn unknown_frames_are_kept_as_other() {
    let original = terraria_net::Frame::new(200, vec![1, 2, 3]);
    match ServerMessage::parse(original.clone()) {
        Ok(ServerMessage::Other(frame)) => assert_eq!(frame, original),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_time_frame_dispatches_as_time() {
    let frame = terraria_net::time_sync::TimeSync {
        time: 10.0,
        rain: 0.0,
        wind: 0.0,
    }
    .to_frame();
    assert!(matches!(
        ServerMessage::parse(frame),
        Ok(ServerMessage::Time(_))
    ));
}
