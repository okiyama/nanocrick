// lane: proof-check
//! The wrong programs about a request limit that satisfy every invariant: the table of `mid-year-rule-design.md` §7. Each is
//! the chain of version 5 with one operator replaced, run by the engine over the examples the table names. What it leaves is
//! a run directory, which is given to `check` and to `compare`.
use super::*;
use std::collections::BTreeSet;
use nanocrick::{OpCtx, OpInfo, Operator, Pipeline, SlotRef, Verdict, WireRecord, REJECT};
use nc_dst::scenario::{bytes_of, export, BASE};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::ops::limit::{LIMIT_SCRATCH, REFUSED_BY_LIMIT, WITHIN_LIMIT};
use nc_gym_card::ops::network::{ROUTE_AGREES, ROUTE_SCRATCH};
use nc_gym_card::proof::compare::payments::limit::limit_stream;
use nc_gym_card::proof::epochs::{EpochLine, EpochsWriter, LifeLine, Mark};
use nc_gym_card::run::run_constants;
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::{log_entry, response, with_log_entry, AuthSlot, LegPayload, RunConstants, LAYOUT_ID, LOG_ENTRIES, PROFILE_ID};
use nc_gym_card::world::Manifest;

const DESIGN: &str = include_str!("../../../../docs/intent/gym/card-year/rules/mid-year-rule-design.md");

/// `AUTH_DECIDE` and `LIMIT_SET`.
const DECIDE: u16 = 2;
const LIMIT_SET: u16 = 6;

/// What stands in the place of an operator's `apply`. It is handed the right operator, and whether the record is a
/// `LIMIT_SET` that follows one of the same account.
type Apply = fn(&mut dyn Operator, &RunConstants, &OpCtx, &mut WireRecord, SlotRef<'_>, bool) -> Verdict;

struct Replaced {
    right: Box<dyn Operator>,
    constants: RunConstants,
    apply: Apply,
    /// The accounts with a `LIMIT_SET`. The first operator owns no byte of a slot, so it cannot read the limit there.
    limited: BTreeSet<u32>,
}
impl Operator for Replaced {
    fn info(&self) -> OpInfo {
        self.right.info()
    }
    fn apply(&mut self, ctx: &OpCtx, record: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let second = record.category_code == LIMIT_SET && !self.limited.insert(record.domain_id);
        (self.apply)(&mut *self.right, &self.constants, ctx, record, slot, second)
    }
}

/// Whether the limit refuses a leg that the two tests before it let pass.
fn refused(record: &WireRecord, slot: SlotRef<'_>) -> bool {
    record.category_code == DECIDE && record.op_scratch[LIMIT_SCRATCH] == REFUSED_BY_LIMIT && record.op_scratch[ROUTE_SCRATCH] == ROUTE_AGREES && AuthSlot(slot).status() == 1
}
/// The place of a request in the decision log of its account.
fn entry(k: &RunConstants, record: &WireRecord, slot: SlotRef<'_>) -> Option<u32> {
    let request = LegPayload(&record.payload).approval_slot() - k.approval(record.domain_id - 1, 0);
    request.checked_sub(AuthSlot(slot).window_base().into()).filter(|entry| *entry < LOG_ENTRIES)
}
/// Takes the decision and then puts `code` where a refusal by the limit has put its own.
fn noted_as(code: u8, right: &mut dyn Operator, k: &RunConstants, ctx: &OpCtx, record: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
    let entry = refused(record, slot).then(|| entry(k, record, slot)).flatten();
    let verdict = right.apply(ctx, record, slot);
    if let Some(entry) = entry {
        let mut auth = AuthSlot(slot);
        let log = auth.decision_log();
        if log_entry(log, entry) == response::DECLINED_LIMIT {
            auth.set_decision_log(log & !with_log_entry(0, entry, 0xF) | with_log_entry(0, entry, code));
        }
    }
    verdict
}

/// A row: its text, the examples, the place in the chain of the operator replaced, what stands there, and whether the tables
/// differ from the right ones as well, or the sinks alone.
type Row = (&'static str, &'static [&'static str], usize, Apply, bool);

const ROWS: [Row; 6] = [
    (
        "An overtaken request is taken as within the limit and not counted",
        &["K8", "K31"],
        2,
        |right, k, ctx, record, slot, _| {
            let auth = AuthSlot(slot);
            let overtaken = record.category_code == DECIDE
                && auth.request_limit() > 0
                && LegPayload(&record.payload).approval_slot() < k.approval(record.domain_id - 1, 0) + u32::from(auth.limit_next());
            let verdict = right.apply(ctx, record, slot);
            if overtaken {
                record.op_scratch[LIMIT_SCRATCH] = WITHIN_LIMIT;
            }
            verdict
        },
        true,
    ),
    (
        "The amount is tested before the limit, so a refused request that also lacks the funds has code 2",
        &["K4"],
        3,
        |right, k, ctx, record, slot, _| {
            let auth = AuthSlot(slot);
            let lacks_funds = refused(record, slot) && record.primary_value > auth.open_to_buy() - i64::from(auth.holds_window());
            let code = if lacks_funds { response::DECLINED_FUNDS } else { response::DECLINED_LIMIT };
            noted_as(code, right, k, ctx, record, slot)
        },
        true,
    ),
    (
        "A request refused by the limit leaves no entry in the decision log, and gets `UNLOGGED`",
        &["K1", "K4"],
        3,
        |right, k, ctx, record, slot, _| noted_as(response::NONE, right, k, ctx, record, slot),
        true,
    ),
    (
        "A request refused by the limit gets the code of a lack of funds",
        &["K1", "K4"],
        3,
        |right, k, ctx, record, slot, _| noted_as(response::DECLINED_FUNDS, right, k, ctx, record, slot),
        true,
    ),
    (
        "A second `LIMIT_SET` of an account is dead-lettered",
        &["K19"],
        // The engine lets the first operator alone refuse a record.
        0,
        |right, _, ctx, record, slot, second| if second { REJECT } else { right.apply(ctx, record, slot) },
        false,
    ),
    (
        "A `LIMIT_SET` with the value 0 is accepted",
        &["K28"],
        0,
        |right, _, ctx, record, slot, _| {
            let mut asked = *record;
            if record.category_code == LIMIT_SET && record.primary_value == 0 {
                asked.primary_value = 1;
            }
            right.apply(ctx, &mut asked, slot)
        },
        false,
    ),
];

// @spec NC-GYM-CARD-PROOF-1279
#[test]
fn the_wrong_programs_are_the_rows_of_the_table_in_the_rules() {
    let table = DESIGN.split_once("| Wrong program | Examples |\n").expect("the table").1;
    let rows: Vec<String> = table.lines().skip(1).take_while(|line| line.starts_with('|')).map(str::to_owned).collect();
    assert_eq!(rows, ROWS.map(|(text, examples, ..)| format!("| {text} | {} |", examples.join(", "))));
}

/// Runs the records of a directory through the chain, to its end or to the barrier of an epoch.
fn run(d: &Path, k: &RunConstants, replaced: Option<(usize, Apply)>, stop_at: Option<u64>) -> SimWorld {
    let records: Vec<WireRecord> = std::fs::read(d.join("ingress.bin")).unwrap().as_chunks::<128>().0.iter().map(nc_gym_card::wire::record::from_bytes).collect();
    let mut chain = nc_gym_card::ops::chain(k);
    if let Some((at, apply)) = replaced {
        let right = chain.remove(at);
        chain.insert(at, Box::new(Replaced { right, constants: *k, apply, limited: BTreeSet::new() }));
    }
    let world = SimWorld::new();
    let (source, settlement) = Settlement::with_source(*k, SimSource::new(&world, records.into()));
    let builder = Pipeline::builder()
        .layout(LAYOUT_ID)
        .profile(PROFILE_ID)
        .slot_count(k.slot_count())
        .operators(chain)
        .tick_handler(settlement)
        .source(source)
        .sink(SimSink::new(&world, SinkKind::Egress))
        .dlq(SimSink::new(&world, SinkKind::Dlq))
        .storage(SimStorage::new(&world))
        .savepoint(BASE);
    match stop_at {
        Some(epoch) => builder.stop_at_epoch(epoch),
        None => builder,
    }
    .build()
    .unwrap()
    .run()
    .unwrap();
    world
}

/// A run directory as `card-year run --keep-images all` leaves it, made by this chain. Returns the slots at each epoch.
fn directory(name: &str, example: &str, replaced: Option<(usize, Apply)>) -> (PathBuf, Vec<Vec<u8>>) {
    let d = scratch(name).join("run");
    limit_stream(example).expect("an example").write(&d, "wrong-program").unwrap();
    let k = run_constants(&Manifest::read(&d.join("ingress.manifest")).unwrap()).unwrap();
    std::fs::create_dir(d.join("images")).unwrap();
    let mut epochs = EpochsWriter::open(&d).unwrap();
    epochs.life(&LifeLine { life: 0, epoch_id: 0, ingress: 0 }, None).unwrap();
    let last = u64::from(k.params().days) + 1;
    let mut tables = vec![];
    for epoch in 1..=last {
        let (image, header) = export(&run(&d, &k, replaced, Some(epoch))).unwrap();
        assert_eq!(header.epoch_id, epoch);
        epochs.epoch(&EpochLine::from_header(Mark::Closed, 0, &header)).unwrap();
        std::fs::write(kept(&d, epoch), &image).unwrap();
        // The last two epochs stand in the pair.
        if epoch + 2 > last {
            std::fs::write(d.join(if epoch == last { "sp.a" } else { "sp.b" }), &image).unwrap();
        }
        tables.push(read(&kept(&d, epoch)).1);
    }
    let world = run(&d, &k, replaced, None);
    let sinks = world.lock();
    std::fs::write(d.join("egress.bin"), bytes_of(&sinks.egress)).unwrap();
    std::fs::write(d.join("dlq.bin"), bytes_of(&sinks.dlq)).unwrap();
    (d, tables)
}

/// Every barrier is judged against the one before it, its ingress and its egress, as in a run.
fn silent(d: &Path, last: usize, what: &str) {
    for epoch in 1..=last {
        let o = card(&["check", s(d), "--epoch", &epoch.to_string()]);
        ends(&o, 0);
        let named = ["VL1", "VL2", "VL3", "VL4", "VL5"].iter().filter(|name| names_in(&stdout(&o), "evaluated").iter().any(|n| n == *name)).count();
        assert_eq!((named, text(&o).contains("failed: ")), (if epoch == 1 { 4 } else { 5 }, false), "{what}, epoch {epoch}: {}", text(&o));
    }
}

// @spec NC-GYM-CARD-PROOF-1279
#[test]
fn no_invariant_speaks_of_the_six_wrong_programs_and_the_comparison_finds_each() {
    for (n, (text_of_row, examples, at, apply, in_the_tables)) in ROWS.into_iter().enumerate() {
        for example in examples {
            let what = format!("{text_of_row}: {example}");
            // The same chain with nothing replaced: no more than the one operator is wrong.
            let (right, right_tables) = directory(&format!("right-{n}-{example}"), example, None);
            silent(&right, right_tables.len(), &what);
            ends(&card(&["compare", s(&right), "--epochs", "all"]), 0);
            let (wrong, tables) = directory(&format!("wrong-{n}-{example}"), example, Some((at, apply)));
            assert_eq!(tables != right_tables, in_the_tables, "{what}");
            silent(&wrong, tables.len(), &what);
            let o = card(&["compare", s(&wrong), "--epochs", "all"]);
            ends(&o, 1);
            assert!(text(&o).contains("failed: "), "{what}: {}", text(&o));
        }
    }
}
