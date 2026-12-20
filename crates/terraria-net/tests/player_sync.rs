//! Player sync codec tests.

use terraria_net::Frame;
use terraria_net::player_sync::{PlayerSync, PlayerSyncError, sequence, with_sequence};

#[test]
fn sequence_extension_roundtrips() {
    let sync = with_sequence(PlayerSync::new(1, 2.0, 3.0), 77);
    let frame = sync.to_frame().unwrap();
    let parsed = PlayerSync::parse(&frame).unwrap();
    assert_eq!(sequence(&parsed), Some(77));
    assert_eq!(sequence(&PlayerSync::new(1, 2.0, 3.0)), None);
}

#[test]
fn sync_without_velocity_roundtrips() {
    let sync = PlayerSync::new(3, 10.5, 20.25);
    let frame = sync.to_frame().unwrap();
    assert_eq!(PlayerSync::parse(&frame).unwrap(), sync);
}

#[test]
fn sync_with_velocity_roundtrips() {
    let sync = PlayerSync::new(1, 5.0, 6.0).with_velocity(7.0, -8.0);
    let frame = sync.to_frame().unwrap();
    let parsed = PlayerSync::parse(&frame).unwrap();
    assert_eq!(parsed.velocity, Some((7.0, -8.0)));
    assert_eq!(parsed, sync);
}

#[test]
fn wrong_message_id_is_rejected() {
    assert!(matches!(
        PlayerSync::parse(&Frame::new(12, vec![])),
        Err(PlayerSyncError::UnexpectedMessage(12))
    ));
}

#[test]
fn truncated_payload_is_rejected() {
    let frame = Frame::new(13, vec![0, 0, 0]);
    assert!(PlayerSync::parse(&frame).is_err());
}

#[test]
fn velocity_flag_requires_velocity_on_write() {
    let mut sync = PlayerSync::new(0, 0.0, 0.0);
    sync.pulley = 4;
    assert!(matches!(
        sync.to_frame(),
        Err(PlayerSyncError::MissingVelocity)
    ));
}
