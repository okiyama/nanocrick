// lane: world-gen
//! `generate` (`world-design.md` §4, §5, §11).

use super::draw::{Concern, Draws};
use super::files::{inspect_target, write_manifest, Files, Nowhere, OsFiles, StreamWriter, Target};
use super::population::{account, merchant, Account, Merchant};
use super::purchases::{each_attempt, end_ms, largest_count, midnight_ms, Attempt, DAY_MS};
use super::{Derivation, Kind, LimitParams, Manifest, OracleModel, PaymentParams, RecordCounts, ReferenceModel, StatementAsked, WorldCounts, WorldError, WorldParams};
use crate::wire::date::dom;
use crate::wire::record::{account_open, checkpoint, classify, end_of_stream, limit_set, payment, tick, to_bytes};
use crate::wire::{Leg, RunConstants, RunParams};
use nanocrick::WireRecord;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::path::{Path, PathBuf};

mod payments;
use payments::{answer, believable, payer, Payer};

/// Raised whenever equal parameters produce different bytes (§3.4; WORLD-205).
// @spec NC-GYM-CARD-WORLD-205
pub const GENERATOR_VERSION: u32 = 1;

/// Nanoseconds in a millisecond, the resolution of the world's times (§4.3).
const MS_NS: u64 = 1_000_000;

/// Writes the well-formed stream of `params` and its manifest into `dir`, or finds them there, and returns
/// the manifest (§1, §4, §5; WORLD-003 to WORLD-105, WORLD-198 to WORLD-213). The model is a new
/// [`OracleModel`] (WORLD-052).
// @spec NC-GYM-CARD-WORLD-052
pub fn generate(params: &WorldParams, dir: &Path) -> Result<Manifest, WorldError> {
    generate_through(params, dir, &|params| Ok(Box::new(OracleModel::new(params)?)))
}

/// [`generate`] with the maker of its model as an argument, called after the parameters are accepted and
/// before the target directory is looked at, so that a test can hand in a maker that refuses (§4.5).
// @spec NC-GYM-CARD-WORLD-207
fn generate_through(
    params: &WorldParams,
    dir: &Path,
    make: &dyn Fn(&WorldParams) -> Result<Box<dyn ReferenceModel>, WorldError>,
) -> Result<Manifest, WorldError> {
    params.validate()?;
    generate_with(params, dir, &mut *make(params)?)
}

/// As [`generate`], with the given model, which must not have seen a record (§4.5; WORLD-051 to WORLD-063).
pub fn generate_with(params: &WorldParams, dir: &Path, model: &mut dyn ReferenceModel) -> Result<Manifest, WorldError> {
    generate_with_files(params, dir, model, &mut OsFiles)
}

/// The SHA-256 of the `ingress.bin` that [`generate`] finds in `dir` or would write there. It refuses what `generate`
/// refuses and writes nothing (§5.4, *The target of a mutated fixture*).
pub(crate) fn stream_sha256(params: &WorldParams, dir: &Path) -> Result<[u8; 32], WorldError> {
    params.validate()?;
    Ok(generate_with_files(params, dir, &mut OracleModel::new(params)?, &mut Nowhere)?.ingress_sha256)
}

/// [`generate_with`] over the given file operations (§5.4). The checks stand in the order of §5.4, and
/// nothing is written before the last of them has passed.
// @spec NC-GYM-CARD-WORLD-003, NC-GYM-CARD-WORLD-055, NC-GYM-CARD-WORLD-080, NC-GYM-CARD-WORLD-237, NC-GYM-CARD-WORLD-255
pub(crate) fn generate_with_files(
    params: &WorldParams,
    dir: &Path,
    model: &mut dyn ReferenceModel,
    files: &mut dyn Files,
) -> Result<Manifest, WorldError> {
    params.validate()?;
    let requested = |found: &Manifest| {
        found.kind() == Kind::WellFormed
            && found.generator_version == GENERATOR_VERSION
            && found.params == *params
    };
    if let Target::Done(manifest) = inspect_target(dir, &requested)? {
        return Ok(manifest);
    }
    params.check_approvals(largest_count(params))?;

    let made = missing_directories(dir);
    write(params, dir, model, files).inspect_err(|_| {
        // Deepest first. A directory that holds anything stays: `remove_dir` takes empty ones only.
        for dir in &made {
            let _ = std::fs::remove_dir(dir);
        }
    })
}

/// The directory and those of its parents that do not exist, deepest first.
fn missing_directories(dir: &Path) -> Vec<PathBuf> {
    dir.ancestors().take_while(|d| !d.as_os_str().is_empty() && !d.exists()).map(Path::to_path_buf).collect()
}

/// Steps 1 to 3 of §5.4 for accepted parameters and a directory without a manifest.
fn write(params: &WorldParams, dir: &Path, model: &mut dyn ReferenceModel, files: &mut dyn Files) -> Result<Manifest, WorldError> {
    // Neither the tag nor a late fee amount nor the term of a hold influences how a record is encoded; the real tag needs the finished manifest.
    let (late_fee_first, late_fee_repeat) = params.rules.late_fees().map_or((0, 0), |fees| (fees.late_fee_first, fees.late_fee_repeat));
    let run = RunParams {
        accounts: params.accounts,
        start_day: params.start_date,
        days: params.days(),
        approvals: params.approvals_per_account,
        issuers: params.issuers,
        rules_version: params.rules.version(),
        late_fee_first,
        late_fee_repeat,
        hold_days: params.rules.holds().map_or(0, |holds| holds.hold_days),
        run_tag: 1,
    };
    let ids = RunConstants::new(&run).map_err(|e| WorldError::new(70, format!("the rules refuse accepted parameters: {e}")))?;
    let mut writer = StreamWriter::create(&mut *files, dir)?;
    let mut scribe = Scribe { ids: &ids, model, writer: &mut writer, records: RecordCounts::default() };
    let told = play(params, &mut scribe);
    let records = scribe.records;
    let world = match told {
        Ok(world) => world,
        Err(e) => {
            writer.abandon();
            return Err(e);
        }
    };
    let facts = writer.finish()?;
    let manifest = Manifest {
        generator_version: GENERATOR_VERSION,
        params: params.clone(),
        statements_per_account: params.statements_per_account(),
        slot_count: params.slot_count(),
        records,
        world,
        ingress_bytes: facts.bytes,
        ingress_sha256: facts.sha256,
        derivation: Derivation::None,
    };
    write_manifest(files, dir, &manifest)?;
    Ok(manifest)
}

/// Encodes the world: every record goes to the reference model and then to the file (§4.5).
// @spec NC-GYM-CARD-WORLD-051, NC-GYM-CARD-WORLD-053, NC-GYM-CARD-WORLD-054
struct Scribe<'a, 'f> {
    ids: &'a RunConstants,
    model: &'a mut dyn ReferenceModel,
    writer: &'a mut StreamWriter<'f>,
    records: RecordCounts,
}

impl Scribe<'_, '_> {
    /// Whether the model puts the record in egress.
    fn push(&mut self, record: &WireRecord) -> Result<bool, WorldError> {
        let answer = self.model.push(to_bytes(record));
        if answer.dead_lettered {
            return Err(WorldError::new(70, format!("the reference model dead-letters the record at position {}", self.records.total)));
        }
        self.writer.push(record)?;
        self.records.add(classify(record, self.ids.rules_version()));
        Ok(answer.egress)
    }
}

impl Listener for Scribe<'_, '_> {
    fn tell(&mut self, event: &Event) -> Result<bool, WorldError> {
        let (first, second) = encode(self.ids, event);
        let egress = self.push(&first)?;
        if let Some(second) = &second {
            self.push(second)?;
        }
        Ok(egress)
    }
    fn statement(&mut self, account: u32) -> Option<StatementAsked> {
        self.model.last_statement(account)
    }
}

/// The sealed records of an event: one, or the two legs of a request (§4.4, §5.3).
// @spec NC-GYM-CARD-WORLD-027, NC-GYM-CARD-WORLD-045, NC-GYM-CARD-WORLD-046, NC-GYM-CARD-WORLD-047, NC-GYM-CARD-WORLD-048
// @spec NC-GYM-CARD-WORLD-049, NC-GYM-CARD-WORLD-050, NC-GYM-CARD-WORLD-058, NC-GYM-CARD-WORLD-059, NC-GYM-CARD-WORLD-074
// @spec NC-GYM-CARD-WORLD-075, NC-GYM-CARD-WORLD-270, NC-GYM-CARD-WORLD-418
fn encode(ids: &RunConstants, event: &Event) -> (WireRecord, Option<WireRecord>) {
    let leg = |message: u64, at_ns: u64, number: u32, mcc: u16, attempt: &Attempt| Leg {
        sequence_id: message,
        timestamp_ns: at_ns,
        amount: attempt.amount,
        account_slot: ids.auth(attempt.account),
        approval_slot: ids.approval(attempt.account, number),
        merchant: attempt.merchant,
        mcc,
        issuer: ids.issuer_of(attempt.account),
    };
    match event {
        Event::Tick { number, at_ns } => (tick(*number, *at_ns), None),
        Event::Checkpoint { epoch, at_ns } => (checkpoint(*epoch, *at_ns), None),
        Event::Open { message, at_ns, account, holder } => {
            (account_open(*message, *at_ns, ids.auth(*account), holder.limit, holder.cycle_day), None)
        }
        Event::Request { message, number, mcc, attempt } => {
            let leg = leg(*message, attempt.time_ms.wrapping_mul(MS_NS), *number, *mcc, attempt);
            (leg.auth_decide(), Some(leg.auth_record()))
        }
        Event::Clearing { message, at_ns, number, mcc, attempt } => (leg(*message, *at_ns, *number, *mcc, attempt).clearing(), None),
        Event::Payment { message, at_ns, account, number, amount } => {
            (payment(*message, *at_ns, ids.ledger(*account), ids.auth(*account), *number, *amount), None)
        }
        Event::Limit { message, at_ns, account, limit } => (limit_set(*message, *at_ns, ids.auth(*account), *limit), None),
        Event::End { at_ns } => (end_of_stream(*at_ns), None),
    }
}

/// One step of the stream before it is encoded: a control record, or a message with all its legs (§5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// A TICK.
    Tick { number: u64, at_ns: u64 },
    /// A CHECKPOINT.
    Checkpoint { epoch: u64, at_ns: u64 },
    /// An account's opening message.
    Open { message: u64, at_ns: u64, account: u32, holder: Account },
    /// An authorization request, request `number` of its account.
    Request { message: u64, number: u32, mcc: u16, attempt: Attempt },
    /// The clearing of that request.
    Clearing { message: u64, at_ns: u64, number: u32, mcc: u16, attempt: Attempt },
    /// A payment, payment `number` of its account.
    Payment { message: u64, at_ns: u64, account: u32, number: u16, amount: i64 },
    /// The request limit an account is given.
    Limit { message: u64, at_ns: u64, account: u32, limit: i64 },
    /// The END_OF_STREAM.
    End { at_ns: u64 },
}

/// Who hears the world and speaks for the reference model (§4.5).
pub(crate) trait Listener {
    /// Takes the next event. For a request the answer is whether the model put its `AUTH_DECIDE` leg in
    /// egress; the answer to any other event is not looked at.
    fn tell(&mut self, event: &Event) -> Result<bool, WorldError>;
    /// The statement the account cut last, as of the last event. Asked at rules versions 2 to 5 only.
    fn statement(&mut self, account: u32) -> Option<StatementAsked>;
}

/// The place of a waiting message among those of its instant (§5.1): the ranks 3 to 6, then the keys of
/// the rank. Approval slot ids ascend by account and then by request number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Request { account: u32, key_day: u32, candidate: u32 },
    Clearing { account: u32, number: u32 },
    Payment { account: u32, closing_day: u32, second: bool },
    Limit { account: u32 },
}

/// What a waiting message says.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Content {
    Request(Attempt),
    /// The clearing of request `number` of the attempt's account.
    Clearing { number: u32, attempt: Attempt },
    Payment { account: u32, amount: i64 },
    Limit { account: u32, limit: i64 },
}

/// A message that waits for its time. Time and place are unique, so the content never decides the order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Waiting {
    at_ms: u64,
    place: Place,
    content: Content,
}

/// The time of the clearing of an attempt, also when it lies beyond the range (§4.4).
// @spec NC-GYM-CARD-WORLD-060, NC-GYM-CARD-WORLD-061
fn clearing_ms(params: &WorldParams, attempt: &Attempt, merchant: &Merchant) -> u64 {
    let key = [u64::from(attempt.account), u64::from(attempt.key_day), u64::from(attempt.candidate)];
    let mut draws = Draws::new(params.seed, Concern::Clearing, &key);
    if draws.chance(params.prompt_permille) {
        let delay_s = draws.below(u64::from(params.prompt_max_s)).wrapping_add(1);
        return attempt.time_ms.wrapping_add(delay_s.wrapping_mul(1000));
    }
    let lag = (draws.weighted(params.clearing_lag_weights.iter().copied()) as u64).wrapping_add(1);
    let day = (attempt.time_ms / DAY_MS).wrapping_add(lag);
    day.wrapping_mul(DAY_MS).wrapping_add(u64::from(merchant.submission_s).wrapping_mul(1000))
}

/// Whether nobody ever submits a clearing for this attempt, should it be approved (§4.4).
// @spec NC-GYM-CARD-WORLD-378, NC-GYM-CARD-WORLD-380
fn is_never_cleared(params: &WorldParams, attempt: &Attempt) -> bool {
    let key = [u64::from(attempt.account), u64::from(attempt.key_day), u64::from(attempt.candidate)];
    params.rules.holds().is_some_and(|holds| Draws::new(params.seed, Concern::Uncleared, &key).chance(holds.uncleared_permille))
}

/// When this account's requests are limited and to how many per cycle, also when the time lies beyond the range; `None` for
/// an account without a limit (§4.7).
// @spec NC-GYM-CARD-WORLD-414, NC-GYM-CARD-WORLD-415
fn request_limit(params: &WorldParams, settings: &LimitParams, account: u32) -> Option<(u64, i64)> {
    let mut draws = Draws::new(params.seed, Concern::RequestLimit, &[u64::from(account)]);
    let limited = draws.chance(settings.request_limit_permille);
    let more = draws.below(u64::from(settings.request_limit_max.wrapping_sub(settings.request_limit_min)).wrapping_add(1));
    let day = u64::from(settings.request_limit_first_day).wrapping_add(draws.below(u64::from(settings.request_limit_spread_days)));
    let at_ms = midnight_ms(params.start_date).wrapping_add(day.wrapping_mul(DAY_MS)).wrapping_add(draws.below(DAY_MS));
    limited.then_some((at_ms, i64::from(settings.request_limit_min).wrapping_add(more as i64)))
}

/// Tells the listener the world in stream order (§4.4, §5). The first error of the listener ends the call.
/// `params` must be accepted ones.
///
/// It holds the accounts, the merchants and the messages that wait: one key day of attempts, the bursts
/// that run past it, the clearings and payments to come and the limits.
// @spec NC-GYM-CARD-WORLD-028, NC-GYM-CARD-WORLD-029, NC-GYM-CARD-WORLD-043, NC-GYM-CARD-WORLD-044, NC-GYM-CARD-WORLD-056
// @spec NC-GYM-CARD-WORLD-057, NC-GYM-CARD-WORLD-062, NC-GYM-CARD-WORLD-063, NC-GYM-CARD-WORLD-064, NC-GYM-CARD-WORLD-065
// @spec NC-GYM-CARD-WORLD-066, NC-GYM-CARD-WORLD-067, NC-GYM-CARD-WORLD-068, NC-GYM-CARD-WORLD-069, NC-GYM-CARD-WORLD-070
// @spec NC-GYM-CARD-WORLD-071, NC-GYM-CARD-WORLD-072, NC-GYM-CARD-WORLD-073, NC-GYM-CARD-WORLD-249, NC-GYM-CARD-WORLD-250
// @spec NC-GYM-CARD-WORLD-253, NC-GYM-CARD-WORLD-269, NC-GYM-CARD-WORLD-271, NC-GYM-CARD-WORLD-272
// @spec NC-GYM-CARD-WORLD-379, NC-GYM-CARD-WORLD-386, NC-GYM-CARD-WORLD-416, NC-GYM-CARD-WORLD-417
pub(crate) fn play(params: &WorldParams, listener: &mut dyn Listener) -> Result<WorldCounts, WorldError> {
    let accounts: Vec<Account> = (0..params.accounts).map(|a| account(params, a)).collect();
    let merchants: Vec<Merchant> = (0..params.merchants).map(|m| merchant(params, m)).collect();
    let period_ms = u64::from(params.settlement_period_s).wrapping_mul(1000);
    let (start, end) = (midnight_ms(params.start_date), end_ms(params));
    let mut counts = WorldCounts::default();
    let (mut message, mut number, mut epoch) = (0u64, 0u64, 0u64);

    let opened_ns = start.wrapping_sub(period_ms).wrapping_mul(MS_NS);
    for (a, holder) in (0..params.accounts).zip(&accounts) {
        message += 1;
        listener.tell(&Event::Open { message, at_ns: opened_ns, account: a, holder: *holder })?;
    }

    let mut cardholders = params.rules.payments().map(|settings| Cardholders::new(params, settings, &accounts));
    let mut next_number = vec![0u32; accounts.len()];
    let mut next_payment = vec![0u16; accounts.len()];
    let mut waiting: BinaryHeap<Reverse<Waiting>> = BinaryHeap::new();
    if let Some(settings) = params.rules.limits() {
        for account in 0..params.accounts {
            let Some((at_ms, limit)) = request_limit(params, settings, account) else { continue };
            if at_ms < end {
                waiting.push(Reverse(Waiting { at_ms, place: Place::Limit { account }, content: Content::Limit { account, limit } }));
            } else {
                counts.limits_beyond_range += 1;
            }
        }
    }
    let mut boundary = start;
    loop {
        let at_ns = boundary.wrapping_mul(MS_NS);
        number += 1;
        listener.tell(&Event::Tick { number, at_ns })?;
        if boundary % DAY_MS == 0 {
            // The first TICK ends no day of the range.
            if let Some(cardholders) = cardholders.as_mut().filter(|_| boundary > start) {
                let ended = (boundary / DAY_MS).wrapping_sub(1) as u32;
                cardholders.answer(ended, listener, &mut |place, at_ms, account, amount| {
                    if at_ms < end {
                        waiting.push(Reverse(Waiting { at_ms, place, content: Content::Payment { account, amount } }));
                    } else {
                        counts.payments_beyond_range += 1;
                    }
                })?;
            }
            epoch += 1;
            listener.tell(&Event::Checkpoint { epoch, at_ns })?;
            if boundary < end {
                // No attempt is timed before its key day, so this day's are needed only now.
                let key_day = (boundary / DAY_MS) as u32;
                for (a, holder) in (0..params.accounts).zip(&accounts) {
                    each_attempt(params, a, holder.rate, key_day, &merchants, &mut |attempt| {
                        let place = Place::Request { account: a, key_day, candidate: attempt.candidate };
                        waiting.push(Reverse(Waiting { at_ms: attempt.time_ms, place, content: Content::Request(attempt) }));
                    });
                }
            }
        }
        if boundary >= end {
            listener.tell(&Event::End { at_ns })?;
            return Ok(counts);
        }
        boundary = boundary.wrapping_add(period_ms);
        while let Some(Reverse(due)) = waiting.peek().copied().filter(|Reverse(w)| w.at_ms < boundary) {
            waiting.pop();
            message += 1;
            let Waiting { at_ms, content, .. } = due;
            let at_ns = at_ms.wrapping_mul(MS_NS);
            match content {
                Content::Request(attempt) => {
                    let account = attempt.account;
                    let shop = &merchants[attempt.merchant as usize];
                    let n = next_number[account as usize];
                    next_number[account as usize] = n.wrapping_add(1);
                    counts.requests += 1;
                    if !listener.tell(&Event::Request { message, number: n, mcc: shop.mcc, attempt })? {
                        counts.requests_expected_declined += 1;
                        continue;
                    }
                    counts.requests_expected_approved += 1;
                    if is_never_cleared(params, &attempt) {
                        counts.approvals_never_cleared += 1;
                        continue;
                    }
                    let at_ms = clearing_ms(params, &attempt, shop);
                    if at_ms < end {
                        let content = Content::Clearing { number: n, attempt };
                        waiting.push(Reverse(Waiting { at_ms, place: Place::Clearing { account, number: n }, content }));
                    } else {
                        counts.clearings_beyond_range += 1;
                    }
                }
                Content::Clearing { number, attempt } => {
                    counts.clearings += 1;
                    let mcc = merchants[attempt.merchant as usize].mcc;
                    listener.tell(&Event::Clearing { message, at_ns, number, mcc, attempt })?;
                }
                Content::Payment { account, amount } => {
                    // At most 242 for one account (§4.6).
                    let number = next_payment[account as usize];
                    next_payment[account as usize] = number.wrapping_add(1);
                    counts.payments += 1;
                    listener.tell(&Event::Payment { message, at_ns, account, number, amount })?;
                }
                Content::Limit { account, limit } => {
                    listener.tell(&Event::Limit { message, at_ns, account, limit })?;
                }
            }
        }
    }
}

/// The cardholders of a world with payments: how each pays, and how many statements each has had (§4.6).
struct Cardholders<'a> {
    params: &'a WorldParams,
    settings: &'a PaymentParams,
    accounts: &'a [Account],
    payers: Vec<Payer>,
    statements: Vec<u32>,
}

impl<'a> Cardholders<'a> {
    fn new(params: &'a WorldParams, settings: &'a PaymentParams, accounts: &'a [Account]) -> Cardholders<'a> {
        let payers = (0..params.accounts).map(|a| payer(params.seed, settings, a)).collect();
        Cardholders { params, settings, accounts, payers, statements: vec![0; accounts.len()] }
    }
    /// Asks for the statement of every account whose cycle ends with the day `ended` and hands `pay` the place,
    /// time in milliseconds, account and amount of each payment, also beyond the range.
    fn answer(&mut self, ended: u32, listener: &mut dyn Listener, pay: &mut dyn FnMut(Place, u64, u32, i64)) -> Result<(), WorldError> {
        let day_of_month = dom(ended);
        for (account, _) in (0..self.params.accounts).zip(self.accounts).filter(|(_, holder)| holder.cycle_day == day_of_month) {
            let statement = believable(listener.statement(account), account, ended)?;
            let a = account as usize;
            let preceding = self.statements[a];
            self.statements[a] = preceding.wrapping_add(1);
            let Some(payment) = answer(self.params, self.settings, self.payers[a], account, preceding, &statement) else { continue };
            for (amount, second) in [(Some(payment.first), false), (payment.second, true)] {
                if let Some(amount) = amount {
                    pay(Place::Payment { account, closing_day: ended, second }, payment.at_ms, account, amount);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "gen_tests.rs"]
mod tests;
