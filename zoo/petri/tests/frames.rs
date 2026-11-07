//! The frame channel (petri-design §6.1) driven by hand: FULL first, DELTA frames, loss,
//! discard and resynchronisation, the buffer bound, and the slot mirror.
use nc_petri::frames::{channel, FrameKind, SlotMirror, StreamState, ENTRY_BYTES};

const SC: u64 = 1024;

fn region_with(vals: &[(u32, u8)]) -> Vec<u8> {
    let mut r = vec![0u8; SC as usize * 64];
    for &(i, v) in vals {
        r[i as usize * 64..i as usize * 64 + 64].fill(v);
    }
    r
}

// @spec NC-ZOO-PETRI-VIEW-005, NC-ZOO-PETRI-VIEW-002
#[test]
fn the_first_frame_is_full_then_deltas_follow_in_tick_order() {
    let (mut p, mut o) = channel(SC, 8);
    assert_eq!(p.state(), StreamState::Resync, "the initial state is RESYNC");
    let r1 = region_with(&[(3, 7)]);
    assert_eq!(p.publish_tick(1, &r1, &[3]), Some(FrameKind::Full));
    assert_eq!(p.state(), StreamState::Streaming);
    let r2 = region_with(&[(3, 7), (9, 1), (2, 4)]);
    assert_eq!(p.publish_tick(2, &r2, &[9, 2]), Some(FrameKind::Delta));
    let mut m = SlotMirror::new(SC);
    let f1 = o.with_next(|f| {
        m.apply(f);
        (f.tick, f.kind, f.bytes.len())
    });
    assert_eq!(f1, Some((1, FrameKind::Full, SC as usize * 64)));
    assert!(!o.awaiting_full());
    assert_eq!(m.bytes, r1);
    let f2 = o.with_next(|f| {
        m.apply(f);
        (f.tick, f.kind, f.entries().map(|(i, s)| (i, s[0])).collect::<Vec<_>>())
    });
    assert_eq!(f2, Some((2, FrameKind::Delta, vec![(9, 1), (2, 4)])));
    assert_eq!(m.bytes, r2);
    assert_eq!(o.with_next(|_| ()), None);
}

// @spec NC-ZOO-PETRI-VIEW-003, NC-ZOO-PETRI-VIEW-004, NC-ZOO-PETRI-VIEW-005
#[test]
fn a_full_queue_loses_the_stream_until_the_observer_discards_and_a_full_frame_resyncs() {
    let (mut p, mut o) = channel(SC, 2);
    let r = region_with(&[(1, 1)]);
    assert_eq!(p.publish_tick(1, &r, &[]), Some(FrameKind::Full));
    assert_eq!(p.publish_tick(2, &r, &[1]), Some(FrameKind::Delta));
    assert_eq!(p.publish_tick(3, &r, &[1]), None, "two frames queued: the third fails");
    assert_eq!(p.state(), StreamState::Lost);
    assert_eq!(p.publish_tick(4, &r, &[1]), None, "nothing is published while LOST");
    // The observer discards both queued frames, then sets RESYNC; it awaits a FULL frame.
    assert_eq!(o.with_next(|_| ()), None);
    assert_eq!(o.state(), StreamState::Resync);
    assert!(o.awaiting_full());
    let r5 = region_with(&[(1, 1), (8, 8)]);
    assert_eq!(p.publish_tick(5, &r5, &[8]), Some(FrameKind::Full), "the FULL frame resynchronises");
    assert_eq!(p.publish_tick(6, &r5, &[8]), Some(FrameKind::Delta));
    let mut m = SlotMirror::new(SC);
    let ticks: Vec<u64> = std::iter::from_fn(|| o.with_next(|f| {
        m.apply(f);
        f.tick
    }))
    .collect();
    assert_eq!(ticks, vec![5, 6]);
    assert_eq!(m.bytes, r5);
}

// @spec NC-ZOO-PETRI-VIEW-003
#[test]
fn a_delta_that_would_exceed_four_slot_counts_of_entries_is_lost() {
    let (mut p, mut o) = channel(SC, 1024);
    let r = region_with(&[]);
    let all: Vec<u32> = (0..SC as u32).collect();
    p.publish_tick(1, &r, &[]);
    for t in 2..=5 {
        assert_eq!(p.publish_tick(t, &r, &all), Some(FrameKind::Delta), "tick {t}");
    }
    assert_eq!(p.publish_tick(6, &r, &[0]), None, "4 × slot_count entries are queued");
    assert_eq!(p.state(), StreamState::Lost);
    let _ = o.with_next(|_| ());
    assert_eq!(o.state(), StreamState::Resync);
}

// @spec NC-ZOO-PETRI-VIEW-002
#[test]
fn returned_buffers_are_reused_so_steady_deltas_allocate_no_new_buffer() {
    let (mut p, mut o) = channel(SC, 4);
    let r = region_with(&[]);
    p.publish_tick(1, &r, &[]);
    o.with_next(|_| ());
    let idx: Vec<u32> = (0..10).collect();
    let mut ptrs = std::collections::BTreeSet::new();
    for t in 2..50 {
        assert_eq!(p.publish_tick(t, &r, &idx), Some(FrameKind::Delta));
        o.with_next(|f| {
            assert_eq!(f.bytes.len(), 10 * ENTRY_BYTES);
            ptrs.insert(f.bytes.as_ptr() as usize);
        });
    }
    assert!(ptrs.len() <= 4, "the handler recycles its --frame-queue pooled buffers ({} distinct)", ptrs.len());
}

// @spec NC-ZOO-PETRI-VIEW-023, NC-ZOO-PETRI-VIEW-003
#[test]
fn the_pool_stays_within_frame_queue_buffers_and_four_slot_counts_of_capacity() {
    let q = 8; // base capacity 4 × 1024 / 8 = 512 entries
    let (mut p, mut o) = channel(SC, q);
    let r = region_with(&[]);
    assert_eq!(p.pooled(), q, "--frame-queue buffers allocated at construction");
    assert!(o.pool_entries() <= 4 * SC as usize);
    p.publish_tick(1, &r, &[]);
    o.with_next(|_| ());
    // Long deltas grow buffers past the base capacity; the observer trims the pool back.
    let all: Vec<u32> = (0..SC as u32).collect();
    for t in 2..40 {
        let n = if t % 2 == 0 { SC as usize } else { 3 };
        assert_eq!(p.publish_tick(t, &r, &all[..n]), Some(FrameKind::Delta), "tick {t}");
        o.with_next(|_| ());
        assert!(o.pool_entries() <= 4 * SC as usize, "tick {t}: a grown buffer is trimmed on return ({})", o.pool_entries());
    }
    // Every buffer back home: exactly --frame-queue of them, within the bound.
    p.publish_tick(40, &r, &[]);
    o.with_next(|_| ());
    let _ = p.publish_tick(41, &r, &[]);
    o.with_next(|_| ());
    assert!(o.pool_entries() <= 4 * SC as usize, "{}", o.pool_entries());
    // With every pooled buffer queued, a DELTA fails: no pooled buffer.
    let (mut p, _o) = channel(SC, 2);
    p.publish_tick(1, &r, &[]);
    assert_eq!(p.publish_tick(2, &r, &[0]), Some(FrameKind::Delta));
    assert_eq!(p.publish_tick(3, &r, &[0]), None, "the queue holds 2 frames");
}
