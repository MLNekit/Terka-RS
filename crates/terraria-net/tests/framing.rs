//! Frame round-trip and malformed-input tests.

use std::io::Cursor;

use terraria_net::frame::{Frame, read_frame, write_frame};

#[test]
fn frame_roundtrips() {
    let frame = Frame::new(1, b"hello".to_vec());
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &frame).unwrap();
    assert_eq!(&bytes[..2], &[8, 0]); // whole frame length
    assert_eq!(bytes[2], 1);
    let mut cursor = Cursor::new(bytes);
    assert_eq!(read_frame(&mut cursor).unwrap(), Some(frame));
    assert_eq!(read_frame(&mut cursor).unwrap(), None);
}

#[test]
fn two_frames_decode_in_sequence() {
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &Frame::new(1, vec![1, 2])).unwrap();
    write_frame(&mut bytes, &Frame::new(2, vec![3])).unwrap();
    let mut cursor = Cursor::new(bytes);
    assert_eq!(read_frame(&mut cursor).unwrap().unwrap().id, 1);
    assert_eq!(read_frame(&mut cursor).unwrap().unwrap().id, 2);
    assert!(read_frame(&mut cursor).unwrap().is_none());
}

#[test]
fn short_length_is_rejected() {
    for length in [0u16, 1, 2] {
        let bytes = length.to_le_bytes();
        let err = read_frame(&mut Cursor::new(bytes)).unwrap_err();
        assert!(matches!(err, terraria_net::frame::FrameError::TooShort(_)));
    }
}

#[test]
fn truncated_payload_is_rejected() {
    let bytes = [5u8, 0, 1, 9]; // declares 2 payload bytes, has 1
    let err = read_frame(&mut Cursor::new(bytes)).unwrap_err();
    assert!(matches!(err, terraria_net::frame::FrameError::Io(_)));
}

#[test]
fn oversized_write_is_rejected() {
    let frame = Frame::new(1, vec![0; usize::from(u16::MAX)]);
    let err = write_frame(&mut Vec::new(), &frame).unwrap_err();
    assert!(matches!(err, terraria_net::frame::FrameError::TooLong(_)));
}

#[test]
fn mutated_frames_do_not_panic() {
    let mut original = Vec::new();
    write_frame(&mut original, &Frame::new(7, b"abcdef".to_vec())).unwrap();
    let mut seed = 0x9e37_79b9u32;
    for _ in 0..500 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let index = seed as usize % original.len();
        let mut bytes = original.clone();
        bytes[index] ^= (seed >> 8) as u8;
        let _ = read_frame(&mut Cursor::new(bytes));
    }
}

#[test]
fn every_truncation_of_a_valid_frame_fails_cleanly() {
    let frame = Frame::new(7, b"abcdef".to_vec());
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &frame).unwrap();
    for cut in 0..bytes.len() {
        let result = read_frame(&mut Cursor::new(&bytes[..cut]));
        if cut == 0 {
            assert!(result.unwrap().is_none());
        } else {
            assert!(result.is_err(), "cut {cut} unexpectedly succeeded");
        }
    }
}
