// lane: run-assemble
//! Tests of `RUN_TAG` from a stream identity. What needs a manifest is in `tests/run-assemble.rs`.

use super::tag_of_identity;

// @spec NC-GYM-CARD-ENGINE-RUN-005
#[test]
fn the_run_tag_is_the_first_eight_bytes_of_the_identity_read_little_endian() {
    let mut identity = [0xEE; 32];
    identity[..8].copy_from_slice(&[0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08]);
    assert_eq!(tag_of_identity(&identity), 0x0807_0605_0403_0201);
    // One byte that is not 0 is enough, wherever it is among the eight.
    for i in 0..8 {
        let mut identity = [0; 32];
        identity[i] = 0x80;
        assert_eq!(tag_of_identity(&identity), 0x80 << (8 * i), "byte {i}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-006
#[test]
fn an_identity_whose_first_eight_bytes_are_zero_gives_the_run_tag_one() {
    let mut identity = [0xFF; 32];
    identity[..8].fill(0);
    assert_eq!(tag_of_identity(&identity), 1);
    assert_eq!(tag_of_identity(&[0; 32]), 1);
}
