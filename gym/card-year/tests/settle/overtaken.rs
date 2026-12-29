// lane: settle
//! A payment that a higher number has overtaken, at rules version 3 (`rules-design.md` §5.6): the worked cases T1 to
//! T12 of §10.4 as streams through the operators and `Settlement`, in every partition and over a restart, and what a
//! settlement step makes of the six bytes in which `payments_window` and `payments_owed` lie. The operator alone is
//! tested in `tests/ops/overtaken.rs`. Every number of a case is typed in from the page.
//!
//! `SETTLE` and `AUTH` ids are `NC-GYM-CARD-RULES`, `TICK` ids are `NC-GYM-CARD-ENGINE`, unless spelled out.

use super::fees::{case, Case};
use super::index::{run_with, SHAPES};
use super::payments::assert_holds;
use super::*;
use nanocrick::{OpCtx, StopReason};
use nc_abi::{bytemuck, SavepointHeader};
use nc_gym_card::wire::record::{checkpoint, end_of_stream};
use std::path::Path;

/// Day of January 2028, hour, minute, second.
type Time = (u32, u64, u64, u64);

/// A payment: its time, number and cents; then `payments_window`, `payments_owed` and `payment_next` directly after it.
type Paid = (Time, u16, i64, [i128; 3]);

/// The hour of a TICK, by day of January 2028; then `cycle_payments`, `posted_balance`, `payments_owed`, `past_due` and
/// `cycle_late_fee` after it.
type Credited = (u32, u64, [i128; 5]);

/// One case of §10.4.
struct Overtaken {
    purchase: u32,
    paid: &'static [Paid],
    credited: &'static [Credited],
    /// `payments`, `late_fee`, `new_balance`, `minimum_due` and `flags` of S1.
    s1: [i128; 5],
    /// `payments_owed`, `payment_next`, `past_due`, `cycle_late_fee` and `posted_balance` after the last TICK.
    end: [i128; 5],
}

const T1: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[((10, 12, 10, 0), 1, 1_000, [1_000, 1, 2]), ((10, 12, 20, 0), 0, 6_000, [7_000, 0, 2])],
    credited: &[(10, 13, [7_000, 593_000, 0, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [0, 2, 1, 3_000, 596_000],
};
const T2: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 6, 1_000, [1_000, 31, 7]),
        ((10, 12, 20, 0), 5, 2_000, [3_000, 30, 7]),
        ((10, 12, 30, 0), 1, 4_000, [7_000, 14, 7]),
        ((10, 12, 40, 0), 0, 8_000, [7_000, 14, 7]),
    ],
    credited: &[(10, 13, [7_000, 593_000, 14, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [14, 7, 1, 3_000, 596_000],
};
const T3A: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 9, 1_000, [1_000, 31, 10]),
        ((10, 12, 20, 0), 15, 2_000, [3_000, 31, 16]),
        ((10, 12, 30, 0), 10, 4_000, [7_000, 15, 16]),
    ],
    credited: &[(10, 13, [7_000, 593_000, 15, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [15, 16, 1, 3_000, 596_000],
};
const T3B: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 9, 1_000, [1_000, 31, 10]),
        ((10, 12, 20, 0), 16, 2_000, [3_000, 31, 17]),
        ((10, 12, 30, 0), 10, 4_000, [3_000, 31, 17]),
    ],
    credited: &[(10, 13, [3_000, 597_000, 31, 0, 0])],
    s1: [3_000, 3_000, 600_000, 9_000, 1],
    end: [31, 17, 1, 4_100, 604_100],
};
const T4: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 0, 1_000, [1_000, 0, 1]),
        ((11, 12, 10, 0), 2, 1_000, [1_000, 1, 3]),
        ((12, 12, 10, 0), 3, 1_000, [1_000, 2, 4]),
        ((13, 12, 10, 0), 4, 1_000, [1_000, 4, 5]),
        ((14, 12, 10, 0), 5, 1_000, [1_000, 8, 6]),
        ((15, 12, 10, 0), 6, 1_000, [1_000, 16, 7]),
        ((16, 12, 10, 0), 7, 1_000, [1_000, 0, 8]),
    ],
    credited: &[
        (10, 13, [1_000, 599_000, 0, 0, 0]),
        (11, 13, [2_000, 598_000, 1, 0, 0]),
        (12, 13, [3_000, 597_000, 2, 0, 0]),
        (13, 13, [4_000, 596_000, 4, 0, 0]),
        (14, 13, [5_000, 595_000, 8, 0, 0]),
        (15, 13, [6_000, 594_000, 16, 0, 0]),
        (16, 13, [7_000, 593_000, 0, 0, 0]),
    ],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [0, 8, 1, 3_000, 596_000],
};
const T5: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 0, 1_000, [1_000, 0, 1]),
        ((10, 12, 11, 0), 2, 2_000, [3_000, 1, 3]),
        ((10, 12, 12, 0), 5, 4_000, [7_000, 11, 6]),
        ((10, 12, 13, 0), 1, 8_000, [15_000, 3, 6]),
        ((10, 12, 14, 0), 4, 16_000, [31_000, 2, 6]),
        ((10, 12, 15, 0), 3, 32_000, [63_000, 0, 6]),
    ],
    credited: &[(10, 13, [63_000, 537_000, 0, 0, 0])],
    s1: [63_000, 0, 537_000, 5_370, 0],
    end: [0, 6, 1, 3_000, 540_000],
};
const T6A: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[((10, 12, 10, 0), 1, 1_000, [1_000, 1, 2]), ((24, 23, 59, 59), 0, 6_000, [6_000, 0, 2])],
    credited: &[(10, 13, [1_000, 599_000, 1, 0, 0]), (25, 0, [7_000, 593_000, 0, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [0, 2, 1, 3_000, 596_000],
};
const T6B: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[((10, 12, 10, 0), 1, 1_000, [1_000, 1, 2]), ((25, 0, 0, 1), 0, 6_000, [6_000, 0, 2])],
    credited: &[(10, 13, [1_000, 599_000, 1, 0, 0]), (25, 0, [1_000, 602_000, 1, 1, 3_000]), (25, 1, [7_000, 596_000, 0, 1, 3_000])],
    s1: [7_000, 3_000, 596_000, 8_960, 1],
    end: [0, 2, 1, 4_100, 600_100],
};
const T7: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[((10, 12, 10, 0), 1, 1_000, [1_000, 1, 2]), ((11, 9, 10, 0), 0, 6_000, [6_000, 0, 2])],
    credited: &[(10, 13, [1_000, 599_000, 1, 0, 0]), (11, 9, [1_000, 599_000, 1, 0, 0]), (11, 10, [7_000, 593_000, 0, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [0, 2, 1, 3_000, 596_000],
};
const T8: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[((11, 0, 0, 0), 1, 1_000, [1_000, 1, 2]), ((11, 0, 30, 0), 0, 6_000, [7_000, 0, 2])],
    credited: &[(11, 1, [7_000, 593_000, 0, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [0, 2, 1, 3_000, 596_000],
};
const T9A: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 2, 1_000, [1_000, 3, 3]),
        ((10, 12, 20, 0), 0, 2_000, [3_000, 1, 3]),
        ((10, 12, 30, 0), 1, 3_000, [6_000, 0, 3]),
    ],
    credited: &[(10, 13, [6_000, 594_000, 0, 0, 0])],
    s1: [6_000, 0, 594_000, 5_940, 0],
    end: [0, 3, 1, 3_000, 597_000],
};
const T9B: Overtaken = Overtaken {
    paid: &[
        ((10, 12, 10, 0), 2, 1_000, [1_000, 3, 3]),
        ((10, 12, 20, 0), 1, 3_000, [4_000, 2, 3]),
        ((10, 12, 30, 0), 0, 2_000, [6_000, 0, 3]),
    ],
    ..T9A
};
const T10: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 1, 1_000, [1_000, 1, 2]),
        ((10, 12, 20, 0), 0, 6_000, [7_000, 0, 2]),
        ((10, 12, 30, 0), 0, 6_000, [7_000, 0, 2]),
        ((10, 12, 40, 0), 0, 9_000, [7_000, 0, 2]),
        ((10, 12, 50, 0), 1, 1_000, [7_000, 0, 2]),
    ],
    credited: &[(10, 13, [7_000, 593_000, 0, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [0, 2, 1, 3_000, 596_000],
};
const T11: Overtaken = Overtaken {
    purchase: 600_000,
    paid: &[
        ((10, 12, 10, 0), 65_534, 1_000, [1_000, 31, 65_535]),
        ((10, 12, 20, 0), 65_533, 2_000, [3_000, 30, 65_535]),
        ((10, 12, 30, 0), 65_529, 4_000, [7_000, 14, 65_535]),
        ((10, 12, 40, 0), 65_528, 8_000, [7_000, 14, 65_535]),
    ],
    credited: &[(10, 13, [7_000, 593_000, 14, 0, 0])],
    s1: [7_000, 0, 593_000, 5_930, 0],
    end: [14, 65_535, 1, 3_000, 596_000],
};
const T12: Overtaken = Overtaken {
    purchase: 30_000,
    paid: &[
        ((10, 12, 10, 0), 5, 2_500, [2_500, 31, 6]),
        ((10, 12, 20, 0), 3, 1_000, [3_500, 29, 6]),
        ((10, 12, 30, 0), 4, 1_000, [4_500, 28, 6]),
    ],
    credited: &[(10, 13, [4_500, 25_500, 28, 0, 0])],
    s1: [4_500, 0, 25_500, 2_500, 0],
    end: [28, 6, 1, 2_500, 28_000],
};

const CASES: [(&str, Overtaken); 15] = [
    ("T1", T1),
    ("T2", T2),
    ("T3a", T3A),
    ("T3b", T3B),
    ("T4", T4),
    ("T5", T5),
    ("T6a", T6A),
    ("T6b", T6B),
    ("T7", T7),
    ("T8", T8),
    ("T9a", T9A),
    ("T9b", T9B),
    ("T10", T10),
    ("T11", T11),
    ("T12", T12),
];

fn time((day, hour, minute, second): Time) -> u64 {
    at(date(2028, 1, day), hour) + (60 * minute + second) * SECOND_NS
}

impl Overtaken {
    fn case(&self) -> Case {
        Case {
            numbered: self.paid.iter().map(|&(t, number, cents, _)| (time(t), number, cents)).collect(),
            // T8 alone has a payment on the second of a TICK.
            before_checkpoint: true,
            ..case(60, self.purchase)
        }
    }

    /// The case at version 3: by hand, record by record, against the page; then through the engine.
    fn holds(&self) {
        let case = self.case();
        let r = case.run();
        let (records, epochs) = case.records(&r);
        let tables = by_hand(&r, &records);
        let l = r.ledger(0);

        let payments: Vec<usize> = (0..records.len()).filter(|&i| records[i].category_code == 5).collect();
        assert_eq!(payments.len(), self.paid.len());
        for (&i, &(_, number, _, [window, owed, next])) in payments.iter().zip(self.paid) {
            println!("after payment {number}");
            assert_holds(&r, &tables[i], &[(l, "payments_window", window), (l, "payments_owed", owed), (l, "payment_next", next)]);
        }
        let after_tick = |ts| (0..records.len()).find(|&i| is_tick(&records[i]) && records[i].timestamp_ns == ts).map(|i| &tables[i]).expect("a TICK");
        for &(day, hour, [credited, balance, owed, past_due, fee]) in self.credited {
            println!("after the TICK of {day} January, {hour}:00");
            let names = ["payments_window", "cycle_payments", "posted_balance", "payments_owed", "past_due", "cycle_late_fee"];
            let want: Vec<Change> = names.into_iter().zip([0, credited, balance, owed, past_due, fee]).map(|(name, v)| (l, name, v)).collect();
            assert_holds(&r, after_tick(time((day, hour, 0, 0))), &want);
        }
        let end = after_tick(at(JAN_1 + 60, 0));
        let (s0, s1) = (r.statement(0, 0), r.statement(0, 1));
        let minimum = if self.purchase == 30_000 { 2_500 } else { 6_000 };
        assert_holds(&r, end, &[(s0, "new_balance", self.purchase.into()), (s0, "minimum_due", minimum), (s0, "due_day", 21_207), (s0, "late_fee", 0), (s0, "flags", 0)]);
        let names = ["payments", "late_fee", "new_balance", "minimum_due", "flags"];
        let want: Vec<Change> = names.into_iter().zip(self.s1).map(|(name, v)| (s1, name, v)).collect();
        assert_holds(&r, after_tick(at(date(2028, 2, 2), 0)), &want);
        assert_holds(&r, end, &want);
        let names = ["payments_owed", "payment_next", "past_due", "cycle_late_fee", "posted_balance"];
        let want: Vec<Change> = names.into_iter().zip(self.end).map(|(name, v)| (l, name, v)).collect();
        assert_holds(&r, end, &want);
        assert_holds(&r, end, &[(l, "payments_window", 0), (l, "cycle_payments", 0), (r.auth(0), "open_to_buy", 1_000_000 - self.end[4])]);

        let ticks: Vec<_> = (0..records.len()).filter(|&i| is_tick(&records[i])).map(|i| (records[i].timestamp_ns, tables[i].clone())).collect();
        for shape in SHAPES {
            let got = run_with(&r, &SimWorld::new(), &records, epochs.clone(), true, shape, None);
            assert!(got.tables == ticks, "{shape:?}: a table after a TICK differs from the one made by hand");
            // Version 4 takes payments as version 3 does; no hold here reaches its term.
            let fourth = run_with(&case.run().with_hold_days(3_660), &SimWorld::new(), &records, epochs.clone(), true, shape, None);
            assert!(fourth.tables == ticks && fourth.sinks == got.sinks, "{shape:?}: version 4 differs from version 3");
            assert_eq!((got.sinks[0].len(), got.sinks[1].len()), (1, 0), "{shape:?}: one decision and no dead letter");
        }
    }
}

fn is_tick(r: &WireRecord) -> bool {
    r.status_flag == 0xFC
}

/// The table after each record, made by calls of the operators and of `Settlement` one after the other.
fn by_hand(r: &Run, records: &[WireRecord]) -> Vec<Vec<u8>> {
    let table = StateTable::new(r.table.slot_count());
    let (mut chain, mut settlement) = (nc_gym_card::ops::chain(&r.constants), Settlement::new(r.constants));
    records
        .iter()
        .map(|record| {
            if is_tick(record) {
                settlement.on_tick(record.sequence_id, record.timestamp_ns, &table);
            } else if record.category_code != 0 {
                let (mut record, slot) = (*record, record.domain_id);
                for (k, op) in (0..).zip(chain.iter_mut()) {
                    let ctx = OpCtx { epoch_id: 0, op_index: k, op_count: 3, abi_version: 1, _reserved: 0 };
                    if op.apply(&ctx, &mut record, table.slot(slot)) != nanocrick::PASS {
                        assert!(k == 2, "every record is accepted");
                    }
                }
            }
            table.as_bytes().to_vec()
        })
        .collect()
}

macro_rules! cases {
    ($($(#[$note:meta])* $name:ident $case:ident;)*) => { $( $(#[$note])* #[test] fn $name() { $case.holds(); } )* };
}

cases! {
    // @spec NC-GYM-CARD-RULES-AUTH-058
    t1_a_payment_one_place_behind_is_credited T1;
    // @spec NC-GYM-CARD-RULES-AUTH-059, NC-GYM-CARD-RULES-AUTH-074
    t2_five_numbers_behind_are_reached_and_the_sixth_is_lost T2;
    // @spec NC-GYM-CARD-RULES-AUTH-060
    t3a_the_reach_counts_numbers_and_not_payments T3A;
    // @spec NC-GYM-CARD-RULES-AUTH-061, NC-GYM-CARD-RULES-AUTH-074
    t3b_one_number_more_and_the_payment_is_lost_and_the_minimum_missed T3B;
    // @spec NC-GYM-CARD-RULES-AUTH-062
    t4_a_number_that_never_comes_moves_out_of_reach T4;
    // @spec NC-GYM-CARD-RULES-AUTH-063
    t5_gaps_of_different_age_are_filled_in_any_order T5;
    // @spec NC-GYM-CARD-RULES-AUTH-064
    t6a_an_overtaken_payment_in_time_avoids_the_fee T6A;
    // @spec NC-GYM-CARD-RULES-AUTH-065, NC-GYM-CARD-RULES-SETTLE-075, NC-GYM-CARD-RULES-SETTLE-093
    t6b_an_overtaken_payment_after_the_due_step_is_credited_and_takes_no_fee_back T6B;
    // @spec NC-GYM-CARD-RULES-AUTH-066, NC-GYM-CARD-RULES-SETTLE-092
    t7_a_number_stays_owed_through_every_step_and_checkpoint_between T7;
    // @spec NC-GYM-CARD-RULES-AUTH-067
    t8_an_overtaken_payment_on_the_other_side_of_a_checkpoint_is_credited T8;
    // @spec NC-GYM-CARD-RULES-AUTH-068
    t9a_two_owed_numbers_come_the_lower_first T9A;
    // @spec NC-GYM-CARD-RULES-AUTH-069
    t9b_two_owed_numbers_come_the_higher_first T9B;
    // @spec NC-GYM-CARD-RULES-AUTH-070, NC-GYM-CARD-RULES-AUTH-073
    t10_no_number_is_taken_twice T10;
    // @spec NC-GYM-CARD-RULES-AUTH-071, NC-GYM-CARD-ENGINE-OPS-052
    t11_the_last_numbers_there_are T11;
    // @spec NC-GYM-CARD-RULES-AUTH-072
    t12_the_numbers_5_3_and_4_in_one_window_are_all_credited T12;
}

/// The streams of T1 and T12 at version 2, where a number below `payment_next` has no effect.
// @spec NC-GYM-CARD-RULES-AUTH-051, NC-GYM-CARD-RULES-AUTH-053
#[test]
fn at_version_2_the_overtaken_payments_of_t1_and_t12_are_lost() {
    // Payments credited, `payment_next`, and `past_due` after the due step.
    for (t, credited, next, past_due) in [(T1, 1_000, 2, 1), (T12, 2_500, 6, 0)] {
        let r = t.case().run().at_version(2);
        let (records, _) = t.case().records(&r);
        let tables = by_hand(&r, &records);
        let due = records.iter().position(|x| is_tick(x) && x.timestamp_ns == at(date(2028, 1, 25), 0)).unwrap();
        let l = r.ledger(0);
        let want = [("payments_window", 0), ("cycle_payments", credited), ("payment_next", next), ("past_due", past_due), ("cycle_late_fee", 0)];
        assert_holds(&r, &tables[due], &want.map(|(name, v)| (l, name, v)));
        assert_holds(&r, &tables[due], &[(l, "posted_balance", i128::from(t.purchase) - credited)]);
    }
}

// ---------------------------------------------------------------------------------------------------------
// CHECKPOINT and restart
// ---------------------------------------------------------------------------------------------------------

/// The slot in the committed image of an epoch.
fn committed(sim: &SimWorld, epoch: u64, slot: u32) -> Vec<u8> {
    let files = ["index.a", "index.b"].map(|x| sim.file(Path::new(x)));
    let of_epoch = |bytes: &Vec<u8>| bytemuck::pod_read_unaligned::<SavepointHeader>(&bytes[..128]).epoch_id == epoch;
    let image = files.into_iter().flatten().find(of_epoch).expect("an image of the epoch");
    image[4_096 + 64 * slot as usize..][..64].to_vec()
}

/// Every case with its only CHECKPOINT directly before or after a payment or a record beside one. The run stops there
/// and another process goes on from the image.
// @spec NC-GYM-CARD-ENGINE-OPS-048, NC-GYM-CARD-ENGINE-OPS-051, NC-GYM-CARD-RULES-AUTH-066, NC-GYM-CARD-RULES-AUTH-067
#[test]
fn a_run_stopped_at_any_checkpoint_near_a_payment_goes_on_as_if_it_had_not_stopped() {
    let mut between = 0;
    for (name, t) in CASES {
        let case = t.case();
        let r = case.run();
        let l = r.ledger(0);
        let mut records = case.records(&r).0;
        records.retain(|x| x.status_flag != 0xFF);
        let payments: Vec<usize> = (0..records.len()).filter(|&i| records[i].category_code == 5).collect();
        // Two TICKs credit and test what the last payment left.
        records.truncate(payments.last().unwrap() + 3);
        let last = records.last().unwrap().timestamp_ns;
        let tables = by_hand(&r, &records);
        let mut places: Vec<usize> = payments.iter().flat_map(|&i| [i - 1, i, i + 1, i + 2]).collect();
        places.sort_unstable();
        places.dedup();
        for place in places {
            let mut stream = records.clone();
            stream.insert(place, checkpoint(1, records[place - 1].timestamp_ns));
            stream.extend([checkpoint(2, last), end_of_stream(last)]);
            let done = records[..place].iter().filter(|x| is_tick(x)).count();
            let want: Vec<_> = (0..records.len()).filter(|&i| is_tick(&records[i])).map(|i| (records[i].timestamp_ns, tables[i].clone())).collect();
            between += u32::from(payments.first().unwrap() < &place && &place <= payments.last().unwrap());
            for shape in [SHAPES[0], SHAPES[4]] {
                let sim = SimWorld::new();
                let first = run_with(&r, &sim, &stream, vec![1, 2], true, shape, Some(1));
                assert_eq!((first.stop, first.tables.len()), (StopReason::StopAtEpoch(1), done), "{name}, CHECKPOINT at {place}, {shape:?}");
                let image = committed(&sim, 1, l);
                assert_eq!(image, tables[place - 1][l as usize * 64..][..64], "{name}, CHECKPOINT at {place}, {shape:?}: the image");
                let rest = run_with(&r, &sim, &stream, vec![2], true, shape, None);
                assert_eq!(rest.stop, StopReason::EndOfStream);
                assert!(rest.tables[..] == want[done..], "{name}, CHECKPOINT at {place}, {shape:?}: a table of the resumed run");
                assert!(rest.sinks[1].is_empty());
                assert_eq!(committed(&sim, 2, l), tables.last().unwrap()[l as usize * 64..][..64], "{name}, CHECKPOINT at {place}, {shape:?}");
            }
        }
    }
    assert!(between > 30, "{between} CHECKPOINTs lie between two payments");
}

/// The bytes the page gives for the savepoint of T8.
// @spec NC-GYM-CARD-RULES-WIRE-148, NC-GYM-CARD-RULES-AUTH-067, NC-GYM-CARD-ENGINE-OPS-048
#[test]
fn the_savepoint_of_t8_holds_the_window_and_the_owed_number_in_the_bytes_of_the_page() {
    let case = T8.case();
    let r = case.run();
    let (records, _) = case.records(&r);
    // The CHECKPOINT of 11 January is the eleventh.
    for shape in SHAPES {
        let sim = SimWorld::new();
        run_with(&r, &sim, &records, (1..=61).collect(), true, shape, Some(11));
        let slot = committed(&sim, 11, r.ledger(0));
        assert_eq!(slot[32..40], [0xE8, 0x03, 0, 0, 0, 0x08, 2, 0], "{shape:?}");
    }
}

// ---------------------------------------------------------------------------------------------------------
// The settlement step alone
// ---------------------------------------------------------------------------------------------------------

/// Two accounts at version 3 whose first statement is cut and paid, on 10 January.
fn settled() -> Run {
    let r = Run::new(2, JAN_1, 60, 4).with_fees(3_000, 4_100);
    r.set_all(&[(WORLD, "run_tag", TAG as i128), (WORLD, "last_settle_ns", at(date(2028, 1, 10), 0).into())]);
    for a in 0..2 {
        r.open(a, 1_000_000, 1);
        r.set_all(&[(r.auth(a), "open_to_buy", 400_000), (r.ledger(a), "posted_balance", 600_000), (r.ledger(a), "cycles_closed", 1)]);
        let s = r.statement(a, 0);
        r.set_all(&[(s, "new_balance", 600_000), (s, "minimum_due", 6_000), (s, "due_day", 21_207), (s, "status", 1)]);
    }
    r
}

/// A step that took all 48 bits for money would credit 2^43 cents for the nearest owed number alone.
// @spec NC-GYM-CARD-ENGINE-TICK-029, NC-GYM-CARD-ENGINE-TICK-030, NC-GYM-CARD-RULES-SETTLE-092, NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn a_step_credits_43_bits_as_money_and_takes_no_owed_number_for_cents() {
    for owed in 0..32 {
        for window in [0, 1, 1_000, 99_999_999, 1 << 42, (1 << 43) - 1] {
            let r = settled();
            let l = r.ledger(1);
            r.set_all(&[(l, "payments_owed", owed), (l, "payments_window", window), (l, "payment_next", 40)]);
            let paid = [(l, "payments_window", 0), (l, "cycle_payments", window), (l, "posted_balance", 600_000 - window), (r.auth(1), "open_to_buy", 400_000 + window)];
            r.settles(at(date(2028, 1, 10), 1), &paid);
            assert_eq!((r.get(l, "payments_owed"), r.get(l, "payment_next")), (owed, 40));
        }
    }
}

/// The due step of a missed minimum, the close of a cycle, both in one step, and an ignored TICK.
// @spec NC-GYM-CARD-ENGINE-TICK-030, NC-GYM-CARD-RULES-SETTLE-092
#[test]
fn owed_numbers_survive_a_due_test_a_cycle_close_and_an_ignored_tick() {
    let (due, close) = (at(date(2028, 1, 25), 0), at(date(2028, 2, 2), 0));
    for owed in 0..32 {
        for window in [0, 1_000] {
            let r = settled();
            for (a, owed) in [(0, owed), (1, 31 - owed)] {
                r.set_all(&[(r.ledger(a), "payments_owed", owed), (r.ledger(a), "payments_window", window), (r.ledger(a), "payment_next", 9)]);
            }
            let both = r.copy().with_fees(3_000, 4_100);
            r.tick(due);
            assert_eq!([r.get(r.ledger(0), "past_due"), r.get(r.ledger(0), "cycle_late_fee")], [1, 3_000]);
            r.ignores(due);
            r.ignores(at(JAN_1 + 60, 1));
            r.tick(close);
            both.tick(close);
            for r in [r, both] {
                for (a, owed) in [(0, owed), (1, 31 - owed)] {
                    let (l, s) = (r.ledger(a), r.statement(a, 1));
                    let names = ["payments_window", "payments_owed", "payment_next", "cycles_closed", "posted_balance"];
                    assert_eq!(names.map(|n| r.get(l, n)), [0, owed, 9, 2, 603_000 - window]);
                    assert_eq!(["payments", "late_fee", "new_balance"].map(|n| r.get(s, n)), [window, 3_000, 603_000 - window]);
                }
            }
        }
    }
}
