// lane: world-mutate
//! The edits of the mutation kinds: the columns "Edit" and "Draws after the target" of `world-design.md` §8.3.

use super::targets::{Index, Target};
use super::MutationKind;
use crate::wire::record::{classify, from_bytes, reseal, to_bytes};
use crate::wire::{Leg, LegPayload, PaymentPayload, RecordClass, RecordKind, LAYOUT_ID, MAX_AMOUNT};
use crate::world::draw::Draws;
use crate::world::RecordCounts;
use nanocrick::WireRecord;
use nc_abi::status;
use std::collections::BTreeMap;

/// `CRC_PRESENT` as a bit of the record: bit 0 of byte 44.
const CRC_PRESENT_BIT: usize = 352;
/// The copies of `payment_flood`: this many of the greatest amount do not fit in 32 bits.
pub(super) const FLOOD: u16 = 43;

/// A record of the mutated stream, with the class it is counted under (§6.2).
type Placed = (RecordClass, WireRecord);

/// The edits collected so far, by base position. The base itself stays as it is.
pub(super) struct Edits<'a> {
    index: &'a Index<'a>,
    /// What stands at a base position instead of its record.
    places: BTreeMap<usize, Vec<Placed>>,
    /// What was inserted directly before a base position, in the order of the applications.
    gaps: BTreeMap<usize, Vec<Placed>>,
}

impl<'a> Edits<'a> {
    pub(super) fn new(index: &'a Index<'a>) -> Edits<'a> {
        Edits { index, places: BTreeMap::new(), gaps: BTreeMap::new() }
    }

    fn base(&self, at: usize) -> Placed {
        let record = self.index.base[at];
        (classify(&record, self.index.plan.rules_version()), record)
    }
    fn message(&self, first: usize) -> Vec<Placed> {
        (first..first + self.index.legs(first)).map(|at| self.base(at)).collect()
    }
    /// Puts these records in the place of the one at `at`.
    fn place(&mut self, at: usize, records: Vec<Placed>) {
        self.places.insert(at, records);
    }
    /// Inserts directly before the base record at `at`, behind what earlier applications inserted there.
    // @spec NC-GYM-CARD-WORLD-142
    fn insert_before(&mut self, at: usize, records: Vec<Placed>) {
        self.gaps.entry(at).or_default().extend(records);
    }
    /// Changes the record at `at` and leaves its CRC as it was.
    fn damage(&mut self, at: usize, edit: impl FnOnce(&mut WireRecord)) {
        let (class, mut record) = self.base(at);
        edit(&mut record);
        self.place(at, vec![(class, record)]);
    }
    /// Changes the record at `at` and gives it a valid CRC.
    // @spec NC-GYM-CARD-WORLD-143
    fn change(&mut self, at: usize, edit: impl FnOnce(&mut WireRecord)) {
        self.damage(at, |r| {
            edit(r);
            reseal(r);
        });
    }
    /// Changes every leg of a message.
    fn change_all(&mut self, first: usize, edit: impl Fn(&mut WireRecord)) {
        for at in first..first + self.index.legs(first) {
            self.change(at, &edit);
        }
    }
    /// Gives the request at `first` another approval slot: in both payloads, and as the address of its
    /// `AUTH_RECORD` leg.
    fn renumber(&mut self, first: usize, slot: u32) {
        self.change(first, |r| LegPayload(&mut r.payload).set_approval_slot(slot));
        self.change(first + 1, |r| {
            LegPayload(&mut r.payload).set_approval_slot(slot);
            r.domain_id = slot;
        });
    }

    fn set_payment_number(&mut self, at: usize, number: u16) {
        self.change(at, |r| PaymentPayload(&mut r.payload).set_payment_number(number));
    }
    /// Moves the record at `at`, contents unchanged, to directly before the base record at `to`.
    fn move_before(&mut self, to: usize, at: usize) {
        self.insert_before(to, vec![self.base(at)]);
        self.place(at, Vec::new());
    }

    /// Applies one kind to a target nothing has touched yet. `draws` has made its first draw.
    pub(super) fn apply(&mut self, kind: MutationKind, target: Target, draws: &mut Draws) {
        use MutationKind as K;
        let index = self.index;
        let plan = &index.plan;
        let at = target.position;
        let leg = Leg::read(&index.base[at]);
        let drawn_leg = |draws: &mut Draws| at + draws.below(index.legs(at) as u64) as usize;
        // Used for requests and payments only, whose payloads both begin with the `account_slot` that the index
        // has checked.
        let account = leg.account_slot.wrapping_sub(1);
        let other_account = |draws: &mut Draws| {
            let v = draws.below(u64::from(plan.accounts()).wrapping_sub(1)) as u32;
            if v < account { v } else { v.wrapping_add(1) }
        };
        let payment_number = |at: usize| PaymentPayload(&index.base[at].payload).payment_number();
        match kind {
            // @spec NC-GYM-CARD-WORLD-152
            K::DuplicateLeg => {
                let at = drawn_leg(draws);
                self.place(at, vec![self.base(at); 2]);
            }
            // @spec NC-GYM-CARD-WORLD-153
            K::DuplicateMessage => self.insert_before(index.next_tick(at) + 1, self.message(at)),
            // @spec NC-GYM-CARD-WORLD-154
            K::DropLeg => self.place(drawn_leg(draws), Vec::new()),
            // @spec NC-GYM-CARD-WORLD-155
            K::SwapLegs => {
                self.place(at, vec![self.base(at + 1)]);
                self.place(at + 1, vec![self.base(at)]);
            }
            // @spec NC-GYM-CARD-WORLD-156
            K::SwapMessages => {
                let partner = target.partner.unwrap_or(at);
                for (here, message) in [(at, partner), (partner, at)] {
                    for leg in here..here + index.legs(here) {
                        self.place(leg, Vec::new());
                    }
                    self.place(here, self.message(message));
                }
            }
            // @spec NC-GYM-CARD-WORLD-157
            K::SplitByTick => {
                self.insert_before(index.next_tick(at) + 1, vec![self.base(at + 1)]);
                self.place(at + 1, Vec::new());
            }
            // @spec NC-GYM-CARD-WORLD-158
            K::SplitByCheckpoint => {
                let checkpoint = index.next_checkpoint(index.next_tick(at));
                self.insert_before(checkpoint + 1, vec![self.base(at + 1)]);
                self.place(at + 1, Vec::new());
            }
            // @spec NC-GYM-CARD-WORLD-159, NC-GYM-CARD-WORLD-160, NC-GYM-CARD-WORLD-161
            K::CorruptRecord | K::CorruptTick | K::CorruptCheckpoint => {
                let v = draws.below(1_023) as usize;
                let bit = if v < CRC_PRESENT_BIT { v } else { v + 1 };
                self.damage(at, |r| {
                    let mut bytes = *to_bytes(r);
                    bytes[bit / 8] ^= 1 << (bit % 8);
                    *r = from_bytes(&bytes);
                });
            }
            // @spec NC-GYM-CARD-WORLD-162
            K::ClearCrcFlag => self.damage(at, |r| {
                r.record_flags = 0;
                r.record_crc32 = 0;
            }),
            // @spec NC-GYM-CARD-WORLD-163, NC-GYM-CARD-WORLD-294
            K::AmountOutOfRange | K::PaymentAmountOutOfRange => {
                let amount = offer(draws, [0, -1, MAX_AMOUNT + 1, i64::MAX, i64::MIN]);
                self.change_all(at, |r| r.primary_value = amount);
            }
            // @spec NC-GYM-CARD-WORLD-164
            K::UnknownKind => {
                let at = drawn_leg(draws);
                let above = RecordKind::all(plan.rules_version()).last().map_or(1, |highest| highest.code() + 1);
                let code = offer(draws, [0, above, u16::MAX]);
                self.change(at, |r| r.category_code = code);
            }
            // @spec NC-GYM-CARD-WORLD-165
            K::WrongSlotKind => {
                let at = drawn_leg(draws);
                let right = match RecordKind::from_code(index.base[at].category_code, plan.rules_version()) {
                    Some(kind) => plan.slots(kind.addressed_to()),
                    None => 0..0,
                };
                let number = right.end.wrapping_sub(right.start);
                let v = draws.below(plan.slot_count().wrapping_sub(number));
                let slot = if v < right.start { v } else { v.wrapping_add(number) };
                self.change(at, |r| r.domain_id = slot as u32);
            }
            // @spec NC-GYM-CARD-WORLD-166
            K::SlotOutOfPlan => {
                let at = drawn_leg(draws);
                let slot = offer(draws, [plan.slot_count() as u32, u32::MAX]);
                self.change(at, |r| r.domain_id = slot);
            }
            // @spec NC-GYM-CARD-WORLD-167
            K::WrongAccount => {
                let slot = plan.auth(other_account(draws));
                self.change(at, |r| r.domain_id = slot);
            }
            // @spec NC-GYM-CARD-WORLD-168
            K::RequestNumberRepeated => self.renumber(at, leg.approval_slot.wrapping_sub(1)),
            // @spec NC-GYM-CARD-WORLD-169
            K::RequestNumberBeyondLog => {
                self.renumber(at, leg.approval_slot.wrapping_add(16).wrapping_add(draws.below(16) as u32));
            }
            // @spec NC-GYM-CARD-WORLD-170
            K::RequestNumberForeign => {
                let request = leg.approval_slot.wrapping_sub(plan.approval(account, 0));
                self.renumber(at, plan.approval(other_account(draws), request));
            }
            // @spec NC-GYM-CARD-WORLD-171
            K::OrphanClearing => {
                let tick = index.next_tick(at);
                let orphan = Leg { timestamp_ns: index.base[tick].timestamp_ns, ..leg }.clearing();
                self.insert_before(tick + 1, vec![(RecordClass::Data(RecordKind::Clearing), orphan)]);
            }
            // @spec NC-GYM-CARD-WORLD-172
            K::EarlyClearing => {
                self.move_before(target.partner.unwrap_or(at), at);
            }
            // @spec NC-GYM-CARD-WORLD-173, NC-GYM-CARD-WORLD-296, NC-GYM-CARD-WORLD-451
            K::BadTimestamp | K::PaymentBadTimestamp | K::LimitBadTimestamp => {
                let time = offer(draws, [0, plan.open_ns().wrapping_sub(1), plan.end_ns(), u64::MAX]);
                self.change_all(at, |r| r.timestamp_ns = time);
            }
            // @spec NC-GYM-CARD-WORLD-174
            K::StatusAlert => self.change(at, |r| r.status_flag = status::ALERT),
            // @spec NC-GYM-CARD-WORLD-175
            K::StatusPoison => self.change(at, |r| r.status_flag = status::POISON),
            // @spec NC-GYM-CARD-WORLD-176
            K::StatusUnknown => {
                let flag = offer(draws, [0x00, 0x7F, 0xFD]);
                self.change(at, |r| r.status_flag = flag);
            }
            // @spec NC-GYM-CARD-WORLD-177
            K::ReservedNonzero => match draws.below(4) {
                0 => self.change(at, |r| r.record_flags = 0x03),
                1 => self.change(at, |r| r.dlq_op_index = 1),
                2 => self.change(at, |r| r.dlq_reason = 1),
                _ => {
                    let byte = draws.below(16) as usize;
                    self.change(at, |r| r.op_scratch[byte] = 1);
                }
            },
            // @spec NC-GYM-CARD-WORLD-178
            K::LayoutUnknown => {
                let layout = offer(draws, [0x00, 0x06, 0x7F, 0xA1]);
                self.change(at, |r| r.layout_id = layout);
            }
            // @spec NC-GYM-CARD-WORLD-179
            K::LayoutCatalogue => {
                let layout = offer(draws, [1, 2, 3, 4, 5]);
                self.change(at, |r| r.layout_id = layout);
            }
            // @spec NC-GYM-CARD-WORLD-180
            K::CheckpointRepeated => self.insert_before(index.next_tick(at) + 1, vec![self.base(at)]),
            // @spec NC-GYM-CARD-WORLD-181
            K::ControlNonzero => {
                let field = draws.below(6);
                self.change(at, |r| match field {
                    0 => r.domain_id = 1,
                    1 => r.category_code = 1,
                    2 => r.primary_value = 1,
                    3 => r.secondary_value = 1,
                    4 => r.layout_id = LAYOUT_ID,
                    _ => r.payload[0] = 1,
                });
            }
            // @spec NC-GYM-CARD-WORLD-182
            K::WrongIssuer => {
                let issuer = offer(draws, [0, leg.issuer % u16::MAX + 1]);
                self.change_all(at, |r| LegPayload(&mut r.payload).set_issuer(issuer));
            }
            // @spec NC-GYM-CARD-WORLD-183
            K::ClearingAboveApproval => {
                let more = 1 + draws.below(100) as i64;
                self.change(at, |r| r.primary_value = r.primary_value.wrapping_add(more));
            }
            // @spec NC-GYM-CARD-WORLD-184
            K::DropOpening => self.place(at, Vec::new()),
            // @spec NC-GYM-CARD-WORLD-290
            K::PaymentRepeated => self.insert_before(index.next_tick(at) + 1, vec![self.base(at)]),
            // @spec NC-GYM-CARD-WORLD-291
            K::PaymentNumbersExchanged => {
                let next = target.partner.unwrap_or(at);
                self.set_payment_number(at, payment_number(next));
                self.set_payment_number(next, payment_number(at));
            }
            // @spec NC-GYM-CARD-WORLD-292
            K::PaymentNumberAhead => {
                let ahead = 1 + draws.below(16) as u16;
                self.set_payment_number(at, payment_number(at).wrapping_add(ahead));
            }
            // @spec NC-GYM-CARD-WORLD-293
            K::PaymentNumberUnusable => self.set_payment_number(at, u16::MAX),
            // @spec NC-GYM-CARD-WORLD-295
            K::PaymentWrongAccount => {
                let slot = plan.ledger(other_account(draws));
                self.change(at, |r| r.domain_id = slot);
            }
            // @spec NC-GYM-CARD-WORLD-297
            K::PaymentAfterTick => self.move_before(index.next_tick(at) + 1, at),
            // @spec NC-GYM-CARD-WORLD-298
            K::PaymentBeforeOpening => self.move_before(target.partner.unwrap_or(at), at),
            // @spec NC-GYM-CARD-WORLD-299
            K::PaymentWithoutOpening => self.place(target.partner.unwrap_or(at), Vec::new()),
            // @spec NC-GYM-CARD-WORLD-300
            K::PaymentBeforeStatement => self.move_before(index.first_checkpoint() + 1, at),
            // @spec NC-GYM-CARD-WORLD-390
            K::ClearingAfterExpiry => {
                // Every target has this TICK: that is what makes it one.
                if let Some(tick) = index.expiry_tick(at) {
                    self.move_before(tick + 1, at);
                }
            }
            // @spec NC-GYM-CARD-WORLD-448
            K::LimitRepeated => self.insert_before(index.next_tick(at) + 1, vec![self.base(at)]),
            // @spec NC-GYM-CARD-WORLD-449
            K::LimitChanged => {
                let (class, mut limit) = self.base(at);
                let v = draws.below(65_534) as i64;
                limit.primary_value = if v + 1 < limit.primary_value { v + 1 } else { v + 2 };
                reseal(&mut limit);
                self.insert_before(index.next_tick(at) + 1, vec![(class, limit)]);
            }
            // @spec NC-GYM-CARD-WORLD-450
            K::LimitOutOfRange => {
                let amount = offer(draws, [0, -1, 65_536, i64::MAX, i64::MIN]);
                self.change(at, |r| r.primary_value = amount);
            }
            // @spec NC-GYM-CARD-WORLD-452
            K::LimitPayloadNonzero => {
                let byte = draws.below(64) as usize;
                self.change(at, |r| r.payload[byte] = 1);
            }
            // @spec NC-GYM-CARD-WORLD-453
            K::LimitBeforeOpening => self.move_before(target.partner.unwrap_or(at), at),
            // @spec NC-GYM-CARD-WORLD-454
            K::RequestRepeatedAfterLimit => {
                self.insert_before(index.next_tick(at) + 1, self.message(target.partner.unwrap_or(at)));
            }
            // @spec NC-GYM-CARD-WORLD-301
            K::PaymentFlood => {
                let (class, payment) = self.base(at);
                let copy = |i: u16| {
                    let mut r = payment;
                    r.primary_value = MAX_AMOUNT;
                    PaymentPayload(&mut r.payload).set_payment_number(payment_number(at).wrapping_add(i));
                    reseal(&mut r);
                    (class, r)
                };
                self.insert_before(at + 1, (1..=FLOOD).map(copy).collect());
            }
        }
    }

    /// The mutated stream and its `records_…` counts.
    // @spec NC-GYM-CARD-WORLD-149
    pub(super) fn finish(mut self) -> (Vec<WireRecord>, RecordCounts) {
        let mut records = Vec::with_capacity(self.index.base.len());
        let mut counts = RecordCounts::default();
        for at in 0..self.index.base.len() {
            let inserted = self.gaps.remove(&at).unwrap_or_default();
            let place = self.places.remove(&at).unwrap_or_else(|| vec![self.base(at)]);
            for (class, record) in inserted.into_iter().chain(place) {
                counts.add(class);
                records.push(record);
            }
        }
        (records, counts)
    }
}

/// The drawn one of a list of values.
fn offer<T: Copy, const N: usize>(draws: &mut Draws, values: [T; N]) -> T {
    values[draws.below(N as u64) as usize]
}
