// lane: world-gen
//! The generator from the outside: the bytes of `ingress.bin`, what the reference model is asked, and the
//! streams the design holds digests of (`world-design.md` §3.4, §4, §5, §6.1). The expected bytes come from
//! `gen_expected.rs`, which shares nothing with the generator. What needs no encoded record is tested in
//! `src/world/gen_tests.rs`.

use expected::*;
use nc_gym_card::world::{
    check, generate, generate_with, mutate, mutation_kinds, ActivityClass, Behaviour, Category, HoldParams, LateFeeParams, LimitBand, LimitParams, Manifest, ModelAnswer, MutationRequest,
    OracleModel, PayerClass, PaymentParams, ReferenceModel, Rules, StatementAsked, WorldCounts, WorldParams, GENERATOR_VERSION,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[path = "../src/world/gen_expected.rs"]
mod expected;
/// Rules version 3: the late fee amounts and the set `fees`.
#[path = "world-gen/fees.rs"]
mod fees;
/// Rules version 4: the purchases never cleared, the term and the set `expiry`.
#[path = "world-gen/expiry.rs"]
mod expiry;
/// Rules version 5: the request limits and the set `limits`.
#[path = "world-gen/limits.rs"]
mod limits;

/// A directory that does not exist yet.
fn fresh(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("world-gen-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// A record as it stands in the file, read at the offsets of `rules-design.md` §3.1 and §3.2.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Rec([u8; 128]);

impl std::fmt::Debug for Rec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl Rec {
    fn int(&self, at: usize, width: usize) -> u64 {
        self.0[at..at + width].iter().rev().fold(0, |v, b| v << 8 | u64::from(*b))
    }
    fn sequence(&self) -> u64 {
        self.int(0, 8)
    }
    fn at_ns(&self) -> u64 {
        self.int(8, 8)
    }
    fn domain(&self) -> u32 {
        self.int(16, 4) as u32
    }
    fn status(&self) -> u8 {
        self.0[22]
    }
    fn value(&self) -> i64 {
        self.int(24, 8) as i64
    }
    /// The ranks of `world-design.md` §5.1, with the kind of a data record: `(rank, category_code)`.
    fn kind(&self) -> (u8, u16) {
        let code = self.int(20, 2) as u16;
        match (self.status(), code) {
            (0xFC, _) => (TICK, code),
            (0xFF, _) => (CHECKPOINT, code),
            (0xFE, _) => (END, code),
            (_, 1) => (OPEN, 1),
            (_, 2 | 3) => (REQUEST, code),
            (_, 4) => (CLEARING, 4),
            (_, 5) => (PAYMENT, 5),
            (_, 6) => (LIMIT, 6),
            other => panic!("status and kind {other:?} are none a generator writes"),
        }
    }
    fn payload(&self) -> &[u8] {
        &self.0[64..]
    }
}

/// A model that approves by `approve(account, number)`, dead-letters the listed positions and keeps every
/// record it was asked about. It knows accounts and request numbers from the id plan alone.
struct Stub<'a> {
    p: WorldParams,
    approve: &'a dyn Fn(u32, u32) -> bool,
    dead: Vec<usize>,
    /// What it answers for every record but an `AUTH_DECIDE` leg.
    others: bool,
    asked: Vec<Rec>,
    /// `bill(account, closing day)` for the day that the last TICK ended. Without it no statement may be asked for.
    bill: Option<&'a dyn Fn(u32, u32) -> Option<Bill>>,
    /// The number of records asked about before each question for a statement, and its account.
    statements: RefCell<Vec<(usize, u32)>>,
}

impl<'a> Stub<'a> {
    fn new(p: &WorldParams, approve: &'a dyn Fn(u32, u32) -> bool) -> Stub<'a> {
        Stub { p: p.clone(), approve, dead: Vec::new(), others: false, asked: Vec::new(), bill: None, statements: RefCell::default() }
    }
}

impl ReferenceModel for Stub<'_> {
    fn last_statement(&self, account: u32) -> Option<StatementAsked> {
        self.statements.borrow_mut().push((self.asked.len(), account));
        let bill = self.bill.expect("a version 1 stream asks for no statement");
        let tick = self.asked.iter().rev().find(|r| r.kind().0 == TICK).expect("a statement is cut by a TICK");
        let b = bill(account, (tick.at_ns() / 86_400_000_000_000) as u32 - 1)?;
        Some(StatementAsked { closing_day: b.closing, due_day: b.due, new_balance: b.balance, minimum_due: b.minimum })
    }
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer {
        let r = Rec(*record);
        let dead_lettered = self.dead.contains(&self.asked.len());
        self.asked.push(r);
        let egress = if r.status() == 1 && r.int(20, 2) == 2 {
            let account = r.domain() - 1;
            (self.approve)(account, r.int(68, 4) as u32 - approval(&self.p, account, 0))
        } else {
            self.others
        };
        ModelAnswer { egress: egress && !dead_lettered, dead_lettered }
    }
}

fn read(dir: &Path) -> Vec<Rec> {
    let bytes = std::fs::read(dir.join("ingress.bin")).unwrap();
    assert_eq!(bytes.len() % 128, 0);
    bytes.chunks_exact(128).map(|r| Rec(r.try_into().unwrap())).collect()
}

/// The generator's stream in a fresh directory, under a model that approves `approve(account, number)`.
fn written(name: &str, p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool) -> (Vec<Rec>, Manifest) {
    let dir = fresh(name);
    let manifest = generate_with(p, &dir, &mut Stub::new(p, approve)).unwrap();
    assert_eq!(check(&dir.join("ingress.bin"), &manifest), Ok(Vec::new()), "{name}: the checker finds the stream well formed");
    (read(&dir), manifest)
}

fn of_kind(records: &[Rec], kind: (u8, u16)) -> Vec<Rec> {
    records.iter().copied().filter(|r| r.kind() == kind).collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether the message holds this number, not just its digits inside a longer one.
fn names(message: &str, number: usize) -> bool {
    message.split(|c: char| !c.is_ascii_digit()).any(|n| n == number.to_string())
}

// @spec NC-GYM-CARD-WORLD-017, NC-GYM-CARD-WORLD-064, NC-GYM-CARD-WORLD-065, NC-GYM-CARD-WORLD-068, NC-GYM-CARD-WORLD-106
#[test]
fn the_file_is_the_expected_stream_byte_for_byte_for_several_worlds_and_models() {
    // The helper encodes the known-answer record of `rules-design.md` §3.6.
    let known = record(1008, 1_830_331_800_000_000_000, 42, 2, 1, 0xA0, 12_345, &leg_payload(42, 13_504, 77, 5411, 2));
    assert_eq!(hex(&known[..64]), "f00300000000000000f0191813a566192a000000020001a03930000000000000000000000000000068c01b980100000000000000000000000000000000000000");
    let two_months = WorldParams { start_date: JAN_1 + 29, end_date: JAN_1 + 33, issuers: 3, settlement_period_s: 60, seed: 3, ..small() };
    let one_account = WorldParams { accounts: 1, end_date: JAN_1, settlement_period_s: 86_400, ..small() };
    type Model<'a> = &'a dyn Fn(u32, u32) -> bool;
    let models: [(&str, Model); 3] = [("all", &|_, _| true), ("none", &|_, _| false), ("mixed", &mixed)];
    // The ends of the accepted dates, a 29 February and a turn of the year.
    let on = |start_date, end_date| WorldParams { accounts: 3, start_date, end_date, ..small() };
    let worlds = [
        ("small", small()),
        ("two-months", two_months),
        ("one-account", one_account),
        ("first-day", on(10_957, 10_957)),
        ("last-day", on(47_480, 47_481)),
        ("leap-day", on(JAN_1 + 58, JAN_1 + 60)),
        ("new-year", on(JAN_1 + 365, JAN_1 + 366)),
    ];
    for (world, p) in worlds {
        for (model, approve) in models {
            let want = records(&p, &events(&p, approve).0);
            let (got, _) = written(&format!("bytes-{world}-{model}"), &p, approve);
            for (i, (got, want)) in got.iter().zip(&want).enumerate() {
                assert_eq!(got, &Rec(*want), "{world}, {model}: record {i}");
            }
            assert_eq!(got.len(), want.len(), "{world}, {model}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-003
#[test]
fn equal_parameters_give_equal_files_in_two_directories() {
    let (one, two) = (fresh("same-one"), fresh("same-two"));
    for dir in [&one, &two] {
        generate_with(&small(), dir, &mut Stub::new(&small(), &mixed)).unwrap();
    }
    for file in ["ingress.bin", "ingress.manifest"] {
        assert_eq!(std::fs::read(one.join(file)).unwrap(), std::fs::read(two.join(file)).unwrap(), "{file}");
    }
}

// @spec NC-GYM-CARD-WORLD-027, NC-GYM-CARD-WORLD-028, NC-GYM-CARD-WORLD-029
#[test]
fn the_file_begins_with_one_opening_leg_per_account_that_carries_its_limit_and_cycle_day() {
    let p = small();
    let (records, _) = written("openings", &p, &mixed);
    for a in 0..7u32 {
        let r = records[a as usize];
        let (limit, cycle_day, _) = account(&p, a);
        assert_eq!((r.kind(), r.domain(), r.value(), r.payload()[0]), ((OPEN, 1), 1 + a, limit, cycle_day));
        assert_eq!(r.at_ns(), (u64::from(JAN_1) * 86_400 - 21_600) * 1_000_000_000);
    }
    assert_eq!(records[7].kind().0, TICK);
    assert_eq!(of_kind(&records, (OPEN, 1)).len(), 7);
}

// @spec NC-GYM-CARD-WORLD-044, NC-GYM-CARD-WORLD-045, NC-GYM-CARD-WORLD-046, NC-GYM-CARD-WORLD-047, NC-GYM-CARD-WORLD-048, NC-GYM-CARD-WORLD-049, NC-GYM-CARD-WORLD-050
#[test]
fn a_request_is_two_adjacent_legs_to_the_account_and_to_its_approval_slot_with_one_content() {
    let p = WorldParams { issuers: 3, ..small() };
    let (records, _) = written("requests", &p, &mixed);
    let wanted = requests(&p);
    let decides: Vec<usize> = (0..records.len()).filter(|i| records[*i].kind() == (REQUEST, 2)).collect();
    assert_eq!(decides.len(), wanted.len());
    assert_eq!(of_kind(&records, (REQUEST, 3)).len(), wanted.len());
    for (i, (x, n)) in decides.into_iter().zip(wanted) {
        let (decide, record) = (records[i], records[i + 1]);
        // The id plan of `rules-design.md` §2.4 for A = 7, C = 1, N = 300.
        let (account_slot, approval_slot) = (1 + x.account, 22 + 300 * x.account + n);
        assert_eq!(record.kind(), (REQUEST, 3), "the AUTH_RECORD leg follows its AUTH_DECIDE leg");
        assert_eq!((decide.domain(), record.domain()), (account_slot, approval_slot));
        for leg in [decide, record] {
            assert_eq!((leg.value(), leg.at_ns()), (x.amount, x.time_ms * 1_000_000));
            let fields = [leg.int(64, 4), leg.int(68, 4), leg.int(72, 4), leg.int(76, 2), leg.int(78, 2)];
            let mcc = merchant(&p, x.merchant).0;
            assert_eq!(fields, [account_slot, approval_slot, x.merchant, u32::from(mcc), 1 + x.account % 3].map(u64::from));
        }
        assert_eq!(decide.sequence(), record.sequence());
    }
}

// @spec NC-GYM-CARD-WORLD-051
#[test]
fn the_model_is_asked_about_every_record_of_the_file_once_in_order_with_its_final_bytes() {
    let dir = fresh("asked");
    let mut model = Stub::new(&small(), &mixed);
    generate_with(&small(), &dir, &mut model).unwrap();
    assert_eq!(model.asked, read(&dir));
    assert_eq!(model.asked.last().unwrap().kind().0, END, "control records included, the last one too");
}

// @spec NC-GYM-CARD-WORLD-053, NC-GYM-CARD-WORLD-054, NC-GYM-CARD-WORLD-055, NC-GYM-CARD-WORLD-237
#[test]
fn a_dead_letter_of_the_model_ends_the_call_with_70_and_its_position_and_leaves_what_stood_there() {
    let p = small();
    let (records, _) = written("dead-letter-clean", &p, &mixed);
    let first = |kind| records.iter().position(|r| r.kind() == kind).unwrap();
    let kinds = [(OPEN, 1), (TICK, 0), (CHECKPOINT, 0), (REQUEST, 2), (REQUEST, 3), (CLEARING, 4), (END, 0)];
    let mut positions: Vec<usize> = kinds.into_iter().map(first).collect();
    positions.push(records.len() - 2); // the last CHECKPOINT
    assert_eq!(positions[0], 0);
    for k in positions {
        let dir = fresh("dead-letter");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ingress.bin"), b"an older stream without a manifest").unwrap();
        std::fs::write(dir.join("ingress.bin.tmp"), b"a leftover").unwrap();
        let mut model = Stub { dead: vec![k, k + 1, k + 2], ..Stub::new(&p, &mixed) };
        let error = generate_with(&p, &dir, &mut model).unwrap_err();
        assert_eq!(error.exit, 70, "position {k}");
        assert!(names(&error.message, k), "position {k}: {}", error.message);
        let left: BTreeSet<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        assert_eq!(left.into_iter().collect::<Vec<_>>(), ["ingress.bin"], "position {k}");
        assert_eq!(std::fs::read(dir.join("ingress.bin")).unwrap(), b"an older stream without a manifest");
    }
    // A directory the call itself made goes too, with the parents it made, and no other.
    let stood = fresh("dead-letter-new");
    std::fs::create_dir_all(&stood).unwrap();
    for k in [0, records.len() - 1] {
        let mut model = Stub { dead: vec![k], ..Stub::new(&p, &mixed) };
        assert_eq!(generate_with(&p, &stood.join("made/run"), &mut model).unwrap_err().exit, 70);
        assert_eq!(std::fs::read_dir(&stood).expect("a directory that stood there stays").count(), 0, "position {k}");
    }
}

// @spec NC-GYM-CARD-WORLD-056, NC-GYM-CARD-WORLD-058, NC-GYM-CARD-WORLD-059, NC-GYM-CARD-WORLD-062
#[test]
fn an_approved_request_gets_one_clearing_leg_at_its_approval_slot_with_its_amount_and_payload() {
    let p = small();
    let (records, _) = written("clearings", &p, &mixed);
    let clearings = of_kind(&records, (CLEARING, 4));
    let mut found = 0;
    for (x, n) in requests(&p) {
        let slot = approval(&p, x.account, n);
        let of_slot: Vec<&Rec> = clearings.iter().filter(|c| c.domain() == slot).collect();
        let at_ms = clearing(&p, &x).1;
        if mixed(x.account, n) && at_ms < end_ms(&p) {
            let decide = records.iter().find(|r| r.kind() == (REQUEST, 2) && r.int(68, 4) == u64::from(slot)).unwrap();
            assert_eq!(of_slot.len(), 1);
            assert_eq!((of_slot[0].value(), of_slot[0].payload(), of_slot[0].at_ns()), (x.amount, decide.payload(), at_ms * 1_000_000));
            found += 1;
        } else {
            assert_eq!(of_slot.len(), 0, "{x:?}");
        }
    }
    assert!(found > 50 && found == clearings.len(), "{found}");
}

// @spec NC-GYM-CARD-WORLD-057
#[test]
fn only_the_answer_for_the_auth_decide_leg_makes_a_clearing() {
    // A model that puts every record in egress except the legs that carry the decision.
    let p = small();
    let dir = fresh("others-in-egress");
    let manifest = generate_with(&p, &dir, &mut Stub { others: true, ..Stub::new(&p, &|_, _| false) }).unwrap();
    assert_eq!(of_kind(&read(&dir), (CLEARING, 4)), []);
    assert_eq!((manifest.world.requests_expected_approved, manifest.world.clearings_beyond_range), (0, 0));
}

// @spec NC-GYM-CARD-WORLD-063, NC-GYM-CARD-WORLD-101, NC-GYM-CARD-WORLD-102, NC-GYM-CARD-WORLD-103
#[test]
fn the_manifest_counts_the_records_of_the_file_and_the_models_answers() {
    let p = small();
    let (records, manifest) = written("counts", &p, &mixed);
    let count = |kind| of_kind(&records, kind).len() as u64;
    let c = &manifest.records;
    assert_eq!([c.account_open, c.auth_decide, c.auth_record], [count((OPEN, 1)), count((REQUEST, 2)), count((REQUEST, 3))]);
    assert_eq!([c.clearing, c.tick, c.checkpoint], [count((CLEARING, 4)), count((TICK, 0)), count((CHECKPOINT, 0))]);
    assert_eq!([c.end_of_stream, c.other, c.total], [1, 0, records.len() as u64]);
    let approved = requests(&p).iter().filter(|(x, n)| mixed(x.account, *n)).count() as u64;
    let beyond = events(&p, &mixed).1;
    assert!(approved > 0 && beyond > 0);
    let want = WorldCounts {
        requests: c.auth_decide,
        requests_expected_approved: approved,
        requests_expected_declined: c.auth_decide - approved,
        clearings: approved - beyond,
        clearings_beyond_range: beyond,
        payments: 0,
        payments_beyond_range: 0,
        approvals_never_cleared: 0,
        limits_beyond_range: 0,
    };
    assert_eq!(manifest.world, want);
}

// @spec NC-GYM-CARD-WORLD-205
#[test]
fn the_generator_version_is_one_and_stands_in_the_manifest() {
    assert_eq!(GENERATOR_VERSION, 1);
    let dir = fresh("version");
    let manifest = generate_with(&small(), &dir, &mut Stub::new(&small(), &mixed)).unwrap();
    assert_eq!(manifest.generator_version, 1);
    let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
    assert!(text.contains("\ngenerator_version = 1\n"), "{text}");
}

// @spec NC-GYM-CARD-WORLD-066, NC-GYM-CARD-WORLD-067
#[test]
fn clearing_legs_of_one_instant_stand_by_approval_slot_id_and_requests_by_account() {
    // One hour of purchases at millisecond steps by many accounts, all cleared at one second of the day.
    let p = WorldParams {
        accounts: 60,
        end_date: JAN_1 + 2,
        settlement_period_s: 86_400,
        activity_classes: vec![ActivityClass { weight: 1, rate: 240_000 }],
        candidates_per_day: 240,
        hour_weights: hours(&[12]),
        burst_permille: 0,
        approvals_per_account: 720,
        prompt_permille: 0,
        submission_step_s: 86_400,
        ..slice()
    };
    let (records, _) = written("ties", &p, &|_, _| true);
    for (kind, least) in [((REQUEST, 2), 50), ((CLEARING, 4), 10_000)] {
        let ties: Vec<_> = of_kind(&records, kind).windows(2).filter(|w| w[0].at_ns() == w[1].at_ns()).map(|w| (w[0], w[1])).collect();
        assert!(ties.len() > least, "{} ties", ties.len());
        for (a, b) in ties {
            assert!(a.int(68, 4) < b.int(68, 4), "{a:?} {b:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-069, NC-GYM-CARD-WORLD-070, NC-GYM-CARD-WORLD-071, NC-GYM-CARD-WORLD-072, NC-GYM-CARD-WORLD-073
#[test]
fn ticks_checkpoints_and_the_end_of_stream_carry_their_numbers_and_times_in_the_file() {
    let p = small(); // 6 days of 4 windows
    let (records, _) = written("control", &p, &mixed);
    let start_s = u64::from(JAN_1) * 86_400;
    let ticks: Vec<_> = of_kind(&records, (TICK, 0)).iter().map(|r| (r.sequence(), r.at_ns())).collect();
    assert_eq!(ticks, (0..=24).map(|k| (k + 1, (start_s + k * 21_600) * 1_000_000_000)).collect::<Vec<_>>());
    let checkpoints: Vec<usize> = (0..records.len()).filter(|i| records[*i].kind().0 == CHECKPOINT).collect();
    assert_eq!(checkpoints.len(), 7);
    for (d, i) in checkpoints.into_iter().enumerate() {
        let at_ns = (start_s + d as u64 * 86_400) * 1_000_000_000;
        assert_eq!((records[i].sequence(), records[i].at_ns()), (d as u64 + 1, at_ns));
        assert_eq!((records[i - 1].kind().0, records[i - 1].at_ns()), (TICK, at_ns));
    }
    let end = of_kind(&records, (END, 0));
    assert_eq!(end, [*records.last().unwrap()]);
    assert_eq!((end[0].sequence(), end[0].at_ns()), (0, (start_s + 6 * 86_400) * 1_000_000_000));
}

// @spec NC-GYM-CARD-WORLD-074
#[test]
fn every_record_control_records_included_is_sealed_with_a_crc_that_matches() {
    let (records, _) = written("crc", &small(), &mixed);
    assert!(records.len() > 200);
    for (i, r) in records.iter().enumerate() {
        assert_eq!(r.0[44], 0x01, "record {i} has CRC_PRESENT and no other flag");
        assert_eq!(r.int(40, 4), u64::from(crc(&r.0)), "record {i}");
    }
}

// @spec NC-GYM-CARD-WORLD-075
#[test]
fn every_field_and_payload_byte_the_rules_list_as_zero_is_zero() {
    let (records, _) = written("zeros", &small(), &mixed);
    let mut kinds = BTreeSet::new();
    for (i, r) in records.iter().enumerate() {
        let kind = r.kind();
        kinds.insert(kind);
        assert_eq!(r.0[45..64], [0; 19], "record {i}: DLQ fields and scratch");
        assert_eq!(r.int(32, 8), 0, "record {i}: secondary_value");
        match kind {
            (OPEN, _) => assert_eq!(r.payload()[1..], [0; 63], "record {i}"),
            (REQUEST | CLEARING, _) => assert_eq!(r.payload()[16..], [0; 48], "record {i}"),
            _ => {
                assert_eq!(r.0[16..22], [0; 6], "record {i}: domain_id, category_code");
                assert_eq!(r.0[23..40], [0; 17], "record {i}: layout_id, primary_value, secondary_value");
                assert_eq!(r.payload(), [0; 64], "record {i}");
            }
        }
        if (OPEN..=CLEARING).contains(&kind.0) {
            assert_eq!((r.status(), r.0[23]), (0x01, 0xA0), "record {i}");
        }
    }
    assert_eq!(kinds.len(), 7, "every kind occurs: {kinds:?}");
}

// ---- payments

/// What a new oracle says of a finished file: the approved requests by account and number, and every statement by
/// account and closing day.
fn replayed(p: &WorldParams, file: &[Rec]) -> (BTreeSet<(u32, u32)>, BTreeMap<(u32, u32), Bill>) {
    let mut oracle = OracleModel::new(p).unwrap();
    let (mut approved, mut bills) = (BTreeSet::new(), BTreeMap::new());
    for (i, r) in file.iter().enumerate() {
        let answer = oracle.push(&r.0);
        assert!(!answer.dead_lettered, "record {i}");
        if answer.egress {
            let account = r.domain() - 1;
            approved.insert((account, r.int(68, 4) as u32 - approval(p, account, 0)));
        }
        if r.kind().0 == TICK && r.at_ns() % 86_400_000_000_000 == 0 {
            for (a, s) in (0..p.accounts).filter_map(|a| oracle.last_statement(a).map(|s| (a, s))) {
                bills.insert((a, s.closing_day), Bill { closing: s.closing_day, due: s.due_day, balance: s.new_balance, minimum: s.minimum_due });
            }
        }
    }
    (approved, bills)
}

/// A small version 2 world: the set `payments` with 9 accounts.
fn paying() -> WorldParams {
    WorldParams { accounts: 9, ..payments() }
}

/// A statement for every account and closing day: some without a balance, the others above any limit.
fn billed(account: u32, closing: u32) -> Bill {
    let balance = i64::from((account + closing) % 4) * 60_000_001;
    Bill { closing, due: closing + 22 + account % 10, balance, minimum: if balance > 0 { 2_500 + account } else { 0 } }
}

// @spec NC-GYM-CARD-WORLD-249, NC-GYM-CARD-WORLD-250
#[test]
fn a_version_one_stream_holds_no_payment_and_its_model_is_asked_for_no_statement() {
    let p = WorldParams { rules: Rules::V1, ..paying() };
    let mut model = Stub::new(&p, &mixed); // It panics when it is asked for a statement.
    let dir = fresh("version-one");
    let manifest = generate_with(&p, &dir, &mut model).unwrap();
    assert_eq!(model.statements.take(), []);
    assert_eq!(of_kind(&read(&dir), (PAYMENT, 5)), []);
    assert_eq!((manifest.records.payment, manifest.world.payments, manifest.world.payments_beyond_range), (0, 0, 0));
}

// @spec NC-GYM-CARD-WORLD-253, NC-GYM-CARD-WORLD-270, NC-GYM-CARD-WORLD-271, NC-GYM-CARD-WORLD-277
// @spec NC-GYM-CARD-WORLD-416, NC-GYM-CARD-WORLD-417
#[test]
fn a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick() {
    let of_4 = at_4(&paying(), 7, 250);
    let limited = |permille, first_day| at_5(&of_4, limit_settings(permille, (1, 65_535), first_day, 5));
    // The range has 66 days, 0 to 65: some limits of the last world lie beyond it.
    let of_5 = [limited(0, 0), limited(500, 0), limited(1_000, 30), limited(1_000, 63)];
    for p in [paying(), at_3(&paying(), 3_000, 4_100), at_4(&paying(), 7, 0), of_4.clone()].into_iter().chain(of_5) {
        is_the_expected_stream(&p);
    }
}

fn is_the_expected_stream(p: &WorldParams) {
    let dir = fresh(&format!("version-{}-{}-{:?}", p.rules.version(), requests(p).iter().filter(|(x, _)| never_cleared(p, x)).count(), p.rules.limits()));
    let bill = |a, closing| Some(billed(a, closing));
    let mut model = Stub { bill: Some(&bill), ..Stub::new(p, &mixed) };
    let manifest = generate_with(p, &dir, &mut model).unwrap();
    let (events, [_, beyond]) = events_with(p, &mixed, &billed);
    let (got, want) = (read(&dir), records(p, &events));
    for (i, (got, want)) in got.iter().zip(&want).enumerate() {
        assert_eq!(got, &Rec(*want), "record {i}");
    }
    assert_eq!(got.len(), want.len());
    assert_eq!(model.asked, got, "the model sees the payments too");
    let payments = of_kind(&got, (PAYMENT, 5)).len() as u64;
    assert!(payments > 10 && beyond > 0);
    assert_eq!((manifest.records.payment, manifest.world.payments, manifest.world.payments_beyond_range), (payments, payments, beyond));
    let limits = of_kind(&got, (LIMIT, 6));
    assert_eq!((manifest.records.limit_set, manifest.world.limits_beyond_range), (limits.len() as u64, limits_beyond(p)));
    for r in limits {
        assert_eq!((r.status(), r.0[23], r.payload(), r.int(32, 8)), (0x01, 0xA0, &[0; 64][..], 0), "{r:?}");
    }
    // The question comes behind the TICK that ends the closing day and before the CHECKPOINT, by account.
    let mut questions = Vec::new();
    for (i, r) in got.iter().enumerate().filter(|(_, r)| r.kind().0 == TICK && r.at_ns() % 86_400_000_000_000 == 0) {
        let ended = (r.at_ns() / 86_400_000_000_000) as u32 - 1;
        questions.extend((0..9).filter(|a| closings(p, *a).iter().any(|(closing, _)| *closing == ended)).map(|a| (i + 1, a)));
    }
    assert_eq!(model.statements.take(), questions);
}

// @spec NC-GYM-CARD-WORLD-254, NC-GYM-CARD-WORLD-255
#[test]
fn a_statement_the_generator_cannot_believe_ends_the_call_with_70_and_leaves_what_stood_there() {
    // No statement shows a balance, so no payment is written before the call ends.
    let p = paying();
    let quiet = |closing| Bill { closing, due: closing + 25, balance: 0, minimum: 0 };
    let last = closings(&p, 4).last().unwrap().0;
    let none = |a, closing| if (a, closing) == (4, last) { None } else { Some(quiet(closing)) };
    let other_day = |_, closing| Some(quiet(closing - 1));
    let due = |_, closing| Some(Bill { due: closing + 21, ..quiet(closing) });
    let minimum = |_, closing| Some(Bill { balance: 1, ..quiet(closing) });
    let bills: [(&str, &dyn Fn(u32, u32) -> Option<Bill>); 4] =
        [("none", &none), ("closing day", &other_day), ("due day", &due), ("minimum", &minimum)];
    for (name, bill) in bills {
        let model = || Stub { bill: Some(bill), ..Stub::new(&p, &mixed) };
        let dir = fresh("unbelievable");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ingress.bin"), b"an older stream without a manifest").unwrap();
        std::fs::write(dir.join("ingress.bin.tmp"), b"a leftover").unwrap();
        assert_eq!(generate_with(&p, &dir, &mut model()).unwrap_err().exit, 70, "{name}");
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left, ["ingress.bin"], "{name}");
        assert_eq!(std::fs::read(dir.join("ingress.bin")).unwrap(), b"an older stream without a manifest", "{name}");
        // Directories the call made go, with the parents it made, and no other.
        let stood = fresh("unbelievable-new");
        std::fs::create_dir_all(&stood).unwrap();
        assert_eq!(generate_with(&p, &stood.join("made/run"), &mut model()).unwrap_err().exit, 70, "{name}");
        assert_eq!(std::fs::read_dir(&stood).expect("a directory that stood there stays").count(), 0, "{name}");
    }
}

// ---- with the oracle

// @spec NC-GYM-CARD-WORLD-052
#[test]
fn generate_is_generate_with_and_a_new_oracle_each_time() {
    let p = small();
    let by_hand = fresh("oracle-by-hand");
    let manifest = generate_with(&p, &by_hand, &mut OracleModel::new(&p).unwrap()).unwrap();
    assert!(manifest.world.requests_expected_approved > 0 && manifest.world.requests_expected_declined > 0);
    for name in ["oracle-first", "oracle-second"] {
        let dir = fresh(name);
        assert_eq!(generate(&p, &dir), Ok(manifest.clone()));
        assert_eq!(read(&dir), read(&by_hand));
    }
}

/// The manifest of the default world, copied from `world-design.md` §6.1.
const DEFAULT_WORLD: &str = "\
format = 1
kind = well-formed
generator_version = 1
rules_version = 1
seed = 4341524459454152
accounts = 1000
start_date = 2028-01-01
end_date = 2028-01-31
settlement_period_s = 3600
approvals_per_account = 256
issuers = 4
merchants = 500
limit_bands = 40:50000:150000,40:160000:800000,20:810000:2500000
limit_step = 10000
cycle_day_min = 1
cycle_day_max = 28
activity_classes = 60:300,30:1200,10:4000
candidates_per_day = 24
hour_weights = 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3
burst_permille = 5
burst_size_min = 2
burst_size_max = 20
burst_gap_max_s = 90
categories = 5411:30:500:20000,5812:22:800:12000,5541:12:1500:9000,5999:12:500:25000,4111:10:200:1000,4899:8:500:6000,5732:4:2000:150000,4511:2:8000:120000
submission_step_s = 900
clearing_lag_weights = 55,30,10,3,2
prompt_permille = 20
prompt_max_s = 600
statements_per_account = 1
slot_count = 259001
records_total = 81955
records_account_open = 1000
records_auth_decide = 30131
records_auth_record = 30131
records_clearing = 19915
records_tick = 745
records_checkpoint = 32
records_end_of_stream = 1
records_other = 0
requests = 30131
requests_expected_approved = 20734
requests_expected_declined = 9397
clearings = 19915
clearings_beyond_range = 819
ingress_bytes = 10490240
ingress_sha256 = d55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b2
identity = a2da5c64d2e904dbdb296c92de9fc20db6baf87cac294cb31644be7e5d8a37fb
";

// @spec NC-GYM-CARD-WORLD-213
#[test]
fn the_default_world_has_the_manifest_the_design_prints() {
    let dir = fresh("default-world");
    generate(&WorldParams::slice(), &dir).unwrap();
    let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
    for (got, want) in text.lines().zip(DEFAULT_WORLD.lines()) {
        assert_eq!(got, want);
    }
    assert_eq!(text, DEFAULT_WORLD);
}

/// `ingress_sha256` of the reference stream, by generator version (`world-design.md` §3.4).
const REFERENCE_STREAM: &[(u32, &str)] = &[(1, "261be2910735187a25c606f6fa6af9a86f285d1e1de82ffbf363475b746cc147")];

/// `ingress_sha256` of the reference stream with every mutation kind of rules version 1 once under mutation seed 1, by
/// generator version. The digest of a version is entered here when `mutate` first makes the stream.
const MUTATED_REFERENCE_STREAM: &[(u32, &str)] = &[(1, "d6d60229064fd8355624dd3385577f2b10bfd42afa6d51d34076cccb6a744add")];

/// The digest held for this program's generator version.
fn held(digests: &[(u32, &'static str)]) -> &'static str {
    digests.iter().find(|(version, _)| *version == GENERATOR_VERSION).expect("a digest is held for the current GENERATOR_VERSION").1
}

fn reference() -> WorldParams {
    WorldParams {
        accounts: 24,
        end_date: JAN_1 + 7,
        settlement_period_s: 14_400,
        approvals_per_account: 64,
        burst_permille: 100,
        cycle_day_min: 5,
        cycle_day_max: 7,
        ..slice()
    }
}

// @spec NC-GYM-CARD-WORLD-023
#[test]
fn the_reference_stream_has_the_digest_held_for_this_generator_version() {
    let manifest = generate(&reference(), &fresh("reference")).unwrap();
    assert_eq!(manifest.records.total, 1_358);
    assert_eq!(hex(&manifest.ingress_sha256), held(REFERENCE_STREAM), "raise GENERATOR_VERSION when the bytes change");
}

// @spec NC-GYM-CARD-WORLD-206
#[test]
fn the_reference_stream_with_every_mutation_once_has_the_digest_held_for_this_generator_version() {
    let (base, dir) = (fresh("reference-base"), fresh("reference-mutated"));
    generate(&reference(), &base).unwrap();
    let request = MutationRequest { seed: 1, kinds: mutation_kinds(1).iter().map(|kind| ((*kind).to_owned(), 1)).collect() };
    let digest = hex(&mutate(&base, &dir, &request).unwrap().ingress_sha256);
    println!("ingress_sha256 = {digest}");
    assert_eq!(digest, held(MUTATED_REFERENCE_STREAM), "raise GENERATOR_VERSION when the bytes change");
}

/// `ingress_sha256` and stream identity of the set `payments`, by generator version (`world-design.md` §3.4).
const PAYMENTS_STREAM: &[(u32, &str, &str)] = &[(
    1,
    "0732c50641e1b074e8ab4a6c7483427a39263881f728d51714d027cf109348fe",
    "34eb642fac1465e372dfe195800d81707992c998ff10033d795ea827d8f4d6eb",
)];

// @spec NC-GYM-CARD-WORLD-247
#[test]
fn the_set_payments_has_the_digest_and_the_identity_held_for_this_generator_version() {
    let (p, dir) = (payments(), fresh("payments"));
    assert_eq!(p, WorldParams::payments());
    let manifest = generate(&p, &dir).unwrap();
    // The values pin bytes; that these are the right ones is shown by the second telling under the oracle's answers.
    let file = read(&dir);
    let (approved, bills) = replayed(&p, &file);
    let (events, beyond) = events_with(&p, &|a, n| approved.contains(&(a, n)), &|a, closing| bills[&(a, closing)]);
    assert!(file.iter().map(|r| r.0).eq(records(&p, &events)), "the file is not the expected stream");
    let world = &manifest.world;
    assert_eq!((world.requests_expected_approved, [world.clearings_beyond_range, world.payments_beyond_range]), (approved.len() as u64, beyond));
    assert_eq!(check(&dir.join("ingress.bin"), &manifest), Ok(Vec::new()));
    let got = (hex(&manifest.ingress_sha256), hex(&manifest.identity()));
    println!("ingress_sha256 = {}, identity = {}", got.0, got.1);
    let held = PAYMENTS_STREAM.iter().find(|(version, ..)| *version == GENERATOR_VERSION).expect("values are held for the current GENERATOR_VERSION");
    assert_eq!((got.0.as_str(), got.1.as_str()), (held.1, held.2), "raise GENERATOR_VERSION when the bytes change");
}

// @spec NC-GYM-CARD-WORLD-310
#[test]
fn the_variant_whose_late_payments_are_overtaken_is_a_well_formed_stream() {
    let Rules::V2(set) = payments().rules else { unreachable!() };
    let set = PaymentParams { payer_classes: vec![PayerClass { behaviour: Behaviour::Late, weight: 1 }], payment_late_max_days: 31, ..set };
    let dir = fresh("overtaken");
    let p = WorldParams { accounts: 128, rules: Rules::V2(set), ..payments() };
    let manifest = generate(&p, &dir).unwrap();
    assert_eq!(check(&dir.join("ingress.bin"), &manifest), Ok(Vec::new()));
    let (_, bills) = replayed(&p, &read(&dir));
    assert!(overtaken(&p, &|a, closing| bills[&(a, closing)]) > 0, "a payment stands behind one for a later statement");
}
