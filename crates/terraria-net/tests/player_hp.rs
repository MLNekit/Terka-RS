//! Player HP codec tests.

use terraria_net::Frame;
use terraria_net::player_hp::PlayerHp;

#[test]
fn roundtrips() {
    let hp = PlayerHp {
        slot: 2,
        hp: 85,
        max_hp: 100,
    };
    assert_eq!(PlayerHp::parse(&hp.to_frame()).unwrap(), hp);
}

#[test]
fn wrong_id_is_rejected() {
    assert!(PlayerHp::parse(&Frame::new(13, vec![])).is_err());
}

#[test]
fn truncated_payload_is_rejected() {
    assert!(PlayerHp::parse(&Frame::new(16, vec![0, 0])).is_err());
}
