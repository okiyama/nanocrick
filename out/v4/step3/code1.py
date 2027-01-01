def edit(path, pairs):
    s=open(path).read()
    for a,b in pairs:
        assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
    open(path,'w').write(s)
edit('src/proof/kills.rs',[
('use super::compare::payments::worked::fee_cases;','use super::compare::payments::expiry::expiry_stream;\nuse super::compare::payments::worked::fee_cases;'),
('''    /// The explicit plans of [`fee_plans`].
    Fees,
''','''    /// The explicit plans of [`fee_plans`].
    Fees,
    /// The explicit plans of [`expiry_plans`].
    Expiries,
'''),
('Schedule::Fees => format!("{}-aimed", self.stream),','Schedule::Fees | Schedule::Expiries => format!("{}-aimed", self.stream),'),
('''/// The last three are the streams of rules version 2. That of version 3, [`FEES`], runs under explicit plans alone.
// @spec NC-GYM-CARD-PROOF-701
const FIRST_SEEDS: [(&str, u64); 8] =
    [("short", 15), ("hostile-short", 116), ("golden", 216), ("hostile", 316), ("slice", 416), ("payments", 516), ("hostile-payments", 616), (YEAR, 716)];
''','''/// The last is the one stream of rules version 4 with seeds, and the three before it are those of version 2. [`FEES`], the
/// stream of version 3, and [`EXPIRIES`] run under explicit plans alone.
// @spec NC-GYM-CARD-PROOF-701
const FIRST_SEEDS: [(&str, u64); 9] = [
    ("short", 15),
    ("hostile-short", 116),
    ("golden", 216),
    ("hostile", 316),
    ("slice", 416),
    ("payments", 516),
    ("hostile-payments", 616),
    (YEAR, 716),
    ("expiry", 816),
];
'''),
('''/// What LEDGER slot 3 holds at the last barrier of F0 (PROOF-1088). The balance is 600,000 and the three fees. The last fee is
/// 4,100 even where the second was charged as a first one; the balance is then 610,100.
const LAST_VALUES: [(&str, i128); 2] = [("cycle_late_fee", 4_100), ("posted_balance", 611_200)];
const LEDGER_OF_F0: u32 = 3;
''','''/// A value that the last barrier of an aimed run holds: the kind and the number of the slot, the field and the value.
type LastValue = (SlotKind, u32, &'static str, i128);
/// What LEDGER slot 3 holds at the last barrier of F0 (PROOF-1088). The balance is 600,000 and the three fees. The last fee is
/// 4,100 even where the second was charged as a first one; the balance is then 610,100.
const LAST_OF_F0: [LastValue; 2] = [(SlotKind::Ledger, 3, "cycle_late_fee", 4_100), (SlotKind::Ledger, 3, "posted_balance", 611_200)];

/// The expiry case with kills around both of its expiries (`proof-design.md` §9.5, `L26-aimed`).
const EXPIRIES: &str = "L26";
/// The epoch of the last commit before the second request of L26, and those whose TICKs, of 9 and of 13 January 2028 at
/// 00:00, end the first hold and the second.
const ONE_HOLD: u64 = 5;
const FIRST_END: u64 = 9;
const SECOND_END: u64 = 13;
/// What the two approvals and the account of L26 hold at the last barrier: each hold expired at the step that had to end it,
/// and released once (PROOF-1224).
const LAST_OF_L26: [LastValue; 5] = [
    (SlotKind::Approval, 7, "state", state::EXPIRED as i128),
    (SlotKind::Approval, 7, "settled_s", 777_600),
    (SlotKind::Approval, 8, "state", state::EXPIRED as i128),
    (SlotKind::Approval, 8, "settled_s", 1_123_200),
    (SlotKind::Ledger, 3, "confirmed_holds", 0),
];
'''),
('''PROOF-620 to PROOF-622, PROOF-725,
/// PROOF-1086).''','''PROOF-620 to PROOF-622, PROOF-725,
/// PROOF-1086, PROOF-1223, PROOF-1227).'''),
('NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1086\npub(crate) fn cases','NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1086, NC-GYM-CARD-PROOF-1223, NC-GYM-CARD-PROOF-1227\npub(crate) fn cases'),
('hostile_payments, year] = FIRST_SEEDS','hostile_payments, year, expiry] = FIRST_SEEDS'),
('''        (year, u32::from(n.year_kills > 0), n.year_kills),
''','''        (year, u32::from(n.year_kills > 0), n.year_kills),
        (expiry, n.expiry_kill_seeds, n.kills_per_run),
'''),
('[(UNCREDITED, Schedule::Uncredited), (FEES, Schedule::Fees)]','[(UNCREDITED, Schedule::Uncredited), (FEES, Schedule::Fees), (EXPIRIES, Schedule::Expiries)]'),
('''pub(crate) fn fee_plans(barriers: &[Barrier]) -> Option<Vec<Plan>> {
    let after = |epoch_id| Some(Kill { class: KillClass::Commit, epoch_id, index: KillIndex::After, cut: Cut::Whole });
    // The TICK of midnight is the record before the CHECKPOINT.
    let tick = |epoch_id| {
        let position = barriers.iter().find(|b| b.epoch_id == epoch_id)?.position.checked_sub(1)?;
        Some(Kill { class: KillClass::Tick, epoch_id, index: KillIndex::At(position), cut: Cut::Whole })
    };
    [after(FIRST_FEE - 1), tick(FIRST_FEE), after(FIRST_FEE), tick(REPEAT_FEE)].into_iter().map(|kill| kill.map(one_at_a_time)).collect()
}
''','''pub(crate) fn fee_plans(barriers: &[Barrier]) -> Option<Vec<Plan>> {
    plans_around(barriers, FIRST_FEE - 1, FIRST_FEE, REPEAT_FEE)
}

/// The explicit plans that kill L26 between an approval and its expiry and on both sides of an expiry: right after the last
/// commit before the second request, when the TICK that ends the first hold has returned, right after its commit, and when
/// the TICK that ends the second has returned. `None` for a list without those barriers.
// @spec NC-GYM-CARD-PROOF-1223
pub(crate) fn expiry_plans(barriers: &[Barrier]) -> Option<Vec<Plan>> {
    plans_around(barriers, ONE_HOLD, FIRST_END, SECOND_END)
}

/// Kills right after the commit of epoch `before`, when the TICK of epoch `first` has returned, right after that epoch's
/// commit, and when the TICK of epoch `second` has returned.
fn plans_around(barriers: &[Barrier], before: u64, first: u64, second: u64) -> Option<Vec<Plan>> {
    let after = |epoch_id| Some(Kill { class: KillClass::Commit, epoch_id, index: KillIndex::After, cut: Cut::Whole });
    // The TICK of midnight is the record before the CHECKPOINT.
    let tick = |epoch_id| {
        let position = barriers.iter().find(|b| b.epoch_id == epoch_id)?.position.checked_sub(1)?;
        Some(Kill { class: KillClass::Tick, epoch_id, index: KillIndex::At(position), cut: Cut::Whole })
    };
    [after(before), tick(first), after(first), tick(second)].into_iter().map(|kill| kill.map(one_at_a_time)).collect()
}
'''),
('''    let fixture = stream_of(name).ok_or_else(|| ProofError::new(70, format!("no stream''','''    if name == EXPIRIES {
        let stream = expiry_stream(name).ok_or_else(|| ProofError::new(70, format!("no expiry case is named {name}")))?;
        return stream.write(dir, &name.to_ascii_lowercase()).map(|_| ());
    }
    let fixture = stream_of(name).ok_or_else(|| ProofError::new(70, format!("no stream'''),
('NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1087\npub(crate) fn demands','NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1235\npub(crate) fn demands'),
('keep_killed: year || matches!(case.schedule, Schedule::Uncredited | Schedule::Fees),','keep_killed: year || is_aimed(case.schedule),'),
('''/// What a case asks of its kill run.''','''/// Whether the kills are aimed at one place of their stream. Such a run is compared through its `killed/`.
fn is_aimed(schedule: Schedule) -> bool {
    matches!(schedule, Schedule::Uncredited | Schedule::Fees | Schedule::Expiries)
}

/// What a case asks of its kill run.'''),
('(PROOF-623, PROOF-725, PROOF-1087).\n    let unc','(PROOF-623, PROOF-725, PROOF-1087, PROOF-1235).\n    let unc'),
('''    let fees = id == KillCase { stream: FEES, schedule: Schedule::Fees }.id();
''','''    let fees = id == KillCase { stream: FEES, schedule: Schedule::Fees }.id();
    let expiries = id == KillCase { stream: EXPIRIES, schedule: Schedule::Expiries }.id();
'''),
('''        owed.extend([(assertion::AT_REST, 2), (assertion::FEES, 1)]);
    }
    if uncredited || fees ||''','''        owed.extend([(assertion::AT_REST, 2), (assertion::FEES, 1)]);
    }
    if expiries {
        owed.extend([(assertion::AT_REST, 2), (assertion::EXPIRIES, 1)]);
    }
    if uncredited || fees || expiries ||'''),
('''/// Notes where the kills over the streams of rules version 2 alone landed, and where those over the stream of version 3
/// did. The''','''/// Notes where the kills over the streams of rules version 2 alone landed, and the same for versions 3 and 4. The'''),
('NC-GYM-CARD-PROOF-724, NC-GYM-CARD-PROOF-1099\npub','NC-GYM-CARD-PROOF-724, NC-GYM-CARD-PROOF-1099, NC-GYM-CARD-PROOF-1225\npub'),
('        FEES => 3,\n','        FEES => 3,\n        EXPIRIES => 4,\n'),
('for noted in [2, 3] {','for noted in [2, 3, 4] {'),
('has credited a payment or charged a fee in memory.\n// @spec NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1086','may have credited a payment, charged a fee or ended a hold in memory.\n// @spec NC-GYM-CARD-PROOF-725, NC-GYM-CARD-PROOF-1086, NC-GYM-CARD-PROOF-1223'),
('of a run that finished: over F0 the values of its last barrier, then','of a run that finished: over F0 and L26 the values of its last barrier, then'),
('NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088\npub(crate) fn judge_killed','NC-GYM-CARD-PROOF-1087, NC-GYM-CARD-PROOF-1088, NC-GYM-CARD-PROOF-1224, NC-GYM-CARD-PROOF-1235\npub(crate) fn judge_killed'),
('''    if case.schedule == Schedule::Fees && !run.summary.is_empty() {
        let wrong = last_values(killed).unwrap_or_else(|e| Some(e.to_string()));
        run.assertions.push((assertion::FEES, 1, u64::from(wrong.is_some())));
        run.end.failed.extend(wrong.map(|why| format!("{}: {why}", assertion::FEES)));
    }
''','''    let last: Option<(_, &[LastValue])> = match case.schedule {
        Schedule::Fees => Some((assertion::FEES, &LAST_OF_F0)),
        Schedule::Expiries => Some((assertion::EXPIRIES, &LAST_OF_L26)),
        _ => None,
    };
    // Only a finishing life leaves a summary.
    if let (Some((assertion, required)), false) = (last, run.summary.is_empty()) {
        let wrong = wrong_at_the_end(killed, required).unwrap_or_else(|e| Some(e.to_string()));
        run.assertions.push((assertion, 1, u64::from(wrong.is_some())));
        run.end.failed.extend(wrong.map(|why| format!("{assertion}: {why}")));
    }
'''),
('''/// Where the newest image of a run of F0 holds other values than [`LAST_VALUES`]. An image of an earlier barrier than the
/// last has another balance or another fee.
fn last_values(dir: &Path) -> Result<Option<String>, ProofError> {
    let Some((_, newest)) = image::newest(dir)? else { return Ok(Some("no valid image".into())) };
    let wrong = LAST_VALUES.iter().filter_map(|&(name, required)| {
        let found = wire::field(SlotKind::Ledger, name, 3)?.read(newest.slot(LEDGER_OF_F0));
        (found != required).then(|| format!("epoch {}, slot {LEDGER_OF_F0}: {name} {found}, not {required}", newest.header.epoch_id))
    });
''','''/// Where the newest image of a run holds other values than its last barrier has to. Of F0, an image of an earlier barrier
/// than the last has another balance or another fee; of L26, one of an earlier barrier than that of the second expiry has a hold.
fn wrong_at_the_end(dir: &Path, required: &[LastValue]) -> Result<Option<String>, ProofError> {
    let Some((_, newest)) = image::newest(dir)? else { return Ok(Some("no valid image".into())) };
    let wrong = required.iter().filter_map(|&(kind, slot, name, required)| {
        // No later version than 4 moves these fields.
        let found = wire::field(kind, name, 4)?.read(newest.slot(slot));
        (found != required).then(|| format!("epoch {}, slot {slot}: {name} {found}, not {required}", newest.header.epoch_id))
    });
'''),
('''        Schedule::Survivor0 => {
            let plans = barrier''','''        Schedule::Expiries => {
            let plans = expiry_plans(&barrier_list(&stream)?);
            KillChoice::Plans(plans.ok_or_else(|| ProofError::new(1, "the stream lacks a barrier of an expiry"))?)
        }
        Schedule::Survivor0 => {
            let plans = barrier'''),
('if matches!(case.schedule, Schedule::Uncredited | Schedule::Fees) {','if is_aimed(case.schedule) {'),
('use crate::wire::{self, SlotKind};','use crate::wire::{self, state, SlotKind};'),
])
edit('src/proof/parent.rs',[
('and the aimed ones (PROOF-623, PROOF-725, PROOF-1087).','and the aimed ones (PROOF-623, PROOF-725, PROOF-1087, PROOF-1235).'),
('went on (PROOF-725, PROOF-1086).','went on (PROOF-725, PROOF-1086, PROOF-1223).'),
('last fee and the balance of F0";\n','''last fee and the balance of F0";
    /// The killed run of L26 ends with each of its two holds expired at the step that had to end it, and with no hold left on the
    /// account (PROOF-1224).
    pub const EXPIRIES: &str = "the killed run ends with both holds of L26 expired and none held";
'''),
])
edit('src/proof/scale.rs',[
('''    /// Step between the lengths at which''','''    /// Seeded schedules over `expiry` (PROOF-1227).
    pub expiry_kill_seeds: u32,
    /// Step between the lengths at which'''),
('        year_kills: 0,\n','        year_kills: 0,\n        expiry_kill_seeds: 0,\n'),
('''    let release =
        ScaleConstants { kill_seeds: 20, payments_kill_seeds: 5, hostile_payments_kill_seeds: 5, header_tear_step: 1, power_subsets: 8, ..fast };''',
'''    let release = ScaleConstants {
        kill_seeds: 20,
        payments_kill_seeds: 5,
        hostile_payments_kill_seeds: 5,
        expiry_kill_seeds: 3,
        header_tear_step: 1,
        power_subsets: 8,
        ..fast
    };'''),
])
edit('src/proof/matrix.rs',[
('PROOF-619, PROOF-1090).','PROOF-619, PROOF-1090, PROOF-1228).'),
('NC-GYM-CARD-PROOF-619, NC-GYM-CARD-PROOF-1090\npub','NC-GYM-CARD-PROOF-619, NC-GYM-CARD-PROOF-1090, NC-GYM-CARD-PROOF-1228\npub'),
('["dense-hostile", "payments", "fees"]','["dense-hostile", "payments", "fees", "expiry"]')])
edit('src/proof/determinism.rs',[
('PROOF-617, PROOF-1092).','PROOF-617, PROOF-1092, PROOF-1229).'),
('NC-GYM-CARD-PROOF-617, NC-GYM-CARD-PROOF-1092\npub','NC-GYM-CARD-PROOF-617, NC-GYM-CARD-PROOF-1092, NC-GYM-CARD-PROOF-1229\npub'),
('["golden", "fees"]','["golden", "fees", "expiry"]')])
edit('src/proof/kills/tests.rs',[
('Schedule::Survivor0 | Schedule::Uncredited | Schedule::Fees => None','Schedule::Survivor0 | Schedule::Uncredited | Schedule::Fees | Schedule::Expiries => None')])
