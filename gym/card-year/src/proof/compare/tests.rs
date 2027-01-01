// lane: proof-compare
use super::fakes::*;
use super::*;
use crate::proof::args::EpochSelection::{All, Ids, Last};
use crate::proof::compare_cmd::command_end;
use crate::proof::epochs::{EpochLine, Mark};
use crate::proof::image::Image;
use crate::proof::Suite;
use crate::wire::{fields, reserved, SlotKind};
use std::collections::BTreeSet;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

fn compare(run: &mut FakeRun, epochs: EpochSelection) -> Comparison {
    compare_core(&mut FakeModel::new(), &Plan, run, &epochs).expect("a comparison")
}

fn describe(record: &[u8; 128]) -> String {
    format!("status {:02x} amount {}", record[22], i64::from_le_bytes(record[24..32].try_into().unwrap()))
}

fn text(c: &Comparison, run: &FakeRun) -> String {
    c.render_with(run, &describe).expect("a report")
}

fn sink_difference(c: &Comparison) -> (SinkName, u64, &[u8], Option<[u8; 128]>, Option<u64>) {
    match &c.difference {
        Some(Difference::Sink { sink, index, engine, oracle, position }) => (*sink, *index, engine, oracle.as_deref().copied(), *position),
        other => panic!("a sink difference expected, not {other:?}"),
    }
}

fn slot_of(c: &Comparison) -> (u64, u32) {
    match &c.difference {
        Some(Difference::Slot { epoch_id, slot, .. }) => (*epoch_id, *slot),
        other => panic!("a slot difference expected, not {other:?}"),
    }
}

// ---- which epochs ----

// @spec NC-GYM-CARD-PROOF-221, NC-GYM-CARD-PROOF-219
#[test]
fn all_compares_every_barrier_in_ascending_order_and_equal_outputs_pass() {
    let mut run = FakeRun::of(&stream());
    let c = compare(&mut run, All);
    assert_eq!(c, Comparison { compared: vec![1, 3, 7], not_committed: vec![], sinks_whole: Some(true), ..Comparison::default() });
    assert_eq!(run.asked, [1, 3, 7]);
    assert!(c.passed());
}

// @spec NC-GYM-CARD-PROOF-220
#[test]
fn last_compares_the_last_entry_of_the_barrier_list_and_no_other() {
    let mut run = FakeRun::of(&stream());
    run.slot(1, 1)[0] ^= 1;
    let c = compare(&mut run, Last);
    assert_eq!((c.compared.as_slice(), run.asked.as_slice()), (&[7][..], &[7][..]));
    assert!(c.passed(), "epoch 1 was not asked for: {c:?}");
}

// @spec NC-GYM-CARD-PROOF-472
#[test]
fn a_list_compares_its_epochs_once_each_in_ascending_order() {
    for (list, expected) in [(vec![3], vec![3]), (vec![7, 1, 1], vec![1, 7])] {
        let mut run = FakeRun::of(&stream());
        let c = compare(&mut run, Ids(list));
        assert_eq!(c.compared, expected);
        assert_eq!(run.asked, expected);
        assert!(c.passed());
    }
}

// @spec NC-GYM-CARD-PROOF-473
#[test]
fn an_epoch_id_that_is_no_barrier_is_a_usage_error_even_when_another_epoch_differs() {
    // 2 is the id of a CHECKPOINT the model rejects.
    for unknown in [0, 2, 99] {
        let mut run = FakeRun::of(&stream());
        run.slot(1, 1)[0] ^= 1;
        let e = compare_core(&mut FakeModel::new(), &Plan, &mut run, &Ids(vec![1, unknown])).unwrap_err();
        assert_eq!(e.exit, 64);
        assert!(e.message.contains(&unknown.to_string()), "{e}");
    }
}

// @spec NC-GYM-CARD-PROOF-471, NC-GYM-CARD-PROOF-562
#[test]
fn an_epoch_the_run_did_not_commit_is_named_and_the_others_are_still_compared() {
    let mut run = FakeRun::of(&stream());
    run.uncommit(7);
    let c = compare(&mut run, All);
    assert_eq!((c.compared.as_slice(), c.not_committed.as_slice()), (&[1, 3][..], &[7][..]));
    assert_eq!((c.sinks_whole, &c.difference), (Some(false), &None));
    assert!(!c.passed());
    assert!(text(&c, &run).lines().any(|l| l.contains("epoch 7") && l.contains("not committed")), "{}", text(&c, &run));

    let c = compare(&mut run, Last);
    assert_eq!((c.compared.as_slice(), c.not_committed.as_slice()), (&[][..], &[7][..]));
    assert_eq!((c.sinks_whole, &c.difference), (Some(false), &None));
    assert!(!c.passed());

    // An epoch missing in the middle leaves the end of the run as it was.
    let mut run = FakeRun::of(&stream());
    run.uncommit(3);
    let c = compare(&mut run, All);
    assert_eq!((c.compared.as_slice(), c.not_committed.as_slice()), (&[1, 7][..], &[3][..]));
    assert_eq!((c.sinks_whole, &c.difference), (Some(true), &None));
    assert!(!c.passed());
}

// @spec NC-GYM-CARD-PROOF-471, NC-GYM-CARD-PROOF-474, NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-562
#[test]
fn a_damaged_sink_is_found_although_a_requested_epoch_was_not_committed() {
    for (name, _) in POSITIONS {
        for epochs in [All, Last] {
            let mut run = FakeRun::of(&stream());
            run.uncommit(7);
            sink(&mut run, name)[50] ^= 1;
            let c = compare(&mut run, epochs);
            assert_eq!((sink_difference(&c).0, sink_difference(&c).1, c.not_committed.as_slice()), (name, 0, &[7][..]));
            assert!(!command_end(&c).failed.is_empty());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-471
#[test]
fn a_run_that_committed_nothing_has_every_barrier_named_and_does_not_pass() {
    for epochs in [All, Last, Ids(vec![1, 3, 7])] {
        let mut run = FakeRun::of(&stream());
        for id in [1, 3, 7] {
            run.uncommit(id);
        }
        let c = compare(&mut run, epochs.clone());
        assert_eq!(c.not_committed, if epochs == Last { vec![7] } else { vec![1, 3, 7] });
        assert_eq!((c.compared.len(), &c.difference), (0, &None));
        let end = command_end(&c);
        assert!(end.failed.is_empty() && !end.unavailable.is_empty() && !c.passed());
    }
}

// @spec NC-GYM-CARD-PROOF-561
#[test]
fn an_epoch_that_was_not_committed_is_named_also_when_a_later_epoch_or_a_sink_differs() {
    for in_sink in [false, true] {
        for epochs in [All, Ids(vec![1, 3, 7])] {
            let mut run = FakeRun::of(&stream());
            run.uncommit(3);
            if in_sink {
                run.egress[50] ^= 1;
            } else {
                run.slot(7, 2)[8] ^= 1;
            }
            let c = compare(&mut run, epochs);
            assert!(c.difference.is_some());
            assert!(text(&c, &run).lines().any(|l| l.contains("epoch 3") && l.contains("not committed")), "{}", text(&c, &run));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-561
#[test]
fn an_epoch_that_was_not_committed_is_named_also_when_an_earlier_epoch_differs() {
    for epochs in [All, Ids(vec![1, 3, 7])] {
        let mut run = FakeRun::of(&stream());
        run.uncommit(7);
        run.slot(3, 2)[8] ^= 1;
        let c = compare(&mut run, epochs);
        assert_eq!(slot_of(&c), (3, 2));
        assert!(text(&c, &run).lines().any(|l| l.contains("epoch 7") && l.contains("not committed")), "{}", text(&c, &run));
    }
}

// @spec NC-GYM-CARD-PROOF-471, NC-GYM-CARD-PROOF-224
#[test]
fn a_difference_is_found_although_another_requested_epoch_was_not_committed() {
    let mut run = FakeRun::of(&stream());
    run.uncommit(7);
    run.slot(3, 2)[8] ^= 1;
    let c = compare(&mut run, All);
    assert_eq!(slot_of(&c), (3, 2));
}

// ---- slots ----

// @spec NC-GYM-CARD-PROOF-218, NC-GYM-CARD-PROOF-226, NC-GYM-CARD-PROOF-230
#[test]
fn a_change_of_any_one_byte_of_any_slot_kind_is_reported_at_its_slot_and_field() {
    for (slot, expected_id) in [
        (0, SlotId::World),
        (2, SlotId::Auth { account: 1 }),
        (3, SlotId::Ledger { account: 0 }),
        (6, SlotId::Statement { account: 1, cycle: 0 }),
        (14, SlotId::Approval { account: 1, request: 3 }),
    ] {
        for byte in 0..64 {
            let mut run = FakeRun::of(&stream());
            run.slot(3, slot)[byte] ^= 0x10;
            let c = compare(&mut run, All);
            let Some(Difference::Slot { epoch_id, position, slot: found, id, field, bytes, engine, oracle, slots, .. }) = c.difference else {
                panic!("slot {slot} byte {byte}: {c:?}")
            };
            assert_eq!((epoch_id, position, found, id, slots), (3, 11, slot, expected_id, vec![slot]), "byte {byte}");
            assert_ne!(engine, oracle, "slot {slot} byte {byte}");
            let kind: SlotKind = expected_id.kind();
            match fields(kind, 1).iter().find(|f| f.range().contains(&byte)) {
                Some(f) => assert_eq!((field, bytes), (f.name, (f.offset, f.offset + f.width))),
                None => {
                    assert!(reserved(kind, 1).iter().any(|r| r.contains(&byte)));
                    assert_eq!((field, bytes), ("reserved", (byte, byte + 1)));
                    assert_eq!((engine, oracle), (0x10, 0));
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-226
#[test]
fn both_values_of_the_first_differing_field_are_read_with_the_sign_and_width_of_the_field() {
    let mut run = FakeRun::of(&stream());
    // AUTH.open_to_buy is an i64, and the fake rules leave it at −50.
    run.slot(3, 2)[8..16].copy_from_slice(&(-4_500i64).to_le_bytes());
    // A later field of the same slot differs too, and is not the first.
    run.slot(3, 2)[24] = 9;
    let c = compare(&mut run, All);
    let Some(Difference::Slot { field, bytes, engine, oracle, .. }) = c.difference else { panic!("{c:?}") };
    assert_eq!((field, bytes, engine, oracle), ("open_to_buy", (8, 16), -4_500, -50));

    let mut run = FakeRun::of(&stream());
    // APPROVAL.request_amount is a u32, 100 by the fake rules.
    run.slot(3, 7)[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    let c = compare(&mut run, All);
    let Some(Difference::Slot { field, bytes, engine, oracle, .. }) = c.difference else { panic!("{c:?}") };
    assert_eq!((field, bytes, engine, oracle), ("request_amount", (4, 8), u32::MAX as i128, 100));
}

// @spec NC-GYM-CARD-PROOF-226, NC-GYM-CARD-PROOF-565
#[test]
fn a_reserved_byte_before_a_differing_field_is_the_one_reported_and_only_the_first() {
    for later in [7, 8] {
        let mut run = FakeRun::of(&stream());
        run.slot(3, 1)[6] = 5;
        run.slot(3, 1)[later] ^= 0x40;
        let c = compare(&mut run, All);
        let Some(Difference::Slot { field, bytes, engine, oracle, .. }) = c.difference else { panic!("{c:?}") };
        assert_eq!((field, bytes, engine, oracle), ("reserved", (6, 7), 5, 0));
    }
}

// @spec NC-GYM-CARD-PROOF-227
#[test]
fn every_slot_that_differs_at_the_epoch_is_counted_and_the_lowest_is_reported() {
    let mut run = FakeRun::of(&stream());
    for slot in [14, 3, 9] {
        run.slot(3, slot)[63] = 1;
    }
    let c = compare(&mut run, All);
    let Some(Difference::Slot { slot, slots, .. }) = &c.difference else { panic!("{c:?}") };
    assert_eq!((*slot, slots.as_slice()), (3, &[3, 9, 14][..]));
    assert!(text(&c, &run).contains("slots differing at this epoch: 3   (3, 9, 14)"), "{}", text(&c, &run));
}

// @spec NC-GYM-CARD-PROOF-228, NC-GYM-CARD-PROOF-566
#[test]
fn the_last_eight_records_addressed_to_the_slot_before_the_checkpoint_are_named_in_ingress_order() {
    let mut stream = vec![];
    for i in 0..11 {
        stream.push(data(RECORDED, 8, i));
        stream.push(data(RECORDED, 9, i));
    }
    // A dead letter is an ingress record addressed to its slot like any other.
    stream.push(data(MALFORMED, 8, 0));
    stream.push(checkpoint(1));
    stream.push(data(RECORDED, 8, 1));
    stream.push(checkpoint(2));
    let mut run = FakeRun::of(&stream);
    run.slot(1, 8)[63] = 1;
    let c = compare(&mut run, All);
    let Some(Difference::Slot { addressed, .. }) = &c.difference else { panic!("{c:?}") };
    assert_eq!(addressed, &[8, 10, 12, 14, 16, 18, 20, 22]);
}

// @spec NC-GYM-CARD-PROOF-228, NC-GYM-CARD-PROOF-566
#[test]
fn control_records_are_not_addressed_to_slot_0_although_their_domain_id_is_0() {
    let mut run = FakeRun::of(&stream());
    run.slot(7, 0)[28] = 1;
    let c = compare(&mut run, All);
    let Some(Difference::Slot { slot, field, addressed, .. }) = &c.difference else { panic!("{c:?}") };
    assert_eq!((*slot, *field, addressed.as_slice()), (0, "recon_breaks", &[][..]));
}

// @spec NC-GYM-CARD-PROOF-228, NC-GYM-CARD-PROOF-566
#[test]
fn a_dead_lettered_control_record_counts_for_the_slot_its_domain_id_names() {
    let mut astray = tick(5);
    astray[16] = 1;
    let mut run = FakeRun::of(&[data(OPEN, 1, 5), astray, data(MALFORMED, 0, 1), checkpoint(1)]);
    for (slot, expected) in [(1, [0, 1].as_slice()), (0, &[2])] {
        run.slot(1, slot)[63] ^= 1;
        let c = compare(&mut run, All);
        let Some(Difference::Slot { slot: found, addressed, .. }) = &c.difference else { panic!("{c:?}") };
        assert_eq!((*found, addressed.as_slice()), (slot, expected));
    }
}

// @spec NC-GYM-CARD-PROOF-226
#[test]
fn a_tick_the_oracle_ignored_for_its_time_is_not_the_last_effective_one() {
    let mut run = FakeRun::of(&[tick(5), tick(LATEST + 1), checkpoint(1)]);
    run.slot(1, 1)[0] ^= 1;
    let c = compare(&mut run, All);
    assert!(matches!(c.difference, Some(Difference::Slot { last_tick: Some(0), .. })), "{c:?}");
}

// @spec NC-GYM-CARD-PROOF-226
#[test]
fn the_last_effective_tick_is_neither_an_ignored_one_nor_one_after_the_barrier() {
    // Epoch 3 is preceded by the ticks at 8 and 10, which change nothing, and by the effective one at 9.
    for (epoch, expected) in [(1, 3), (3, 9), (7, 16)] {
        let mut run = FakeRun::of(&stream());
        run.slot(epoch, 5)[0] ^= 1;
        let c = compare(&mut run, All);
        let Some(Difference::Slot { epoch_id, last_tick, .. }) = c.difference else { panic!("{c:?}") };
        assert_eq!((epoch_id, last_tick), (epoch, Some(expected)));
    }
    let mut run = FakeRun::of(&[data(OPEN, 1, 5), checkpoint(1), tick(5), checkpoint(2)]);
    run.slot(1, 1)[0] ^= 1;
    let c = compare(&mut run, All);
    assert!(matches!(c.difference, Some(Difference::Slot { last_tick: None, .. })), "{c:?}");
}

// @spec NC-GYM-CARD-PROOF-225
#[test]
fn after_a_difference_no_later_epoch_and_no_sink_is_compared() {
    let mut run = FakeRun::of(&stream());
    run.slot(3, 4)[0] ^= 1;
    run.slot(7, 1)[0] ^= 1;
    run.egress[0] ^= 1;
    let c = compare(&mut run, All);
    assert_eq!(slot_of(&c), (3, 4));
    assert_eq!(run.asked, [1, 3]);
    assert_eq!((c.compared.as_slice(), c.sinks_whole), (&[1, 3][..], None));
    assert!(!c.passed());
}

// ---- images ----

// @spec NC-GYM-CARD-PROOF-223
#[test]
fn a_state_root_that_is_not_the_one_of_the_epoch_line_is_a_difference() {
    let mut run = FakeRun::of(&stream());
    run.epochs.epochs[1].state_root[31] ^= 1;
    let c = compare(&mut run, All);
    assert_eq!(c.difference, Some(Difference::StateRoot { epoch_id: 3 }));
    assert!(!c.passed());
    let t = text(&c, &run);
    assert!(t.contains("epoch 3") && t.contains("state_root"), "{t}");
}

// @spec NC-GYM-CARD-PROOF-218, NC-GYM-CARD-PROOF-223
#[test]
fn slots_are_compared_before_the_state_root() {
    let mut run = FakeRun::of(&stream());
    run.epochs.epochs[1].state_root[31] ^= 1;
    run.slot(3, 4)[0] ^= 1;
    assert_eq!(slot_of(&compare(&mut run, All)), (3, 4));
}

// @spec NC-GYM-CARD-PROOF-476
#[test]
fn a_file_that_is_no_valid_image_of_its_epoch_is_a_difference_that_names_it() {
    let mut run = FakeRun::of(&stream());
    run.images.insert(3, Err("images/epoch-3.img: Magic".into()));
    let c = compare(&mut run, All);
    assert_eq!(c.difference, Some(Difference::BadImage { epoch_id: 3, detail: "images/epoch-3.img: Magic".into() }));
    let t = text(&c, &run);
    assert!(t.contains("epoch 3") && t.contains("images/epoch-3.img: Magic"), "{t}");
}

// @spec NC-GYM-CARD-PROOF-218, NC-GYM-CARD-PROOF-536
#[test]
fn an_image_with_another_slot_count_or_profile_is_refused_and_is_no_difference() {
    let refused = |change: &dyn Fn(&mut Image)| {
        let mut run = FakeRun::of(&stream());
        change(run.images.get_mut(&3).unwrap().as_mut().ok().unwrap());
        let e = compare_core(&mut FakeModel::new(), &Plan, &mut run, &All).unwrap_err();
        assert_eq!((e.exit, e.code), (65, Some("CARD-E-IMAGE-FOREIGN")), "{e}");
    };
    for slots in [SLOTS - 1, SLOTS + 1] {
        refused(&|image| {
            image.header.slot_count = slots as u64;
            image.slots.resize(slots as usize * 64, 0);
        });
        refused(&|image| image.slots.resize(slots as usize * 64, 0));
    }
    refused(&|image| image.header.profile_id += 1);
}

// @spec NC-GYM-CARD-PROOF-476
#[test]
fn an_image_of_another_epoch_is_a_difference() {
    let mut run = FakeRun::of(&stream());
    let other = run.images[&1].clone();
    run.images.insert(3, other);
    let c = compare(&mut run, All);
    assert!(matches!(c.difference, Some(Difference::BadImage { epoch_id: 3, .. })), "{c:?}");
}

// @spec NC-GYM-CARD-PROOF-737
#[test]
fn an_epoch_whose_image_could_not_be_read_is_not_listed_as_compared() {
    let mut run = FakeRun::of(&stream());
    run.images.insert(3, Err("images/epoch-3.img: Magic".into()));
    let c = compare(&mut run, All);
    assert_eq!(c.compared, [1]);
    assert!(text(&c, &run).contains("epochs compared: 1   (1)\n"), "{}", text(&c, &run));
    let mut run = FakeRun::of(&stream());
    run.images.insert(7, Err("sp.a".into()));
    let c = compare(&mut run, Last);
    assert_eq!(c.compared, [0u64; 0]);
    assert!(!command_end(&c).failed.is_empty());
}

// ---- the header ----

// @spec NC-GYM-CARD-PROOF-735
#[test]
fn a_header_that_is_not_the_one_of_the_epoch_line_is_a_difference_that_names_the_field() {
    let changes: [(&str, (usize, usize), fn(&mut nanocrick::SavepointHeader)); 6] = [
        ("ingress_record_offset", (40, 48), |h| h.ingress_record_offset += 1),
        ("egress_record_offset", (48, 56), |h| h.egress_record_offset += 1),
        ("dlq_record_offset", (56, 64), |h| h.dlq_record_offset += 1),
        ("barrier_timestamp_ns", (96, 104), |h| h.barrier_timestamp_ns = 0),
        ("slab_write_offset", (104, 112), |h| h.slab_write_offset = 5),
        ("header_crc32", (124, 128), |h| h.header_crc32 ^= 1 << 31),
    ];
    for (field, bytes, change) in changes {
        let mut run = FakeRun::of(&stream());
        change(&mut run.images.get_mut(&3).unwrap().as_mut().ok().unwrap().header);
        let c = compare(&mut run, All);
        assert_eq!(c.difference, Some(Difference::Header { epoch_id: 3, field, bytes }));
        assert!(!c.passed() && text(&c, &run).contains(field));
    }
    // Every byte of the line's field counts, and a line that names no header at all is no evidence.
    for byte in 0..128 {
        let mut run = FakeRun::of(&stream());
        run.line(7).header[byte] ^= 1;
        let c = compare(&mut run, Last);
        assert!(matches!(c.difference, Some(Difference::Header { epoch_id: 7, bytes, .. }) if (bytes.0..bytes.1).contains(&byte)), "byte {byte}: {c:?}");
    }
    let mut run = FakeRun::of(&stream());
    run.line(1).header = [0; 128];
    assert!(matches!(compare(&mut run, All).difference, Some(Difference::Header { epoch_id: 1, .. })));
}

// @spec NC-GYM-CARD-PROOF-736
#[test]
fn a_barrier_timestamp_that_is_not_the_checkpoints_is_a_difference_although_image_and_line_agree() {
    let mut run = FakeRun::of(&stream());
    let header = &mut run.images.get_mut(&3).unwrap().as_mut().ok().unwrap().header;
    header.barrier_timestamp_ns = 31;
    let line = nc_abi::bytemuck::cast(*header);
    run.line(3).header = line;
    let c = compare(&mut run, All);
    assert_eq!(c.difference, Some(Difference::Timestamp { epoch_id: 3, engine: 31, record: 30 }));
    assert!(text(&c, &run).contains("required 30, found 31"));
}

// @spec NC-GYM-CARD-PROOF-739
#[test]
fn an_offset_in_the_header_that_is_not_the_oracles_is_a_difference_although_image_and_line_agree() {
    let changes: [fn(&mut nanocrick::SavepointHeader); 3] =
        [|h| h.ingress_record_offset += 1, |h| h.egress_record_offset += 1, |h| h.dlq_record_offset += 1];
    for change in changes {
        let mut run = FakeRun::of(&stream());
        let header = &mut run.images.get_mut(&3).unwrap().as_mut().ok().unwrap().header;
        change(header);
        let line = nc_abi::bytemuck::cast(*header);
        run.line(3).header = line;
        let c = compare(&mut run, All);
        assert!(matches!(c.difference, Some(Difference::Offset { epoch_id: 3, .. })), "{c:?}");
    }
}

// ---- the epoch lines ----

// @spec NC-GYM-CARD-PROOF-474, NC-GYM-CARD-PROOF-560
#[test]
fn every_offset_of_the_line_of_a_compared_barrier_is_the_oracles_count_there() {
    // The run is complete and its files are right; only the line is wrong, by one either way.
    let oracle = |epoch, name| match (epoch, name) {
        (3, "ingress") => 12,
        (3, "egress") => 2,
        (3, _) => 1,
        (_, "ingress") => 18,
        (_, "egress") => 4,
        _ => 3,
    };
    for epoch in [3, 7] {
        for name in ["ingress", "egress", "dead letters"] {
            for engine in [oracle(epoch, name) - 1, oracle(epoch, name) + 1] {
                let mut run = FakeRun::of(&stream());
                let line = run.line(epoch);
                *match name {
                    "ingress" => &mut line.ingress,
                    "egress" => &mut line.egress,
                    _ => &mut line.dlq,
                } = engine;
                let c = compare(&mut run, All);
                let expected = Difference::Offset { epoch_id: epoch, offset: name, engine, oracle: oracle(epoch, name) };
                assert_eq!(c.difference, Some(expected));
                let t = text(&c, &run);
                assert!(t.contains(&format!("epoch {epoch}")) && t.contains(name), "{t}");
            }
        }
    }
}

/// Epoch 1 is asked for; epoch 3 is the last one the stopped run committed.
// @spec NC-GYM-CARD-PROOF-474
#[test]
fn a_stopped_run_that_lost_a_record_and_counted_accordingly_does_not_pass() {
    for (name, offset, committed) in [(SinkName::Egress, "egress", 2), (SinkName::Dlq, "dead letters", 1)] {
        for cut in [true, false] {
            let mut run = FakeRun::of(&stream());
            run.uncommit(7);
            let line = run.line(3);
            *(if name == SinkName::Egress { &mut line.egress } else { &mut line.dlq }) -= 1;
            if cut {
                sink(&mut run, name).truncate((committed as usize - 1) * 128);
            }
            let c = compare(&mut run, Ids(vec![1]));
            assert_eq!(c.difference, Some(Difference::Offset { epoch_id: 3, offset, engine: committed - 1, oracle: committed }));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-223, NC-GYM-CARD-PROOF-564, NC-GYM-CARD-PROOF-560
#[test]
fn two_lines_of_one_epoch_that_differ_are_a_difference_whichever_comes_first_and_whichever_epoch_is_asked_for() {
    let changes: [fn(&mut EpochLine); 5] =
        [|l| l.ingress += 1, |l| l.egress += 1, |l| l.dlq += 1, |l| l.state_root[0] ^= 1, |l| l.header[127] ^= 1];
    for change in changes {
        for at in [0, 3] {
            for epochs in [All, Last] {
                let mut run = FakeRun::of(&stream());
                let mut line = run.line(3).clone();
                change(&mut line);
                run.epochs.epochs.insert(at, line);
                let c = compare(&mut run, epochs);
                assert_eq!(c.difference, Some(Difference::EpochLines { epoch_id: 3 }));
                assert!(!c.passed());
                assert!(text(&c, &run).contains("epoch 3"));
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-474, NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-564
#[test]
fn a_repeated_line_that_agrees_changes_nothing_and_the_greatest_epoch_id_counts_not_the_last_line() {
    for stopped in [false, true] {
        let mut run = FakeRun::of(&stream());
        if stopped {
            run.uncommit(7);
        }
        let again = EpochLine { mark: Mark::Restored, life: 5, ..run.line(1).clone() };
        run.epochs.epochs.push(again);
        let c = compare(&mut run, Ids(vec![1]));
        assert_eq!((c.sinks_whole, &c.difference), (Some(!stopped), &None));
        // Epoch 1 counts one egress record; the damage is in the second.
        run.egress[128] ^= 1;
        assert_eq!(sink_difference(&compare(&mut run, Ids(vec![1]))).1, 1);
    }
}

// @spec NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-474
#[test]
fn a_committed_epoch_that_is_no_barrier_of_the_oracle_is_a_difference() {
    for id in [2, 99] {
        for stopped in [false, true] {
            for epochs in [All, Last, Ids(vec![1])] {
                let mut run = FakeRun::of(&stream());
                if stopped {
                    run.uncommit(7);
                }
                let line = EpochLine { epoch_id: id, ..run.line(3).clone() };
                run.epochs.epochs.push(line);
                let c = compare(&mut run, epochs);
                assert_eq!(c.difference, Some(Difference::NotABarrier { epoch_id: id }));
                assert!(text(&c, &run).contains(&format!("epoch {id}")));
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-218
#[test]
fn the_model_is_asked_for_its_table_once_per_compared_epoch() {
    for (epochs, calls) in [(All, 3), (Last, 1), (Ids(vec![1, 3]), 2)] {
        let mut model = FakeModel::new();
        compare_core(&mut model, &Plan, &mut FakeRun::of(&stream()), &epochs).unwrap();
        assert_eq!(model.tables.get(), calls);
    }
}

// ---- sinks ----

/// The records the oracle expects in a sink of the undamaged run.
fn expected(sink: SinkName) -> Vec<[u8; 128]> {
    let run = FakeRun::of(&stream());
    let bytes = if sink == SinkName::Egress { run.egress } else { run.dlq };
    bytes.chunks_exact(128).map(|r| r.try_into().unwrap()).collect()
}

fn sink(run: &mut FakeRun, name: SinkName) -> &mut Vec<u8> {
    match name {
        SinkName::Egress => &mut run.egress,
        SinkName::Dlq => &mut run.dlq,
    }
}

/// The ingress position of each record of the two sinks.
const POSITIONS: [(SinkName, &[u64]); 2] = [(SinkName::Egress, &[1, 6, 12, 14]), (SinkName::Dlq, &[5, 13, 15])];

// @spec NC-GYM-CARD-PROOF-217
#[test]
fn the_expected_sinks_have_the_output_forms_of_the_rules_and_the_crc_of_the_oracle() {
    let stream = stream();
    for (name, positions) in POSITIONS {
        // An engine that wrote nothing makes the comparison show the oracle's first record.
        let mut run = FakeRun::of(&stream);
        sink(&mut run, name).clear();
        let c = compare(&mut run, Last);
        let (_, _, _, oracle, position) = sink_difference(&c);
        let mut form = stream[positions[0] as usize];
        match name {
            SinkName::Egress => {
                form[22] = 0x02;
                let crc = fake_crc(&form);
                form[40..44].copy_from_slice(&crc.to_le_bytes());
            }
            // Reason 11 of operator 0; the CRC stays as it was.
            SinkName::Dlq => form[45..48].copy_from_slice(&[0, 11, 0]),
        }
        assert_eq!((oracle, position), (Some(form), Some(positions[0])));
    }
}

// @spec NC-GYM-CARD-PROOF-477, NC-GYM-CARD-PROOF-229, NC-GYM-CARD-PROOF-219
#[test]
fn a_change_of_any_one_byte_of_any_sink_record_is_reported_at_that_record() {
    for (name, positions) in POSITIONS {
        let records = expected(name);
        assert_eq!(records.len(), positions.len());
        for (index, &position) in positions.iter().enumerate() {
            for byte in 0..128 {
                let mut run = FakeRun::of(&stream());
                sink(&mut run, name)[index * 128 + byte] ^= 0x40;
                let c = compare(&mut run, All);
                let mut damaged = records[index];
                damaged[byte] ^= 0x40;
                assert_eq!(sink_difference(&c), (name, index as u64, &damaged[..], Some(records[index]), Some(position)), "byte {byte}");
                assert_eq!(c.compared, [1, 3, 7]);
                assert!(!c.passed());
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-229
#[test]
fn a_missing_record_is_reported_where_it_is_missing() {
    for (name, positions) in POSITIONS {
        let records = expected(name);
        let last = records.len() - 1;
        for index in 0..=last {
            let mut run = FakeRun::of(&stream());
            sink(&mut run, name).drain(index * 128..(index + 1) * 128);
            let c = compare(&mut run, All);
            let engine: &[u8] = if index == last { &[] } else { &records[index + 1] };
            assert_eq!(sink_difference(&c), (name, index as u64, engine, Some(records[index]), Some(positions[index])));
        }
    }
}

// @spec NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-229
#[test]
fn an_extra_record_or_a_partial_one_at_the_end_is_reported_after_the_last_expected() {
    for (name, _) in POSITIONS {
        let records = expected(name);
        for extra in [128, 5] {
            let mut run = FakeRun::of(&stream());
            sink(&mut run, name).extend(vec![7; extra]);
            let c = compare(&mut run, All);
            assert_eq!(sink_difference(&c), (name, records.len() as u64, &vec![7; extra][..], None, None));
        }
        let mut run = FakeRun::of(&stream());
        let whole = sink(&mut run, name).len();
        sink(&mut run, name).truncate(whole - 1);
        let c = compare(&mut run, All);
        let (_, index, engine, oracle, _) = sink_difference(&c);
        assert_eq!((index as usize, engine.len(), oracle.as_ref()), (records.len() - 1, 127, records.last()));
    }
}

// @spec NC-GYM-CARD-PROOF-219
#[test]
fn egress_is_reported_before_the_dead_letters_when_both_differ() {
    let mut run = FakeRun::of(&stream());
    run.dlq[0] ^= 1;
    run.egress[3 * 128] ^= 1;
    let c = compare(&mut run, All);
    assert_eq!((sink_difference(&c).0, sink_difference(&c).1), (SinkName::Egress, 3));
}

// @spec NC-GYM-CARD-PROOF-474
#[test]
fn the_sinks_of_a_run_that_stopped_early_are_compared_up_to_its_last_epoch_line_only() {
    // At epoch 3 the run had written 2 egress records and 1 dead letter.
    for (name, committed) in [(SinkName::Egress, 2), (SinkName::Dlq, 1)] {
        let mut run = FakeRun::of(&stream());
        run.uncommit(7);
        sink(&mut run, name)[committed * 128..].fill(0xAB);
        let c = compare(&mut run, Ids(vec![1]));
        assert_eq!((c.sinks_whole, &c.difference), (Some(false), &None));
        assert!(c.passed());

        sink(&mut run, name)[(committed - 1) * 128 + 30] ^= 1;
        let c = compare(&mut run, Ids(vec![1]));
        assert_eq!((sink_difference(&c).0, sink_difference(&c).1), (name, committed as u64 - 1));

        let mut run = FakeRun::of(&stream());
        run.uncommit(7);
        sink(&mut run, name).truncate((committed - 1) * 128);
        let c = compare(&mut run, Ids(vec![1]));
        let (found, index, engine, _, _) = sink_difference(&c);
        assert_eq!((found, index, engine), (name, committed as u64 - 1, &[][..]), "a file that ends before the offset lacks a record");
    }
}

// ---- the ingress ----

// @spec NC-GYM-CARD-PROOF-469, NC-GYM-CARD-PROOF-470
#[test]
fn a_partial_record_at_the_end_is_not_given_to_the_oracle_and_its_length_is_printed() {
    for extra in [1, 77, 127] {
        let mut run = FakeRun::of(&stream());
        run.ingress.extend(vec![CHECKPOINT; extra]);
        let mut model = FakeModel::new();
        let c = compare_core(&mut model, &Plan, &mut run, &All).unwrap();
        assert_eq!(model.pushed, stream().len() as u64);
        assert_eq!(c.trailing_bytes, extra as u64);
        assert!(c.passed(), "{c:?}");
        let t = text(&c, &run);
        assert!(t.lines().any(|l| l.contains(&format!("{extra} byte")) && l.contains("last complete record")), "{t}");
    }
    let mut run = FakeRun::of(&stream());
    let c = compare(&mut run, All);
    assert!(!text(&c, &run).contains("last complete record"));
}

// ---- nothing compared is not a pass ----

// @spec NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-563
#[test]
fn a_comparison_that_had_nothing_to_compare_does_not_pass() {
    assert!(!Comparison::default().passed());
    for stream in [vec![], vec![data(APPROVED, 1, 5), end()]] {
        for epochs in [All, Last] {
            let mut run = FakeRun::of(&stream);
            let c = compare(&mut run, epochs);
            assert_eq!((c.compared.len(), &c.difference), (0, &None));
            assert!(!c.passed());
            let end = command_end(&c);
            assert!(end.failed.is_empty() && !end.unavailable.is_empty(), "{end:?}");
        }
    }
    let mut run = FakeRun::of(&stream());
    assert!(!compare(&mut run, Ids(vec![])).passed());
}

// @spec NC-GYM-CARD-PROOF-224
#[test]
fn a_pass_needs_an_epoch_the_sinks_no_epoch_missing_and_no_difference() {
    let good = Comparison { compared: vec![1], not_committed: vec![], sinks_whole: Some(true), ..Comparison::default() };
    assert!(good.passed());
    assert!(!Comparison { compared: vec![], ..good.clone() }.passed());
    assert!(!Comparison { sinks_whole: None, ..good.clone() }.passed());
    assert!(!Comparison { not_committed: vec![2], ..good.clone() }.passed());
    assert!(!Comparison { lost: Some(1), ..good.clone() }.passed());
    assert!(!Comparison { difference: Some(Difference::StateRoot { epoch_id: 1 }), ..good }.passed());
}

// ---- the report ----

// @spec NC-GYM-CARD-PROOF-226, NC-GYM-CARD-PROOF-227, NC-GYM-CARD-PROOF-228
#[test]
fn a_slot_difference_is_printed_in_the_form_of_the_design() {
    let mut run = FakeRun::of(&stream());
    run.slot(3, 7)[52..56].copy_from_slice(&4_500u32.to_le_bytes());
    run.slot(3, 12)[0] = 1;
    let c = compare(&mut run, All);
    let expected = "\
epoch 3 (record 11), slot 7, APPROVAL, account 0, request 0
field      hold   bytes 52..56
engine     4500
oracle     0
slots differing at this epoch: 2   (7, 12)
records addressed to slot 7:
  2  status 01 amount 100
  7  status 01 amount 100
last effective TICK before the barrier: record 9
";
    let t = text(&c, &run);
    assert!(t.contains(expected), "{t}");
}

// @spec NC-GYM-CARD-PROOF-226
#[test]
fn the_first_line_of_a_slot_difference_names_what_the_slot_is() {
    for (slot, words) in [
        (0, "slot 0, WORLD"),
        (2, "slot 2, AUTH, account 1"),
        (4, "slot 4, LEDGER, account 1"),
        (5, "slot 5, STATEMENT, account 0, cycle 0"),
        (13, "slot 13, APPROVAL, account 1, request 2"),
    ] {
        let mut run = FakeRun::of(&stream());
        run.slot(1, slot)[63] ^= 1;
        let c = compare(&mut run, All);
        let t = text(&c, &run);
        assert!(t.lines().any(|l| l == format!("epoch 1 (record 4), {words}")), "{t}");
    }
}

// @spec NC-GYM-CARD-PROOF-229
#[test]
fn a_sink_difference_is_printed_with_its_index_both_records_and_the_ingress_index() {
    for (name, word, index, position) in [(SinkName::Egress, "egress", 2, 12), (SinkName::Dlq, "dead letters", 1, 13)] {
        let mut run = FakeRun::of(&stream());
        let own = describe(&expected(name)[index]);
        // Byte 24 is the lowest of the amount.
        sink(&mut run, name)[index * 128 + 24] ^= 0x40;
        let other = describe(&sink(&mut run, name)[index * 128..][..128].try_into().unwrap());
        let c = compare(&mut run, All);
        let t = text(&c, &run);
        assert_ne!(own, other);
        assert!(t.contains(&format!("{word}, record {index}, from ingress record {position}")), "{t}");
        assert!(t.lines().any(|l| l == format!("engine     {other}")), "{t}");
        assert!(t.lines().any(|l| l == format!("oracle     {own}")), "{t}");
        assert!(t.contains("first differing byte 24"), "{t}");
    }
}

// @spec NC-GYM-CARD-PROOF-229
#[test]
fn a_sink_that_ends_early_or_late_is_printed_as_such() {
    let mut run = FakeRun::of(&stream());
    run.egress.truncate(3 * 128 + 9);
    let c = compare(&mut run, All);
    let t = text(&c, &run);
    assert!(t.lines().any(|l| l == "engine     9 bytes, no complete record"), "{t}");
    run.egress.truncate(3 * 128);
    let c = compare(&mut run, All);
    let t = text(&c, &run);
    assert!(t.lines().any(|l| l == "engine     no record"), "{t}");
    let mut run = FakeRun::of(&stream());
    run.dlq.extend([0; 128]);
    let c = compare(&mut run, All);
    let t = text(&c, &run);
    assert!(t.contains("dead letters, record 3") && t.lines().any(|l| l == "oracle     no record"), "{t}");
}

// @spec NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-474
#[test]
fn a_pass_is_printed_with_what_was_compared() {
    let mut run = FakeRun::of(&stream());
    let c = compare(&mut run, All);
    let t = text(&c, &run);
    assert!(t.contains("epochs compared: 3   (1, 3, 7)") && t.contains("whole length"), "{t}");
    run.uncommit(7);
    let c = compare(&mut run, Ids(vec![3]));
    let t = text(&c, &run);
    assert!(t.contains("epochs compared: 1   (3)") && t.contains("last committed epoch") && !t.contains("whole length"), "{t}");
}

// @spec NC-GYM-CARD-PROOF-228
#[test]
fn the_report_decodes_records_with_the_describer_of_the_wire_module() {
    let mut run = FakeRun::of(&stream());
    run.slot(3, 7)[52] = 1;
    let c = compare(&mut run, All);
    assert!(c.render(&run, 1).unwrap().contains("AUTH_RECORD"));
}

// @spec NC-GYM-CARD-PROOF-226
#[test]
fn the_run_constants_locate_slots_as_the_plan_of_these_tests_does() {
    let params = crate::wire::RunParams { accounts: 2, start_day: 21_184, days: 31, approvals: 4, issuers: 1, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 1 };
    let constants = RunConstants::new(&params).unwrap();
    assert_eq!(SlotPlan::slot_count(&constants), Plan.slot_count());
    for slot in 0..SLOTS + 2 {
        assert_eq!(SlotPlan::locate(&constants, slot), Plan.locate(slot), "slot {slot}");
    }
    let c = compare_with(&mut FakeModel::new(), &constants, &mut FakeRun::of(&stream()), &All).unwrap();
    assert!(c.passed());
}

// ---- rules version 2 ----

/// The name and the bytes the report gives a slot in which one byte was changed, at each rules version.
fn named(slot: u32, byte: usize) -> [(&'static str, (usize, usize)); 2] {
    [&Plan as &dyn SlotPlan, &PlanOfVersion2].map(|plan| {
        let mut run = FakeRun::of(&stream());
        run.slot(3, slot)[byte] ^= 1;
        let c = compare_core(&mut FakeModel::new(), plan, &mut run, &All).unwrap();
        match c.difference {
            Some(Difference::Slot { field, bytes, .. }) => (field, bytes),
            other => panic!("{other:?}"),
        }
    })
}

// @spec NC-GYM-CARD-PROOF-226, NC-GYM-CARD-PROOF-657
#[test]
fn the_bytes_of_the_payment_fields_are_reserved_at_version_1_and_named_at_version_2() {
    let (ledger, statement) = (4, 6);
    for (slot, byte, field, bytes) in [
        (ledger, 38, "payment_next", (38, 40)),
        (ledger, 39, "payment_next", (38, 40)),
        (ledger, 48, "cycle_payments", (48, 56)),
        (ledger, 55, "cycle_payments", (48, 56)),
        (ledger, 56, "past_due", (56, 57)),
        (statement, 41, "flags", (41, 42)),
        (statement, 44, "minimum_due", (44, 48)),
        (statement, 47, "minimum_due", (44, 48)),
        (statement, 48, "payments", (48, 56)),
    ] {
        assert_eq!(named(slot, byte), [("reserved", (byte, byte + 1)), (field, bytes)], "slot {slot}, byte {byte}");
    }
    for (slot, byte) in [(ledger, 28), (ledger, 40), (ledger, 57), (ledger, 63), (statement, 42), (statement, 56), (statement, 63)] {
        assert_eq!(named(slot, byte), [("reserved", (byte, byte + 1)); 2], "slot {slot}, byte {byte}");
    }
    for (slot, byte, field) in [(ledger, 26, "cycle_purchase_count"), (statement, 40, "status")] {
        assert!(named(slot, byte).iter().all(|n| n.0 == field), "slot {slot}, byte {byte}");
    }
}

// @spec NC-GYM-CARD-PROOF-226, NC-GYM-CARD-PROOF-657
#[test]
fn the_six_bytes_of_the_open_window_are_one_field_at_version_2() {
    for byte in [32, 37] {
        assert_eq!(named(4, byte), [("reserved", (byte, byte + 1)), ("payments_window", (32, 38))]);
    }
}

// Bits 0 to 42 of the six bytes are the payments of the open window and bits 43 to 47 the owed numbers.
// @spec NC-GYM-CARD-PROOF-1177
#[test]
fn the_six_bytes_of_the_open_window_are_two_fields_at_version_3_named_by_the_bit_that_differs() {
    two_fields_named_by_the_bit_that_differs(&PlanOfVersion3);
}

// @spec NC-GYM-CARD-PROOF-1177
#[test]
fn the_six_bytes_of_the_open_window_are_the_same_two_fields_at_version_4() {
    two_fields_named_by_the_bit_that_differs(&PlanOfVersion4);
}

// @spec NC-GYM-CARD-PROOF-1177
#[test]
fn the_six_bytes_of_the_open_window_are_the_same_two_fields_at_version_5() {
    two_fields_named_by_the_bit_that_differs(&PlanOfVersion5);
}

fn two_fields_named_by_the_bit_that_differs(plan: &dyn SlotPlan) {
    // The field, the engine's value and the oracle's, with these bits of the engine's six bytes turned over; the fake
    // model's table has zeroes there.
    let differs = |bits: &[usize]| {
        let mut run = FakeRun::of(&stream());
        bits.iter().for_each(|bit| run.slot(3, 4)[32 + bit / 8] ^= 1 << (bit % 8));
        match compare_core(&mut FakeModel::new(), plan, &mut run, &All).unwrap().difference {
            Some(Difference::Slot { field, bytes, engine, oracle, .. }) => (field, bytes, engine, oracle),
            other => panic!("{other:?}"),
        }
    };
    for bit in 0..43 {
        assert_eq!(differs(&[bit]), ("payments_window", (32, 38), 1 << bit, 0), "bit {bit}");
    }
    for bit in 43..48 {
        assert_eq!(differs(&[bit]), ("payments_owed", (32, 38), 1 << (bit - 43), 0), "bit {bit}");
    }
    assert_eq!(differs(&[43, 44, 45, 46, 47]), ("payments_owed", (32, 38), 31, 0));
    // Where both differ the window is named, also when the first differing byte holds bits of both.
    for bit in [0, 39, 40, 42] {
        assert_eq!(differs(&[bit, 43, 47]), ("payments_window", (32, 38), 1 << bit, 0), "bit {bit} and two of the owed ones");
    }
    // The other fields that version 3 brought, in the other bytes.
    let of = |slot, byte: usize| {
        let mut run = FakeRun::of(&stream());
        run.slot(3, slot)[byte] ^= 1;
        match compare_core(&mut FakeModel::new(), plan, &mut run, &All).unwrap().difference {
            Some(Difference::Slot { field, bytes, .. }) => (field, bytes),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!((of(4, 58), of(4, 59)), (("cycle_late_fee", (58, 60)), ("cycle_late_fee", (58, 60))));
    assert_eq!((of(6, 42), of(4, 57)), (("late_fee", (42, 44)), ("reserved", (57, 58))));
}

/// The category of a PAYMENT; the fake rules dead-letter it, which changes nothing for the list below.
const PAYMENT: u16 = 5;

// @spec NC-GYM-CARD-PROOF-566, NC-GYM-CARD-PROOF-228
#[test]
fn a_payment_counts_for_the_ledger_slot_its_domain_id_names() {
    let mut run = FakeRun::of(&[data(PAYMENT, 3, 5), data(PAYMENT, 4, 6), tick(5), data(PAYMENT, 3, 7), checkpoint(1)]);
    run.slot(1, 3)[56] = 1;
    let c = compare_core(&mut FakeModel::new(), &PlanOfVersion2, &mut run, &All).unwrap();
    let Some(Difference::Slot { slot, field, addressed, .. }) = &c.difference else { panic!("{c:?}") };
    assert_eq!((*slot, *field, addressed.as_slice()), (3, "past_due", &[0, 3][..]));
}

// @spec NC-GYM-CARD-PROOF-228
#[test]
fn the_report_names_a_payment_at_version_2_and_an_unknown_code_at_version_1() {
    let mut run = FakeRun::of(&[data(PAYMENT, 3, 5), checkpoint(1)]);
    run.slot(1, 3)[56] = 1;
    let c = compare_core(&mut FakeModel::new(), &PlanOfVersion2, &mut run, &All).unwrap();
    assert!(c.render(&run, 2).unwrap().contains("PAYMENT 5 cents"));
    let text = c.render(&run, 1).unwrap();
    assert!(text.contains("UNKNOWN") && !text.contains("PAYMENT"), "{text}");
}

// The generator asks the oracle for the last statement, so an error in it may shape a stream; it must not reach the judge.
// @spec NC-GYM-CARD-PROOF-602
#[test]
fn no_source_of_the_comparison_asks_the_oracle_for_the_last_statement() {
    for (name, source) in [
        ("compare.rs", include_str!("../compare.rs")),
        ("compare_cmd.rs", include_str!("../compare_cmd.rs")),
        ("predict.rs", include_str!("../predict.rs")),
        ("payments.rs", include_str!("payments.rs")),
        ("worked.rs", include_str!("payments/worked.rs")),
    ] {
        assert!(!source.contains("last_statement"), "{name}");
    }
}

// ---- the suite ----

fn kinds() -> Vec<String> {
    vec!["hostile-kind_a".into(), "hostile-kind_b".into()]
}

fn epochs_of(scale: Scale, fixture: &str) -> Vec<EpochSelection> {
    cases(scale, &kinds()).into_iter().filter(|c| c.fixture == fixture && c.seed.is_none()).map(|c| c.epochs).collect()
}

// @spec NC-GYM-CARD-PROOF-231
#[test]
fn every_scale_compares_every_barrier_of_the_five_streams_of_the_fast_tier() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        for fixture in ["short", "hostile-short", "golden", "hostile", "dense"] {
            assert_eq!(epochs_of(scale, fixture), [All], "{} {fixture}", scale.name());
        }
    }
    assert_eq!(cases(Scale::Fast, &kinds()).len(), 5);
}

fn payment_kinds() -> Vec<String> {
    vec!["hostile-payments-kind_a".into(), "hostile-payments-kind_b".into()]
}

fn payment_epochs_of(scale: Scale, fixture: &str) -> Vec<EpochSelection> {
    payment_fixture_cases(scale, &payment_kinds()).into_iter().filter(|c| c.fixture == fixture && c.seed.is_none()).map(|c| c.epochs).collect()
}

// @spec NC-GYM-CARD-PROOF-603
#[test]
fn every_scale_compares_every_barrier_of_the_two_streams_with_payments() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        for fixture in ["payments", "hostile-payments"] {
            assert_eq!(payment_epochs_of(scale, fixture), [All], "{} {fixture}", scale.name());
        }
    }
    assert_eq!(payment_fixture_cases(Scale::Fast, &payment_kinds()).len(), 2 + 2 + 2 + 2);
}

// @spec NC-GYM-CARD-PROOF-1083
#[test]
fn every_scale_compares_every_barrier_of_the_two_streams_with_late_fees() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        for fixture in ["fees", "hostile-fees"] {
            assert_eq!(payment_epochs_of(scale, fixture), [All], "{} {fixture}", scale.name());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1221, NC-GYM-CARD-PROOF-1222
#[test]
fn every_scale_compares_every_barrier_of_the_two_streams_with_expiries_and_release_and_long_those_of_the_late_clearings() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        for fixture in ["expiry", "hostile-expiry"] {
            assert_eq!(payment_epochs_of(scale, fixture), [All], "{} {fixture}", scale.name());
        }
        let late: &[EpochSelection] = if scale == Scale::Fast { &[] } else { &[All] };
        assert_eq!(payment_epochs_of(scale, "hostile-expiry-clearing_after_expiry"), late, "{}", scale.name());
    }
}

/// The mutation kinds that only rules version 5 has, as the requirement lists them.
const KINDS_OF_FIVE: [&str; 7] =
    ["limit_repeated", "limit_changed", "limit_out_of_range", "limit_bad_timestamp", "limit_payload_nonzero", "limit_before_opening", "request_repeated_after_limit"];

// @spec NC-GYM-CARD-PROOF-1264, NC-GYM-CARD-PROOF-1265
#[test]
fn every_scale_compares_every_barrier_of_the_two_streams_with_limits_and_release_and_long_those_of_each_new_mutation_kind() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        for fixture in ["limits", "hostile-limits"] {
            assert_eq!(payment_epochs_of(scale, fixture), [All], "{} {fixture}", scale.name());
        }
        let further: &[EpochSelection] = if scale == Scale::Fast { &[] } else { &[All] };
        for kind in KINDS_OF_FIVE {
            assert_eq!(payment_epochs_of(scale, &format!("hostile-limits-{kind}")), further, "{} {kind}", scale.name());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-604
#[test]
fn the_release_and_long_scales_add_one_stream_for_each_mutation_kind_of_version_2_alone() {
    for scale in [Scale::Release, Scale::Long] {
        for fixture in payment_kinds() {
            assert_eq!(payment_epochs_of(scale, &fixture), [All], "{} {fixture}", scale.name());
        }
    }
    assert_eq!(payment_fixture_cases(Scale::Release, &payment_kinds()).len(), 4 + 2 + 3 + 2 + 7);
    let of = crate::world::mutation_kinds;
    let new: Vec<String> = of(2).iter().filter(|k| !of(1).contains(k)).map(|k| format!("hostile-payments-{k}")).collect();
    assert!(new.contains(&"hostile-payments-payment_flood".to_owned()));
    assert_eq!(hostile_payment_kinds(), new);
}

// @spec NC-GYM-CARD-PROOF-606
#[test]
fn the_long_scale_adds_ten_streams_with_the_parameters_of_payments_and_ten_different_seeds() {
    let cases = payment_fixture_cases(Scale::Long, &payment_kinds());
    let further: Vec<&OracleCase> = cases.iter().filter(|c| c.seed.is_some()).collect();
    assert!(further.iter().all(|c| c.fixture == "payments" && c.epochs == All));
    assert_eq!((further.len(), further.iter().map(|c| c.seed).collect::<BTreeSet<_>>().len()), (10, 10));
    assert!(payment_fixture_cases(Scale::Release, &payment_kinds()).iter().all(|c| c.seed.is_none()));
}

// @spec NC-GYM-CARD-PROOF-606
#[test]
fn none_of_the_ten_seeds_is_the_seed_of_payments() {
    let seed = fixtures::fixture("payments").unwrap().params.seed;
    assert!(payment_fixture_cases(Scale::Long, &[]).iter().all(|c| c.seed != Some(seed)));
}

// @spec NC-GYM-CARD-PROOF-603, NC-GYM-CARD-PROOF-607, NC-GYM-CARD-PROOF-524
#[test]
fn the_ids_of_all_cases_of_the_suite_are_unique() {
    let mut ids: Vec<String> = cases(Scale::Long, &kinds()).into_iter().chain(payment_fixture_cases(Scale::Long, &payment_kinds())).map(|c| c.id).collect();
    ids.extend(payments::case_ids());
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
}

// @spec NC-GYM-CARD-PROOF-232, NC-GYM-CARD-PROOF-233
#[test]
fn the_release_and_long_scales_add_every_hostile_kind_and_dense_hostile() {
    for scale in [Scale::Release, Scale::Long] {
        for fixture in ["hostile-kind_a", "hostile-kind_b", "dense-hostile"] {
            assert_eq!(epochs_of(scale, fixture), [All], "{} {fixture}", scale.name());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-234, NC-GYM-CARD-PROOF-235
#[test]
fn slice_is_compared_at_its_last_barrier_at_release_and_at_every_barrier_at_long() {
    assert_eq!(epochs_of(Scale::Fast, "slice"), []);
    assert_eq!(epochs_of(Scale::Release, "slice"), [Last]);
    assert_eq!(epochs_of(Scale::Long, "slice"), [All]);
}

// @spec NC-GYM-CARD-PROOF-236
#[test]
fn the_long_scale_adds_ten_streams_with_the_parameters_of_golden_and_ten_different_seeds() {
    let seeded = |scale| cases(scale, &kinds()).into_iter().filter(|c| c.seed.is_some()).collect::<Vec<_>>();
    assert_eq!((seeded(Scale::Fast).len(), seeded(Scale::Release).len()), (0, 0));
    let long = seeded(Scale::Long);
    assert!(long.iter().all(|c| c.fixture == "golden" && c.epochs == All));
    assert_eq!(long.iter().map(|c| c.seed).collect::<BTreeSet<_>>().len(), 10);
    assert_eq!(long.len(), 10);
}

// @spec NC-GYM-CARD-PROOF-236
#[test]
fn none_of_the_ten_seeds_is_the_seed_of_golden() {
    let golden = crate::proof::fixtures::fixture("golden").unwrap().params.seed;
    assert!(cases(Scale::Long, &kinds()).iter().all(|c| c.seed != Some(golden)));
}

// @spec NC-GYM-CARD-PROOF-231
#[test]
fn case_ids_are_unique_so_that_one_case_can_be_run_again() {
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        let all = cases(scale, &kinds());
        assert_eq!(all.iter().map(|c| &c.id).collect::<BTreeSet<_>>().len(), all.len());
    }
}

// @spec NC-GYM-CARD-PROOF-231, NC-GYM-CARD-PROOF-458
#[test]
fn a_case_that_differs_or_compared_nothing_fails_the_suite() {
    let case = OracleCase { id: "short".into(), fixture: "short".into(), seed: None, epochs: All };
    let good = Comparison { compared: vec![1], not_committed: vec![], sinks_whole: Some(true), ..Comparison::default() };
    let differs = Comparison { difference: Some(Difference::StateRoot { epoch_id: 1 }), ..good.clone() };
    let missing = Comparison { not_committed: vec![2], ..good.clone() };
    for (comparison, passes) in [(good, true), (differs, false), (missing, false), (Comparison::default(), false)] {
        let mut report = SuiteReport::new(Suite::Oracle, Scale::Fast);
        judge(&mut report, &case, &comparison);
        assert_eq!((report.cases_passed, report.cases_failed), if passes { (1, 0) } else { (0, 1) }, "{comparison:?}");
        assert_eq!(report.failures.len(), usize::from(!passes));
        assert!(report.failures.iter().all(|f| f.contains("short")), "{:?}", report.failures);
        assert!(!report.assertions.is_empty(), "a judged case is an evaluated assertion");
        let count = format!("short: {} epochs compared", comparison.compared.len());
        assert!(report.notes.iter().any(|n| n.starts_with(&count)), "{:?}", report.notes);
        assert_eq!(report.passed(), passes);
    }
}

/// A context that reaches no file and starts no process: these tests run their cases themselves.
fn context(case: Option<&str>) -> SuiteContext {
    SuiteContext { scale: Scale::Fast, binary: "none".into(), scratch: "none".into(), case: case.map(str::to_owned) }
}

fn case(id: &str) -> OracleCase {
    OracleCase { id: id.into(), fixture: id.into(), seed: None, epochs: All }
}

fn agrees() -> (Comparison, String) {
    (Comparison { compared: vec![1], sinks_whole: Some(true), ..Comparison::default() }, "agrees".into())
}

fn differs(id: &str) -> (Comparison, String) {
    (Comparison { difference: Some(Difference::StateRoot { epoch_id: 1 }), ..agrees().0 }, format!("report of {id}"))
}

// @spec NC-GYM-CARD-PROOF-458
#[test]
fn the_floor_of_the_judged_assertion_is_the_number_of_cases_the_suite_ran() {
    for n in 1..4u64 {
        let report = oracle_with(&context(None), (0..n).map(|i| case(&format!("c{i}"))).collect(), &|_| Ok(agrees())).unwrap();
        assert_eq!(report.assertions.values().map(|a| (a.evaluated, a.floor)).collect::<Vec<_>>(), [(n, n)]);
        assert!(report.passed(), "{}", report.render());
    }
}

// @spec NC-GYM-CARD-PROOF-458, NC-GYM-CARD-PROOF-524
#[test]
fn a_suite_that_ran_no_case_does_not_pass() {
    let mut report = oracle_with(&context(None), vec![], &|_| Ok(agrees())).unwrap();
    assert!(!report.passed());
    // Nor as a single case, to which no floor applies.
    report.single_case = true;
    assert!(!report.passed());
}

// @spec NC-GYM-CARD-PROOF-738, NC-GYM-CARD-PROOF-458, NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-416
#[test]
fn a_suite_that_judged_fewer_cases_than_it_ran_does_not_pass_and_still_reports_the_others() {
    let run = |c: &OracleCase| if c.id == "b" { Err(ProofError::new(74, "a disk is full")) } else { Ok(agrees()) };
    let report = oracle_with(&context(None), ["a", "b", "c"].map(case).into(), &run).expect("a report of the other cases");
    assert!(!report.passed());
    assert_eq!((report.cases_passed, report.cases_failed), (2, 1));
    let counts = report.assertions.values().next().unwrap();
    assert_eq!((counts.evaluated, counts.floor), (2, 3), "a case without a comparison is not evaluated");
    let [failure] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
    assert!(failure.contains("a disk is full") && failure.contains("card-year attack oracle --scale fast --case b"), "{failure}");
}

// @spec NC-GYM-CARD-PROOF-821
#[test]
fn a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_are_reported() {
    let run = |c: &OracleCase| if c.id == "b" { panic!("an offset out of range") } else { Ok(agrees()) };
    let report = oracle_with(&context(None), ["a", "b", "c"].map(case).into(), &run).expect("a report of the other cases");
    assert!(!report.passed());
    assert_eq!((report.cases_passed, report.cases_failed), (2, 1));
    let [failure] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
    assert!(failure.contains("panicked: an offset out of range") && failure.contains("--case b"), "{failure}");
}

// Each of two cases waits until the other has begun, which one thread alone never sees.
// @spec NC-GYM-CARD-PROOF-413
#[test]
fn the_suite_runs_its_cases_on_more_than_one_thread() {
    if std::thread::available_parallelism().map_or(1, usize::from) < 2 {
        return;
    }
    let (begun, changed) = (Mutex::new(0), Condvar::new());
    let report = oracle_with(&context(None), ["a", "b"].map(case).into(), &|c| {
        let mut count = begun.lock().unwrap();
        *count += 1;
        changed.notify_all();
        let (count, _) = changed.wait_timeout_while(count, Duration::from_secs(20), |n| *n < 2).unwrap();
        Ok(if *count == 2 { agrees() } else { differs(&c.id) })
    });
    assert_eq!(report.unwrap().cases_passed, 2);
}

// Each case ends only after the one behind it has, so the cases end in the reverse of their order.
// @spec NC-GYM-CARD-PROOF-413
#[test]
fn the_report_has_the_order_of_the_cases_whatever_order_they_end_in() {
    if std::thread::available_parallelism().map_or(1, usize::from) < 3 {
        return;
    }
    let (ended, changed) = (Mutex::new(vec![]), Condvar::new());
    let ids = ["a", "b", "c"];
    let report = oracle_with(&context(None), ids.map(case).into(), &|c| {
        let behind = ids.len() - 1 - ids.iter().position(|id| *id == c.id).unwrap();
        let guard = ended.lock().unwrap();
        let (mut guard, _) = changed.wait_timeout_while(guard, Duration::from_secs(20), |e: &mut Vec<String>| e.len() < behind).unwrap();
        guard.push(c.id.clone());
        changed.notify_all();
        Ok(differs(&c.id))
    })
    .unwrap();
    assert_eq!(*ended.lock().unwrap(), ["c", "b", "a"]);
    let notes = ids.iter().flat_map(|id| [format!("{id}: 1 epochs compared"), format!("report of {id}")]).collect::<Vec<_>>();
    assert_eq!(report.notes, notes);
    assert_eq!(report.failures.len(), 3);
    assert!(report.failures.iter().zip(ids).all(|(f, id)| f.starts_with(&format!("case {id}:"))), "{:?}", report.failures);
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
fn a_named_case_runs_alone_without_floors_and_an_unknown_one_is_a_usage_error() {
    let ran = Mutex::new(vec![]);
    let run = |c: &OracleCase| {
        ran.lock().unwrap().push(c.id.clone());
        Ok(if c.id == "b" { agrees() } else { differs(&c.id) })
    };
    let all = || Vec::from(["a", "b", "c"].map(case));
    let report = oracle_with(&context(Some("b")), all(), &run).unwrap();
    assert!(report.single_case && report.passed(), "{}", report.render());
    assert_eq!(*ran.lock().unwrap(), ["b"]);
    let report = oracle_with(&context(Some("a")), all(), &run).unwrap();
    assert!(report.single_case && !report.passed());

    ran.lock().unwrap().clear();
    let e = oracle_with(&context(Some("d")), all(), &run).unwrap_err();
    assert!(e.exit == 64 && e.message.contains('d'), "{e}");
    assert!(ran.lock().unwrap().is_empty());
}
