// lane: proof-compare
use super::fakes::*;
use super::*;
use crate::proof::args::EpochSelection::{All, Ids, Last};
use crate::proof::Suite;
use crate::wire::{fields, reserved, SlotKind};
use std::collections::BTreeSet;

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
    assert_eq!(c, Comparison { compared: vec![1, 3, 7], not_committed: vec![], sinks_whole: Some(true), trailing_bytes: 0, difference: None });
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

// @spec NC-GYM-CARD-PROOF-471
#[test]
fn an_epoch_the_run_did_not_commit_is_named_and_the_others_are_still_compared() {
    let mut run = FakeRun::of(&stream());
    run.uncommit(7);
    let c = compare(&mut run, All);
    assert_eq!((c.compared.as_slice(), c.not_committed.as_slice()), (&[1, 3][..], &[7][..]));
    assert_eq!(c.difference, None);
    assert!(!c.passed());
    assert!(text(&c, &run).lines().any(|l| l.contains("epoch 7") && l.contains("not committed")), "{}", text(&c, &run));

    let c = compare(&mut run, Last);
    assert_eq!((c.compared.as_slice(), c.not_committed.as_slice()), (&[][..], &[7][..]));
    assert!(!c.passed());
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
            match fields(kind).iter().find(|f| f.range().contains(&byte)) {
                Some(f) => assert_eq!((field, bytes), (f.name, (f.offset, f.offset + f.width))),
                None => {
                    assert!(reserved(kind).iter().any(|r| r.contains(&byte)));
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

// @spec NC-GYM-CARD-PROOF-228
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

// @spec NC-GYM-CARD-PROOF-228
#[test]
fn control_records_are_not_addressed_to_slot_0_although_their_domain_id_is_0() {
    let mut run = FakeRun::of(&stream());
    run.slot(7, 0)[28] = 1;
    let c = compare(&mut run, All);
    let Some(Difference::Slot { slot, field, addressed, .. }) = &c.difference else { panic!("{c:?}") };
    assert_eq!((*slot, *field, addressed.as_slice()), (0, "recon_breaks", &[][..]));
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

// @spec NC-GYM-CARD-PROOF-218
#[test]
fn an_image_with_fewer_or_more_slots_than_the_model_does_not_pass() {
    for slots in [SLOTS - 1, SLOTS + 1] {
        let mut run = FakeRun::of(&stream());
        run.images.get_mut(&3).unwrap().as_mut().ok().unwrap().slots.resize(slots as usize * 64, 0);
        let c = compare(&mut run, All);
        assert!(matches!(c.difference, Some(Difference::BadImage { epoch_id: 3, .. })), "{slots} slots: {c:?}");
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

// FORK: PROOF-474 read literally trusts the engine's own offset, so a run that lost its last committed record
// and counted accordingly would pass. This test also wants the offset to be the one the oracle predicts.
// @spec NC-GYM-CARD-PROOF-474
#[test]
fn an_offset_that_is_not_the_oracles_count_at_that_barrier_does_not_hide_a_missing_or_extra_record() {
    for (name, committed, position) in [(SinkName::Egress, 2, 6), (SinkName::Dlq, 1, 5)] {
        let mut run = FakeRun::of(&stream());
        run.uncommit(7);
        let line = run.epochs.epochs.last_mut().unwrap();
        *(if name == SinkName::Egress { &mut line.egress } else { &mut line.dlq }) -= 1;
        sink(&mut run, name).truncate((committed - 1) * 128);
        let c = compare(&mut run, Ids(vec![1]));
        let (found, index, engine, oracle, from) = sink_difference(&c);
        assert_eq!((found, index as usize, engine, from), (name, committed - 1, &[][..], Some(position)));
        assert_eq!(oracle, Some(expected(name)[committed - 1]));

        // One record too many, which the oracle writes only after that barrier.
        let mut run = FakeRun::of(&stream());
        run.uncommit(7);
        let line = run.epochs.epochs.last_mut().unwrap();
        *(if name == SinkName::Egress { &mut line.egress } else { &mut line.dlq }) += 1;
        let c = compare(&mut run, Ids(vec![1]));
        assert_eq!((sink_difference(&c).0, sink_difference(&c).1 as usize), (name, committed));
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

// @spec NC-GYM-CARD-PROOF-219
#[test]
fn a_comparison_that_had_nothing_to_compare_does_not_pass() {
    assert!(!Comparison::default().passed());
    for stream in [vec![], vec![data(APPROVED, 1, 5), end()]] {
        for epochs in [All, Last] {
            let mut run = FakeRun::of(&stream);
            let c = compare(&mut run, epochs);
            assert_eq!((c.compared.len(), &c.difference), (0, &None));
            assert!(!c.passed());
        }
    }
    let mut run = FakeRun::of(&stream());
    assert!(!compare(&mut run, Ids(vec![])).passed());
}

// @spec NC-GYM-CARD-PROOF-224
#[test]
fn a_pass_needs_an_epoch_the_sinks_no_epoch_missing_and_no_difference() {
    let good = Comparison { compared: vec![1], not_committed: vec![], sinks_whole: Some(true), trailing_bytes: 0, difference: None };
    assert!(good.passed());
    assert!(!Comparison { compared: vec![], ..good.clone() }.passed());
    assert!(!Comparison { sinks_whole: None, ..good.clone() }.passed());
    assert!(!Comparison { not_committed: vec![2], ..good.clone() }.passed());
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
#[ignore = "needs lane wire"]
fn the_report_decodes_records_with_the_describer_of_the_wire_module() {
    let mut run = FakeRun::of(&stream());
    run.slot(3, 7)[52] = 1;
    let c = compare(&mut run, All);
    assert!(c.render(&run).unwrap().contains("AUTH_RECORD"));
}

// @spec NC-GYM-CARD-PROOF-226
#[test]
#[ignore = "needs lane wire"]
fn the_run_constants_locate_slots_as_the_plan_of_these_tests_does() {
    let params = crate::wire::RunParams { accounts: 2, start_day: 21_184, days: 31, approvals: 4, issuers: 1, run_tag: 1 };
    let constants = RunConstants::new(&params).unwrap();
    assert_eq!(SlotPlan::slot_count(&constants), Plan.slot_count());
    for slot in 0..SLOTS + 2 {
        assert_eq!(SlotPlan::locate(&constants, slot), Plan.locate(slot), "slot {slot}");
    }
    let c = compare_with(&mut FakeModel::new(), &constants, &mut FakeRun::of(&stream()), &All).unwrap();
    assert!(c.passed());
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
#[ignore = "needs lane proof-matrix"]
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

// @spec NC-GYM-CARD-PROOF-231
#[test]
#[ignore = "needs lane proof-kill"]
fn a_case_that_differs_or_compared_nothing_fails_the_suite() {
    let case = OracleCase { id: "short".into(), fixture: "short".into(), seed: None, epochs: All };
    let good = Comparison { compared: vec![1], not_committed: vec![], sinks_whole: Some(true), trailing_bytes: 0, difference: None };
    let differs = Comparison { difference: Some(Difference::StateRoot { epoch_id: 1 }), ..good.clone() };
    let missing = Comparison { not_committed: vec![2], ..good.clone() };
    for (comparison, passes) in [(good, true), (differs, false), (missing, false), (Comparison::default(), false)] {
        let mut report = SuiteReport::new(Suite::Oracle, Scale::Fast);
        judge(&mut report, &case, &comparison);
        assert_eq!((report.cases_passed, report.cases_failed), if passes { (1, 0) } else { (0, 1) }, "{comparison:?}");
        assert_eq!(report.failures.len(), usize::from(!passes));
        assert!(report.failures.iter().all(|f| f.contains("short")), "{:?}", report.failures);
        assert!(!report.assertions.is_empty(), "a judged case is an evaluated assertion");
        assert_eq!(report.passed(), passes);
    }
}
