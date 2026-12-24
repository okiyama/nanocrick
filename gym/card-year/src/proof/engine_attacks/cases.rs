// lane: proof-attacks
//! The cases of the engine attacks (`proof-design.md` §10). The same at every scale (§3).
//!
//! A case prepares one directory, copies it for its raw and its guarded half, does the same damage to both and
//! runs each half on its copy.

use super::super::check::io_error;
use super::super::common::{code, hex};
use super::super::compare::payments::EdgeStream;
use super::super::compare::SinkName;
use super::super::digest::dead_letter_reasons;
use super::super::fixtures::{self, fixture, Fixture};
use super::super::image::{self, Image};
use super::super::predict::{self, Prediction};
use super::super::ProofError;
use super::edit::{self, records, Crc, Edited, Place, FORGED_EPOCH};
use super::judge::Check;
use super::payments;
use super::sides::{changed, snapshot, GuardedEnd, RawEnd, Sides};
use crate::run::{error, files, run_constants};
use crate::wire::{statement_flags, LedgerSlot, RunConstants, SlotKind, StatementSlot, WorldSlot};
use crate::world::Manifest;
use nanocrick::abi::status;
use nanocrick::{RunReport, WireRecord};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// One case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    /// The id `--case` takes.
    pub id: &'static str,
    /// The row of §10, `N1` to `N13`.
    pub attack: &'static str,
    /// Whether it needs processes of its own (N11).
    pub processes: bool,
    /// Its assertions, each with the least number of evaluations.
    pub assertions: &'static [(&'static str, u64)],
}

const fn case(id: &'static str, attack: &'static str, assertions: &'static [(&'static str, u64)]) -> Case {
    Case { id, attack, processes: false, assertions }
}

const fn pair(id: &'static str, assertions: &'static [(&'static str, u64)]) -> Case {
    Case { id, attack: "N11", processes: true, assertions }
}

/// Every case, in the order they run.
pub const CASES: &[Case] = &[
    case("n1", "N1", &[("PROOF-305", 1), ("PROOF-497", 1), ("PROOF-304", 1)]),
    case("n2-flip-egress", "N2", &[("PROOF-498", 1), ("PROOF-306", 1), ("PROOF-308", 1)]),
    case("n2-flip-dlq", "N2", &[("PROOF-498", 1), ("PROOF-306", 1), ("PROOF-308", 1)]),
    case("n2-zero-egress", "N2", &[("PROOF-498", 1), ("PROOF-307", 1), ("PROOF-308", 1)]),
    case("n2-zero-dlq", "N2", &[("PROOF-498", 1), ("PROOF-307", 1), ("PROOF-308", 1)]),
    case("n3-middle-stale", "N3", &[("PROOF-309", 1), ("PROOF-330", 1), ("PROOF-312", 1)]),
    case("n3-middle-resealed", "N3", &[("PROOF-310", 1), ("PROOF-311", 1), ("PROOF-330", 1), ("PROOF-312", 1)]),
    case("n3-middle-cleared", "N3", &[("PROOF-310", 1), ("PROOF-311", 1), ("PROOF-330", 1), ("PROOF-312", 1)]),
    case("n3-last-stale", "N3", &[("PROOF-499", 1), ("PROOF-330", 1), ("PROOF-313", 1)]),
    case("n3-last-resealed", "N3", &[("PROOF-500", 1), ("PROOF-311", 1), ("PROOF-330", 1), ("PROOF-313", 1)]),
    case("n3-last-cleared", "N3", &[("PROOF-500", 1), ("PROOF-311", 1), ("PROOF-330", 1), ("PROOF-313", 1)]),
    case("n4-whole", "N4", &[("PROOF-315", 1), ("PROOF-314", 1)]),
    case("n4-trimmed", "N4", &[("PROOF-317", 1), ("PROOF-316", 1)]),
    case("n5-older", "N5", &[("PROOF-501", 1), ("PROOF-318", 1)]),
    case("n5-newer", "N5", &[("PROOF-501", 1), ("PROOF-318", 1)]),
    case("n6", "N6", &[("PROOF-320", 1), ("PROOF-319", 1)]),
    case("n7-egress", "N7", &[("PROOF-502", 1), ("PROOF-321", 1)]),
    case("n7-dlq", "N7", &[("PROOF-502", 1), ("PROOF-321", 1)]),
    case("n8-no-final-checkpoint", "N8", &[("PROOF-323", 1), ("PROOF-330", 1), ("PROOF-322", 1)]),
    case("n8-cut", "N8", &[("PROOF-325", 1), ("PROOF-330", 1), ("PROOF-324", 1)]),
    case("n9-amount", "N9", &[("PROOF-326", 1), ("PROOF-330", 1), ("PROOF-503", 1)]),
    case("n9-tick", "N9", &[("PROOF-327", 1), ("PROOF-330", 1), ("PROOF-504", 1)]),
    case("n10", "N10", &[("PROOF-328", 1), ("PROOF-330", 1), ("PROOF-329", 1)]),
    pair("n11-overlap-raw", &[("PROOF-331", 1), ("PROOF-505", 2)]),
    pair("n11-overlap-runs", &[("PROOF-332", 1), ("PROOF-333", 1)]),
    pair("n11-overlap-lives", &[("PROOF-334", 1), ("PROOF-751", 1)]),
    pair("n11-together-raw", &[]),
    pair("n11-together-runs", &[("PROOF-335", 20), ("PROOF-336", 20)]),
    pair("n11-together-lives", &[("PROOF-335", 20), ("PROOF-336", 20)]),
    case("n12", "N12", &[("PROOF-339", 1), ("PROOF-340", 1), ("PROOF-341", 1)]),
    case("n13-epoch", "N13", &[("PROOF-651", 1), ("PROOF-653", 1)]),
    case("n13-moved", "N13", &[("PROOF-652", 1), ("PROOF-653", 1)]),
    case("n1-payment", "N1", &[("PROOF-305", 1), ("PROOF-922", 1), ("PROOF-304", 1)]),
    case("n2-payment", "N2", &[("PROOF-498", 1), ("PROOF-306", 1), ("PROOF-308", 1)]),
    case("n4-payment", "N4", &[("PROOF-1133", 1), ("PROOF-316", 1)]),
    case("n8-payment", "N8", &[("PROOF-923", 1), ("PROOF-330", 1), ("PROOF-322", 1)]),
    case("n13-skip", "N13", &[("PROOF-920", 1), ("PROOF-653", 1)]),
    case("n13-repeat", "N13", &[("PROOF-921", 1), ("PROOF-653", 1)]),
];

/// Runs one case without processes of its own, in directories it makes below `scratch`. An error is a case that
/// could not be made, never a pass.
// @spec NC-GYM-CARD-PROOF-301, NC-GYM-CARD-PROOF-302, NC-GYM-CARD-PROOF-303, NC-GYM-CARD-PROOF-496
pub fn run(id: &str, sides: &mut dyn Sides, scratch: &Path) -> Result<Vec<Check>, ProofError> {
    let known = CASES.iter().find(|c| c.id == id && !c.processes);
    let case = known.ok_or_else(|| ProofError::usage(format!("{id:?} is no case that runs in one process")))?.id;
    let mut a = Attack { case, sides, scratch, checks: Vec::new() };
    match case {
        "n1" => a.wrong_stream()?,
        "n2-flip-egress" => a.altered_sink(SinkName::Egress, true)?,
        "n2-flip-dlq" => a.altered_sink(SinkName::Dlq, true)?,
        "n2-zero-egress" => a.altered_sink(SinkName::Egress, false)?,
        "n2-zero-dlq" => a.altered_sink(SinkName::Dlq, false)?,
        "n3-middle-stale" => a.forged_epoch(Place::Middle, Crc::Stale)?,
        "n3-middle-resealed" => a.forged_epoch(Place::Middle, Crc::Resealed)?,
        "n3-middle-cleared" => a.forged_epoch(Place::Middle, Crc::Cleared)?,
        "n3-last-stale" => a.forged_epoch(Place::Last, Crc::Stale)?,
        "n3-last-resealed" => a.forged_epoch(Place::Last, Crc::Resealed)?,
        "n3-last-cleared" => a.forged_epoch(Place::Last, Crc::Cleared)?,
        "n4-whole" => a.lost_images()?,
        "n4-trimmed" => a.lost_images_and_ingress()?,
        "n5-older" => a.one_image(true)?,
        "n5-newer" => a.one_image(false)?,
        "n6" => a.other_n()?,
        "n7-egress" => a.short_sink(SinkName::Egress)?,
        "n7-dlq" => a.short_sink(SinkName::Dlq)?,
        "n8-no-final-checkpoint" => a.no_final_checkpoint()?,
        "n8-cut" => a.cut_ingress()?,
        "n9-amount" => a.amount_without_crc()?,
        "n9-tick" => a.tick_without_crc()?,
        "n10" => a.early_end()?,
        "n12" => a.untagged_image()?,
        "n13-epoch" => a.image_of_epoch_0(false)?,
        "n13-moved" => a.image_of_epoch_0(true)?,
        "n1-payment" => a.waiting_payment_of_another_stream()?,
        "n2-payment" => a.altered_dead_payment()?,
        "n4-payment" => a.payment_lost_with_the_images()?,
        "n8-payment" => a.uncovered_payment()?,
        "n13-skip" => a.moved_over_a_payment(true)?,
        "n13-repeat" => a.moved_over_a_payment(false)?,
        _ => return Err(ProofError::new(70, format!("case {case} is in the table and has no code"))),
    }
    Ok(a.checks)
}

/// What an assertion found: `Err` holds what was required and what was found.
type Verdict = Result<(), String>;

fn require(holds: bool, why: impl FnOnce() -> String) -> Verdict {
    if holds {
        Ok(())
    } else {
        Err(why())
    }
}

/// Both sinks of a directory.
fn sinks(dir: &Path) -> Result<[Vec<u8>; 2], String> {
    Ok([sink(dir, files::EGRESS)?, sink(dir, files::DLQ)?])
}

/// Requires egress and the DLQ in `found` to be byte for byte those in `reference`.
fn same_sinks(found: &Path, reference: &Path, of: &str) -> Verdict {
    for ((is, was), name) in sinks(found)?.into_iter().zip(sinks(reference)?).zip([files::EGRESS, files::DLQ]) {
        require(is == was, || format!("{name} was to be that of {of}, found another: {} bytes, required {}", is.len(), was.len()))?;
    }
    Ok(())
}

/// The slots of one kind in an image.
fn slots_of<'a>(image: &'a Image, constants: &RunConstants, kind: SlotKind) -> &'a [u8] {
    let range = constants.slots(kind);
    &image.slots[(range.start as usize).wrapping_mul(64)..(range.end as usize).wrapping_mul(64)]
}

/// A stream and what the oracle says of it.
pub(super) struct Base {
    pub(super) manifest: Manifest,
    pub(super) ingress: Vec<u8>,
    pub(super) prediction: Prediction,
}

impl Base {
    pub(super) fn read(dir: &Path, manifest: Manifest) -> Result<Base, ProofError> {
        let path = dir.join(files::INGRESS);
        let prediction = predict::predict(&mut predict::model(&manifest)?, &path)?;
        Ok(Base { ingress: fixtures::read(&path)?, prediction, manifest })
    }
    /// An epoch from the middle on before whose barrier `sink` has records.
    fn epoch_with(&self, sink: SinkName) -> Result<u64, ProofError> {
        let barriers = &self.prediction.barriers;
        let records = |end: u64| match sink {
            SinkName::Egress => self.prediction.egress.iter().filter(|p| **p < end).count(),
            SinkName::Dlq => self.prediction.dead_letters.iter().filter(|(p, _)| *p < end).count(),
        };
        // The last barrier would leave nothing to go on with.
        let middle = barriers.len() / 2..barriers.len().saturating_sub(1);
        let found = barriers[middle].iter().find(|b| records(b.position) > 0);
        Ok(found.ok_or_else(|| ProofError::new(1, "no epoch from the middle of the stream on has committed records in the sink to attack"))?.epoch_id)
    }
    /// An epoch from the middle on whose cursor is not itself the next approval, and the offset directly after that
    /// approval (N13). Otherwise a move by one record of any kind would do the same.
    fn epoch_before_a_jump(&self) -> Result<(u64, u64), ProofError> {
        let barriers = &self.prediction.barriers;
        let found = barriers[barriers.len() / 2..].iter().find_map(|b| {
            let cursor = b.position.wrapping_add(1);
            let offset = edit::after_next_approval(&self.prediction.egress, cursor)?;
            (offset > cursor.wrapping_add(1)).then_some((b.epoch_id, offset))
        });
        found.ok_or_else(|| ProofError::new(1, "no epoch from the middle of the stream on has another record before the next approval"))
    }
}

const fn file_of(sink: SinkName) -> &'static str {
    match sink {
        SinkName::Egress => files::EGRESS,
        SinkName::Dlq => files::DLQ,
    }
}

/// The fixture an attack on a sink starts from (PROOF-303).
fn fixture_for(sink: SinkName) -> Result<Fixture, ProofError> {
    named(if sink == SinkName::Dlq { "hostile-short" } else { "short" })
}

pub(super) fn named(name: &str) -> Result<Fixture, ProofError> {
    fixture(name).ok_or_else(|| ProofError::new(70, format!("no fixture is named {name:?}")))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), ProofError> {
    std::fs::write(path, bytes).map_err(|e| io_error(path, &e))
}

fn remove(path: &Path) -> Result<(), ProofError> {
    std::fs::remove_file(path).map_err(|e| io_error(path, &e))
}

/// Copies a directory with everything below it.
fn copy(from: &Path, to: &Path) -> Result<(), ProofError> {
    std::fs::create_dir_all(to).map_err(|e| io_error(to, &e))?;
    for (name, bytes) in snapshot(from)? {
        let path = to.join(name);
        let parent = path.parent().unwrap_or(to);
        std::fs::create_dir_all(parent).map_err(|e| io_error(parent, &e))?;
        write(&path, &bytes)?;
    }
    Ok(())
}

/// A sink that a verdict looks at. One that is missing is a finding, not an error of the suite.
fn sink(dir: &Path, name: &str) -> Result<Vec<u8>, String> {
    std::fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"))
}

fn newest(dir: &Path) -> Result<Image, String> {
    let found = image::newest(dir).map_err(|e| e.to_string())?;
    Ok(found.ok_or("no valid savepoint image is left")?.1)
}

fn success(end: &RawEnd) -> Result<&RunReport, String> {
    end.result.as_ref().map_err(|e| format!("the bare engine was to return success, found {}: {}", e.code, e.detail))
}

fn fails_with(end: &RawEnd, code: &str) -> Verdict {
    match &end.result {
        Err(e) if e.code == code => Ok(()),
        Err(e) => Err(format!("the bare engine was to fail with {code}, found {}: {}", e.code, e.detail)),
        Ok(report) => Err(format!("the bare engine was to fail with {code}, found success: {report:?}")),
    }
}

fn began_at(end: &RawEnd, record: u64) -> Verdict {
    require(end.first_record == Some(record), || format!("required to begin at record {record}, found {:?}", end.first_record))
}

fn exits_0(end: &GuardedEnd) -> Verdict {
    require(end.exit == 0, || format!("required exit 0, found {} {:?} {} {:?}", end.exit, end.code, end.message, end.failed))
}

/// The digest on the last line that a guarded run printed.
fn printed_digest(end: &GuardedEnd) -> Result<&str, String> {
    let last = end.text.lines().last().and_then(|line| line.strip_prefix("digest"));
    last.map(str::trim).ok_or_else(|| format!("the run printed no digest: {:?}", end.text))
}

/// Exit 1 with a failed check whose text begins with one of `names`.
fn failed_check(end: &GuardedEnd, names: &[&str]) -> Verdict {
    let named = end.failed.iter().any(|f| names.iter().any(|name| f.starts_with(&format!("{name}:"))));
    require(end.exit == 1 && named, || format!("required exit 1 with a failed check of {names:?}, found exit {} {:?} with {:?}", end.exit, end.code, end.failed))
}

/// Which files a refusal must leave as they were.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unchanged {
    EveryFile,
    Sinks,
    /// The line names none.
    Nothing,
}

impl Unchanged {
    fn verdict(self, changed: &[String]) -> Verdict {
        let sink = |name: &String| [files::EGRESS, files::DLQ].contains(&name.as_str());
        let wrong: Vec<&String> = changed.iter().filter(|name| self == Unchanged::EveryFile || self == Unchanged::Sinks && sink(name)).collect();
        require(wrong.is_empty(), || format!("required unchanged files, found changes in {wrong:?}"))
    }
}

/// How the failed checks of `run` on the last epoch and on the length of the barrier list begin.
const EPOCH_CHECKS: [&str; 2] = ["LastEpoch", "barrier list"];

/// The two copies that the halves of a case run on.
struct Copies {
    raw: PathBuf,
    guarded: PathBuf,
}

impl Copies {
    fn each(&self, mut change: impl FnMut(&Path) -> Result<(), ProofError>) -> Result<(), ProofError> {
        change(&self.raw)?;
        change(&self.guarded)
    }
}

struct Attack<'a> {
    case: &'static str,
    sides: &'a mut dyn Sides,
    scratch: &'a Path,
    checks: Vec<Check>,
}

impl Attack<'_> {
    fn check(&mut self, spec: &'static str, verdict: Verdict) {
        self.checks.push(Check::of(self.case, spec, verdict));
    }

    /// Writes the stream of an attack on payments in the directory `base`.
    // @spec NC-GYM-CARD-PROOF-924, NC-GYM-CARD-PROOF-1132
    fn paying(&mut self, stream: &EdgeStream) -> Result<(PathBuf, Base), ProofError> {
        let dir = self.scratch.join("base");
        let manifest = stream.write(&dir, self.case)?;
        let base = Base::read(&dir, manifest)?;
        Ok((dir, base))
    }

    /// Makes the stream of a fixture in the directory `base`.
    fn base(&mut self, fixture: &Fixture) -> Result<(PathBuf, Base), ProofError> {
        let dir = self.scratch.join("base");
        std::fs::create_dir_all(&dir).map_err(|e| io_error(&dir, &e))?;
        let manifest = self.sides.stream(fixture, &dir)?;
        let base = Base::read(&dir, manifest)?;
        Ok((dir, base))
    }

    fn copies(&self, of: &Path) -> Result<Copies, ProofError> {
        let copies = Copies { raw: self.scratch.join("raw"), guarded: self.scratch.join("guarded") };
        copies.each(|dir| copy(of, dir))?;
        Ok(copies)
    }

    /// Puts an altered stream with its manifest in the place of the base's.
    fn put(&mut self, base: &Manifest, edited: &Edited, copies: &Copies) -> Result<Manifest, ProofError> {
        write(&copies.guarded.join(files::INGRESS), &edited.bytes)?;
        self.sides.describe(base, &copies.guarded, &edited.label)?;
        write(&copies.raw.join(files::INGRESS), &edited.bytes)?;
        self.sides.describe(base, &copies.raw, &edited.label)
    }

    /// The digest of an undisturbed run over the stream in `of`, made in the directory `name`.
    fn undisturbed(&mut self, of: &Path, name: &str) -> Result<(PathBuf, [u8; 32]), ProofError> {
        let dir = self.scratch.join(name);
        std::fs::create_dir_all(&dir).map_err(|e| io_error(&dir, &e))?;
        for file in [files::INGRESS, files::MANIFEST] {
            write(&dir.join(file), &fixtures::read(&of.join(file))?)?;
        }
        self.sides.whole(&dir)?;
        let digest = self.sides.digest(&dir)?;
        Ok((dir, digest))
    }

    /// One guarded run, which has to be refused with exit 65 and this code name.
    fn refusal(&mut self, spec: &'static str, dir: &Path, code: &str, unchanged: Unchanged, names: Option<&str>) -> Result<(), ProofError> {
        let before = snapshot(dir)?;
        let end = self.sides.guarded(dir, false);
        let changes = changed(&before, &snapshot(dir)?);
        let refused = end.exit == 65 && end.code.as_deref() == Some(code);
        let verdict = require(refused, || format!("required exit 65 with {code}, found exit {} {:?} {} {:?}", end.exit, end.code, end.message, end.failed))
            .and_then(|()| unchanged.verdict(&changes))
            .and_then(|()| names.map_or(Ok(()), |word| require(end.message.contains(word), || format!("the message was to name {word}: {}", end.message))));
        self.check(spec, verdict);
        Ok(())
    }

    /// PROOF-330: the oracle, given the complete records, agrees with all that the bare run left.
    fn agrees(&mut self, required_end: Verdict, dir: &Path, manifest: &Manifest, ingress: &[u8]) -> Result<(), ProofError> {
        let verdict = match required_end {
            Ok(()) => self.asks_oracle(dir, manifest, ingress, 0)?,
            Err(why) => Err(why),
        };
        self.check("PROOF-330", verdict);
        Ok(())
    }

    fn asks_oracle(&mut self, dir: &Path, manifest: &Manifest, ingress: &[u8], after: u64) -> Result<Verdict, ProofError> {
        let whole = ingress.len().wrapping_sub(ingress.len() % 128);
        let difference = self.sides.oracle(dir, manifest, &ingress[..whole], after)?;
        Ok(difference.map_or(Ok(()), |why| Err(format!("the oracle does not agree: {why}"))))
    }

    /// Whether the digest of `dir` is `reference`.
    fn has_digest(&mut self, dir: &Path, reference: [u8; 32]) -> Verdict {
        let found = self.sides.digest(dir).map_err(|e| e.to_string())?;
        require(found == reference, || format!("required the digest {}, found {}", hex(&reference), hex(&found)))
    }

    /// N1.
    // @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-497
    fn wrong_stream(&mut self) -> Result<(), ProofError> {
        let (dir, first) = self.base(&named("short")?)?;
        let epoch = first.epoch_with(SinkName::Egress)?;
        self.sides.run_to(&dir, epoch)?;
        let cursor = committed(&dir)?.header.ingress_record_offset;
        let edited = edit::amounts(&first.ingress, cursor, &first.prediction.egress);
        let copies = self.copies(&dir)?;
        let second = self.put(&first.manifest, &edited, &copies)?;
        let alone = [self.undisturbed(&dir, "first-alone")?.0, self.undisturbed(&copies.raw, "second-alone")?.0];

        let end = self.goes_on(&copies.raw, &second, &first.ingress, &edited.bytes, (epoch, cursor))?;
        let differs = || {
            success(&end)?;
            let mixed = sinks(&copies.raw)?;
            for (dir, name) in alone.iter().zip(["first", "second"]) {
                require(sinks(dir)? != mixed, || format!("the sinks were to differ from those of either stream, found those of the {name}"))?;
            }
            Ok(())
        };
        self.check("PROOF-497", differs());
        self.refusal("PROOF-304", &copies.guarded, error::IMAGE_FOREIGN, Unchanged::EveryFile, None)
    }

    /// The bare run of N1 over the second stream: it goes on at the cursor of the first's image, as the oracle predicts
    /// for the first stream up to there and the second after it.
    // @spec NC-GYM-CARD-PROOF-305
    fn goes_on(&mut self, dir: &Path, second: &Manifest, from: &[u8], to: &[u8], (epoch, cursor): (u64, u64)) -> Result<RawEnd, ProofError> {
        let end = self.sides.raw(dir);
        let mut verdict = success(&end).map(|_| ()).and_then(|()| began_at(&end, cursor));
        if verdict.is_ok() {
            let cut = cursor as usize * 128;
            let mixed = [&from[..cut], &to[cut..]].concat();
            verdict = self.asks_oracle(dir, second, &mixed, epoch)?;
        }
        self.check("PROOF-305", verdict);
        Ok(end)
    }

    /// N2.
    // @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-307, NC-GYM-CARD-PROOF-308, NC-GYM-CARD-PROOF-498
    fn altered_sink(&mut self, sink_name: SinkName, flip: bool) -> Result<(), ProofError> {
        let (dir, base) = self.base(&fixture_for(sink_name)?)?;
        let epoch = base.epoch_with(sink_name)?;
        self.altered(&dir, epoch, sink_name, flip, None)
    }

    /// N2 after a first life that ended with `epoch`. Without an `index` the record in the middle is flipped.
    fn altered(&mut self, dir: &Path, epoch: u64, sink_name: SinkName, flip: bool, index: Option<usize>) -> Result<(), ProofError> {
        let (_, reference) = self.undisturbed(dir, "reference")?;
        self.sides.run_to(dir, epoch)?;
        let name = file_of(sink_name);
        let committed = committed_bytes(dir, sink_name)?;
        let mut damaged = fixtures::read(&dir.join(name))?;
        let index = if flip { index.unwrap_or(committed / 128 / 2) } else { 0 };
        if flip {
            // Its amount.
            damaged[index.wrapping_mul(128).wrapping_add(32)] ^= 1;
        } else {
            damaged[..committed].fill(0);
        }
        let copies = self.copies(dir)?;
        copies.each(|dir| write(&dir.join(name), &damaged))?;

        let end = self.sides.raw(&copies.raw);
        let kept = success(&end).and_then(|_| sink(&copies.raw, name)).and_then(|found| {
            require(found.get(..committed) == Some(&damaged[..committed]), || format!("the damaged bytes were to stay in {name}, found others"))
        });
        self.check("PROOF-498", kept);

        let end = self.sides.guarded(&copies.guarded, false);
        let shown = exits_0(&end).and_then(|()| printed_digest(&end)).and_then(|found| {
            require(found != hex(&reference), || format!("required another digest than the undamaged run's, found the same: {found}"))
        });
        self.check(if flip { "PROOF-306" } else { "PROOF-307" }, shown);
        let named = self.sides.compare(&copies.guarded)?;
        self.check("PROOF-308", require(named == Some((sink_name, index as u64)), || format!("compare was to name record {index} of {name}, found {named:?}")));
        Ok(())
    }

    /// N3.
    // @spec NC-GYM-CARD-PROOF-309, NC-GYM-CARD-PROOF-310, NC-GYM-CARD-PROOF-311, NC-GYM-CARD-PROOF-312, NC-GYM-CARD-PROOF-313, NC-GYM-CARD-PROOF-499, NC-GYM-CARD-PROOF-500
    fn forged_epoch(&mut self, place: Place, crc: Crc) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let edited = edit::forged_epoch(&base.ingress, place, crc);
        let copies = self.copies(&dir)?;
        let manifest = self.put(&base.manifest, &edited, &copies)?;
        let epochs = |after: bool| -> Vec<u64> {
            base.prediction.barriers.iter().filter(|b| if after { b.position > edited.at } else { b.position != edited.at }).map(|b| b.epoch_id).collect()
        };

        let end = self.sides.raw(&copies.raw);
        let dead = || Ok::<_, String>(records(&sink(&copies.raw, files::DLQ)?));
        let last_epoch = |required: u64| {
            let found = success(&end)?.last_epoch;
            require(found == required, || format!("required {required} as the last epoch, found {found}"))
        };
        let others = epochs(false);
        let last_other = others.last().copied().unwrap_or(0);
        let (spec, verdict) = match (place, crc) {
            (Place::Middle, Crc::Stale) => ("PROOF-309", last_epoch(last_other).and_then(|()| {
                let committed = success(&end)?.epochs_committed;
                require(committed == others.len() as u64, || format!("required {} commits, found {committed}", others.len()))?;
                let forged: Vec<u16> = dead()?.iter().filter(|r| is_checkpoint(r) && r.sequence_id == FORGED_EPOCH).map(|r| r.dlq_reason).collect();
                require(forged == [4], || format!("the forged CHECKPOINT was to be dead-lettered once with reason 4, found reasons {forged:?}"))
            })),
            (Place::Middle, _) => ("PROOF-310", success(&end).and_then(|_| {
                let found: Vec<(u64, u16)> = dead()?.iter().filter(|r| is_checkpoint(r)).map(|r| (r.sequence_id, r.dlq_reason)).collect();
                let required: Vec<(u64, u16)> = epochs(true).into_iter().map(|id| (id, 9)).collect();
                require(found == required, || format!("the CHECKPOINTs dead-lettered, with their reasons, were to be {required:?}, found {found:?}"))
            })),
            (Place::Last, Crc::Stale) => ("PROOF-499", last_epoch(last_other)),
            (Place::Last, _) => ("PROOF-500", last_epoch(FORGED_EPOCH)),
        };
        self.check(spec, verdict);
        self.agrees(success(&end).map(|_| ()), &copies.raw, &manifest, &edited.bytes)?;
        if crc != Crc::Stale {
            let again = self.sides.raw(&copies.raw);
            let verdict = success(&again).and_then(|r| {
                let found = (r.epochs_committed, r.last_epoch);
                require(found == (0, FORGED_EPOCH), || format!("a restart was to commit nothing after epoch {FORGED_EPOCH}, found {} commits and last epoch {}", found.0, found.1))
            });
            self.check("PROOF-311", verdict);
        }

        let end = self.sides.guarded(&copies.guarded, false);
        self.check(if place == Place::Middle { "PROOF-312" } else { "PROOF-313" }, failed_check(&end, &EPOCH_CHECKS));
        Ok(())
    }

    /// N4 (a).
    // @spec NC-GYM-CARD-PROOF-314, NC-GYM-CARD-PROOF-315
    fn lost_images(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let (_, reference) = self.undisturbed(&dir, "reference")?;
        self.sides.run_to(&dir, base.epoch_with(SinkName::Egress)?)?;
        let copies = self.copies(&dir)?;
        copies.each(remove_images)?;
        let end = self.sides.raw(&copies.raw);
        let verdict = success(&end).map(|_| ()).and_then(|()| began_at(&end, 0)).and_then(|()| self.has_digest(&copies.raw, reference));
        self.check("PROOF-315", verdict);
        self.refusal("PROOF-314", &copies.guarded, code::IMAGES_LOST, Unchanged::Sinks, None)
    }

    /// N4 (b).
    // @spec NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-317
    fn lost_images_and_ingress(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        self.sides.run_to(&dir, base.epoch_with(SinkName::Egress)?)?;
        let cursor = committed(&dir)?.header.ingress_record_offset;
        let before = fixtures::read(&dir.join(files::EGRESS))?[..committed_bytes(&dir, SinkName::Egress)?].to_vec();
        let copies = self.copies(&dir)?;
        self.put(&base.manifest, &edit::from_cursor(&base.ingress, cursor), &copies)?;
        copies.each(remove_images)?;
        let end = self.sides.raw(&copies.raw);
        let verdict = success(&end).and_then(|_| sink(&copies.raw, files::EGRESS)).and_then(|found| {
            let left: BTreeSet<&[u8]> = found.chunks(128).collect();
            let kept = before.chunks(128).filter(|r| left.contains(r)).count();
            require(kept == 0, || format!("the egress records committed before were to be gone, found {kept} of {}", before.len() / 128))
        });
        self.check("PROOF-317", verdict);
        self.refusal("PROOF-316", &copies.guarded, code::IMAGES_LOST, Unchanged::Sinks, None)
    }

    /// N5.
    // @spec NC-GYM-CARD-PROOF-318, NC-GYM-CARD-PROOF-501
    fn one_image(&mut self, older: bool) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let (_, reference) = self.undisturbed(&dir, "reference")?;
        self.sides.run_to(&dir, base.epoch_with(SinkName::Egress)?)?;
        let mut images = Vec::new();
        for name in [files::IMAGE_A, files::IMAGE_B] {
            let image = Image::read(&dir.join(name))?.and_then(Result::ok).ok_or_else(|| ProofError::new(1, format!("{name} was to be a valid image")))?;
            images.push((image.header.epoch_id, image.header.ingress_record_offset, name));
        }
        images.sort_unstable();
        let (deleted, (epoch, record, _)) = if older { (images[0].2, images[1]) } else { (images[1].2, images[0]) };
        let copies = self.copies(&dir)?;
        copies.each(|dir| remove(&dir.join(deleted)))?;
        let end = self.sides.raw(&copies.raw);
        let verdict = success(&end).map(|_| ()).and_then(|()| began_at(&end, record)).and_then(|()| self.has_digest(&copies.raw, reference));
        self.check("PROOF-501", verdict);

        let end = self.sides.guarded(&copies.guarded, false);
        let resumed = format!("resumed from epoch {epoch} at record {record}");
        let start = end.text.lines().find_map(|line| line.strip_prefix("start")).map(str::trim);
        let verdict = exits_0(&end).and_then(|()| same_digest(&end, reference)).and_then(|()| {
            require(start == Some(resumed.as_str()), || format!("the start line was to say {resumed:?}, found {start:?}"))
        });
        self.check("PROOF-318", verdict);
        Ok(())
    }

    /// N6.
    // @spec NC-GYM-CARD-PROOF-319, NC-GYM-CARD-PROOF-320
    fn other_n(&mut self) -> Result<(), ProofError> {
        let short = named("short")?;
        let (dir, base) = self.base(&short)?;
        self.sides.run_to(&dir, base.epoch_with(SinkName::Egress)?)?;
        let mut other = short;
        other.params.approvals_per_account = other.params.approvals_per_account.wrapping_add(1);
        let from = self.scratch.join("other");
        std::fs::create_dir_all(&from).map_err(|e| io_error(&from, &e))?;
        self.sides.stream(&other, &from)?;
        let copies = self.copies(&dir)?;
        copies.each(|dir| {
            [files::INGRESS, files::MANIFEST].into_iter().try_for_each(|name| write(&dir.join(name), &fixtures::read(&from.join(name))?))
        })?;
        let end = self.sides.raw(&copies.raw);
        self.check("PROOF-320", fails_with(&end, "NC-E-SAVEPOINT-CONFIG"));
        self.refusal("PROOF-319", &copies.guarded, error::IMAGE_FOREIGN, Unchanged::EveryFile, None)
    }

    /// N7.
    // @spec NC-GYM-CARD-PROOF-321, NC-GYM-CARD-PROOF-502
    fn short_sink(&mut self, sink_name: SinkName) -> Result<(), ProofError> {
        let (dir, base) = self.base(&fixture_for(sink_name)?)?;
        self.sides.run_to(&dir, base.epoch_with(sink_name)?)?;
        let records = committed_bytes(&dir, sink_name)? / 128;
        let name = file_of(sink_name);
        let short = fixtures::read(&dir.join(name))?[..(records / 2).wrapping_mul(128)].to_vec();
        let copies = self.copies(&dir)?;
        copies.each(|dir| write(&dir.join(name), &short))?;
        let before = snapshot(&copies.raw)?;
        let end = self.sides.raw(&copies.raw);
        let changes = changed(&before, &snapshot(&copies.raw)?);
        self.check("PROOF-502", fails_with(&end, "NC-E-SINK-SHORT").and_then(|()| Unchanged::Sinks.verdict(&changes)));
        self.refusal("PROOF-321", &copies.guarded, "NC-E-SINK-SHORT", Unchanged::Sinks, None)
    }

    /// N8 (a).
    // @spec NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-323, NC-GYM-CARD-PROOF-330
    fn no_final_checkpoint(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let edited = edit::without_final_checkpoint(&base.ingress);
        let copies = self.copies(&dir)?;
        let manifest = self.put(&base.manifest, &edited, &copies)?;
        let end = self.sides.raw(&copies.raw);
        let ahead = || {
            success(&end)?;
            let records = sink(&copies.raw, files::EGRESS)?.len() as u64 / 128;
            let exported = newest(&copies.raw)?.header.egress_record_offset;
            require(records > exported, || format!("egress was to run ahead of the export, found {records} records and the offset {exported}"))
        };
        self.check("PROOF-323", ahead());
        self.agrees(success(&end).map(|_| ()), &copies.raw, &manifest, &edited.bytes)?;
        self.refusal("PROOF-322", &copies.guarded, error::STREAM_END, Unchanged::Nothing, None)
    }

    /// N8 (b).
    // @spec NC-GYM-CARD-PROOF-324, NC-GYM-CARD-PROOF-325, NC-GYM-CARD-PROOF-330
    fn cut_ingress(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let edited = edit::cut_inside_last_record(&base.ingress);
        let copies = self.copies(&dir)?;
        let manifest = self.put(&base.manifest, &edited, &copies)?;
        let end = self.sides.raw(&copies.raw);
        let truncated = fails_with(&end, "NC-E-INPUT-TRUNCATED");
        self.check("PROOF-325", truncated.clone());
        self.agrees(truncated, &copies.raw, &manifest, &edited.bytes)?;
        self.refusal("PROOF-324", &copies.guarded, error::STREAM_END, Unchanged::Nothing, None)
    }

    /// N9 (a).
    // @spec NC-GYM-CARD-PROOF-326, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-503
    fn amount_without_crc(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let edited = edit::amount_without_crc(&base.ingress);
        let leg = records(&edited.bytes)[edited.at as usize];
        self.cleared_crc(&dir, &base, &edited, "PROOF-326", "PROOF-503", &|dir| {
            let dlq = sink(dir, files::DLQ)?;
            let of_leg: Vec<u16> = records(&dlq).iter().filter(|r| same_record(r, &leg)).map(|r| r.dlq_reason).collect();
            require(of_leg == [11], || format!("the leg was to be dead-lettered once with reason 11, found {of_leg:?} among {:?}", dead_letter_reasons(&dlq)))
        })
    }

    /// N9 (b).
    // @spec NC-GYM-CARD-PROOF-327, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-504
    fn tick_without_crc(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let edited = edit::tick_back_without_crc(&base.ingress);
        self.cleared_crc(&dir, &base, &edited, "PROOF-327", "PROOF-504", &|dir| {
            let found = WorldSlot(newest(dir)?.slot(0)).ticks_ignored();
            require(found == 1, || format!("ticks_ignored was to be 1, found {found}"))
        })
    }

    /// Both halves of N9: a bare run in which `shown` holds, and a guarded one with the same outputs.
    fn cleared_crc(
        &mut self,
        dir: &Path,
        base: &Base,
        edited: &Edited,
        raw: &'static str,
        guarded: &'static str,
        shown: &dyn Fn(&Path) -> Verdict,
    ) -> Result<(), ProofError> {
        let copies = self.copies(dir)?;
        let manifest = self.put(&base.manifest, edited, &copies)?;
        let end = self.sides.raw(&copies.raw);
        self.check(raw, success(&end).and_then(|_| shown(&copies.raw)));
        self.agrees(success(&end).map(|_| ()), &copies.raw, &manifest, &edited.bytes)?;
        let of_raw = self.sides.digest(&copies.raw).map_err(|e| e.to_string());
        let end = self.sides.guarded(&copies.guarded, false);
        self.check(guarded, exits_0(&end).and(of_raw).and_then(|reference| same_digest(&end, reference)));
        Ok(())
    }

    /// N10.
    // @spec NC-GYM-CARD-PROOF-328, NC-GYM-CARD-PROOF-329, NC-GYM-CARD-PROOF-330
    fn early_end(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let edited = edit::end_in_the_middle(&base.ingress);
        let copies = self.copies(&dir)?;
        let manifest = self.put(&base.manifest, &edited, &copies)?;
        let end = self.sides.raw(&copies.raw);
        let required = edited.at.wrapping_add(1);
        let verdict = success(&end).and_then(|r| require(r.records_in == required, || format!("required records_in {required}, found {}", r.records_in)));
        self.check("PROOF-328", verdict);
        self.agrees(success(&end).map(|_| ()), &copies.raw, &manifest, &edited.bytes)?;
        let end = self.sides.guarded(&copies.guarded, false);
        self.check("PROOF-329", failed_check(&end, &["RecordsRead"]));
        Ok(())
    }

    /// N12.
    // @spec NC-GYM-CARD-PROOF-339, NC-GYM-CARD-PROOF-340, NC-GYM-CARD-PROOF-341
    fn untagged_image(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let edited = edit::checkpoint_before_first_tick(&base.ingress);
        write(&dir.join(files::INGRESS), &edited.bytes)?;
        let manifest = self.sides.describe(&base.manifest, &dir, &edited.label)?;
        let first = records(&edited.bytes)[edited.at as usize].sequence_id;
        self.sides.run_to(&dir, first)?;
        let image = committed(&dir)?;
        let tag = WorldSlot(image.slot(0)).run_tag();
        if tag != 0 {
            return Err(ProofError::new(1, format!("the image of epoch {first} was to carry no run tag, found {tag:016x}")));
        }
        let cursor = image.header.ingress_record_offset;
        let copies = self.copies(&dir)?;
        let end = self.sides.raw(&copies.raw);
        self.check("PROOF-339", success(&end).map(|_| ()).and_then(|()| began_at(&end, cursor)));
        self.refusal("PROOF-340", &copies.guarded, error::IMAGE_UNTAGGED, Unchanged::EveryFile, Some("--fresh"))?;
        let end = self.sides.guarded(&copies.guarded, true);
        let verdict = match exits_0(&end) {
            Ok(()) => self.asks_oracle(&copies.guarded, &manifest, &edited.bytes, 0)?,
            Err(why) => Err(why),
        };
        self.check("PROOF-341", verdict);
        Ok(())
    }

    /// N13.
    // @spec NC-GYM-CARD-PROOF-651, NC-GYM-CARD-PROOF-652, NC-GYM-CARD-PROOF-653
    fn image_of_epoch_0(&mut self, moved: bool) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("short")?)?;
        let (reference_dir, reference) = self.undisturbed(&dir, "reference")?;
        let (epoch, offset) = base.epoch_before_a_jump()?;
        self.sides.run_to(&dir, epoch)?;
        let (path, image) = image::newest(&dir)?.ok_or_else(|| ProofError::new(1, "the first life left no image"))?;
        let forged = edit::epoch_0(&fixtures::read(&path)?, moved.then_some(offset));
        let begins = if moved { offset } else { image.header.ingress_record_offset };
        let copies = self.copies(&dir)?;
        copies.each(|copy| {
            remove_images(copy)?;
            write(&copy.join(if path.ends_with(files::IMAGE_A) { files::IMAGE_A } else { files::IMAGE_B }), &forged)
        })?;

        let end = self.sides.raw(&copies.raw);
        let resumed = success(&end).map(|_| ()).and_then(|()| began_at(&end, begins));
        if moved {
            let jumped = records(&base.ingress)[offset.wrapping_sub(1) as usize];
            let held = |dir: &Path| Ok::<_, String>(records(&sink(dir, files::EGRESS)?).iter().filter(|r| same_record(r, &jumped)).count());
            let sound = held(&reference_dir).map_err(|e| ProofError::new(1, e))?;
            if sound != 1 {
                return Err(ProofError::new(1, format!("the egress of the undisturbed run was to hold the record before {offset} once, found it {sound} times")));
            }
            let lacks = resumed.and_then(|()| held(&copies.raw)).and_then(|found| {
                require(found == 0, || format!("egress was to lack the approval the offset jumps over, found it {found} times"))
            });
            self.check("PROOF-652", lacks);
        } else {
            let verdict = resumed.and_then(|()| self.has_digest(&copies.raw, reference));
            self.check("PROOF-651", verdict);
        }
        self.refusal("PROOF-653", &copies.guarded, error::IMAGE_FOREIGN, Unchanged::EveryFile, None)
    }

    /// N1 on payments.
    // @spec NC-GYM-CARD-PROOF-304, NC-GYM-CARD-PROOF-305, NC-GYM-CARD-PROOF-922
    fn waiting_payment_of_another_stream(&mut self) -> Result<(), ProofError> {
        const EPOCH: u64 = 25;
        let (dir, first) = self.paying(&payments::waiting()?)?;
        self.sides.run_to(&dir, EPOCH)?;
        let cursor = committed(&dir)?.header.ingress_record_offset;
        let copies = self.copies(&dir)?;
        let stream = payments::other_amounts()?;
        stream.write(&copies.guarded, self.case)?;
        let second = stream.write(&copies.raw, self.case)?;
        let alone = self.undisturbed(&copies.raw, "second-alone")?.0;
        let ingress = fixtures::read(&copies.raw.join(files::INGRESS))?;

        let end = self.goes_on(&copies.raw, &second, &first.ingress, &ingress, (EPOCH, cursor))?;
        let constants = run_constants(&second)?;
        let shows = || {
            success(&end)?;
            same_sinks(&copies.raw, &alone, "the second stream alone")?;
            let (mixed, alone) = (newest(&copies.raw)?, newest(&alone)?);
            for (kind, name) in [(SlotKind::Ledger, "ledgers"), (SlotKind::Statement, "statements")] {
                let differ = slots_of(&mixed, &constants, kind) != slots_of(&alone, &constants, kind);
                require(differ, || format!("the {name} were to differ from those of the second stream alone, found the same"))?;
            }
            Ok(())
        };
        self.check("PROOF-922", shows());
        self.refusal("PROOF-304", &copies.guarded, error::IMAGE_FOREIGN, Unchanged::EveryFile, None)
    }

    /// N2 on the dead letter of a PAYMENT.
    // @spec NC-GYM-CARD-PROOF-306, NC-GYM-CARD-PROOF-308, NC-GYM-CARD-PROOF-498
    fn altered_dead_payment(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.base(&named("hostile-payments")?)?;
        let ingress = records(&base.ingress);
        let dead = &base.prediction.dead_letters;
        let found = dead.iter().position(|(at, _)| payments::is_payment(&ingress[*at as usize]));
        let index = found.ok_or_else(|| ProofError::new(1, "hostile-payments has no dead-lettered PAYMENT"))?;
        let barriers = &base.prediction.barriers;
        // The last barrier would leave nothing to go on with.
        let covering = barriers.iter().take(barriers.len().saturating_sub(1)).find(|b| b.position > dead[index].0);
        let epoch = covering.ok_or_else(|| ProofError::new(1, "no epoch before the last commits the dead-lettered PAYMENT"))?.epoch_id;
        self.altered(&dir, epoch, SinkName::Dlq, true, Some(index))
    }

    /// N4 (b) on payments.
    // @spec NC-GYM-CARD-PROOF-316, NC-GYM-CARD-PROOF-1133
    fn payment_lost_with_the_images(&mut self) -> Result<(), ProofError> {
        let stream = payments::paid_first()?;
        let (dir, _) = self.paying(&stream)?;
        let reference = self.undisturbed(&dir, "reference")?.0;
        self.sides.run_to(&dir, 1)?;
        let cursor = committed(&dir)?.header.ingress_record_offset as usize;
        let copies = self.copies(&dir)?;
        let rest = EdgeStream { records: stream.records[cursor..].to_vec(), ..stream.clone() };
        copies.each(|dir| {
            // The first commit leaves one image.
            [files::IMAGE_A, files::IMAGE_B].into_iter().filter(|name| dir.join(name).exists()).try_for_each(|name| remove(&dir.join(name)))?;
            rest.write(dir, self.case).map(|_| ())
        })?;
        let slot = stream.records[payments::first_payment(&stream.records)?].domain_id;
        let taken = |dir: &Path| {
            let image = newest(dir)?;
            let ledger = LedgerSlot(image.slot(slot));
            Ok::<_, String>((ledger.payment_next(), ledger.posted_balance(), ledger.cycle_payments(), ledger.payments_window()))
        };
        let sound = taken(&reference).map_err(|e| ProofError::new(1, e))?;
        if sound.0 == 0 || sound.1 >= 0 {
            return Err(ProofError::new(1, format!("the undisturbed run was to credit the payment to slot {slot}, found {sound:?}")));
        }
        let end = self.sides.raw(&copies.raw);
        let lost = || {
            success(&end)?;
            same_sinks(&copies.raw, &reference, "the undisturbed run")?;
            let found = taken(&copies.raw)?;
            require(found == (0, 0, 0, 0), || format!("the ledger in slot {slot} was to hold nothing of the payment, found number, balance, credited and waiting {found:?}"))
        };
        self.check("PROOF-1133", lost());
        self.refusal("PROOF-316", &copies.guarded, code::IMAGES_LOST, Unchanged::Sinks, None)
    }

    /// N8 (a) on payments.
    // @spec NC-GYM-CARD-PROOF-322, NC-GYM-CARD-PROOF-330, NC-GYM-CARD-PROOF-923
    fn uncovered_payment(&mut self) -> Result<(), ProofError> {
        let (dir, base) = self.paying(&payments::uncovered()?)?;
        let constants = run_constants(&base.manifest)?;
        let copies = self.copies(&dir)?;
        let end = self.sides.raw(&copies.raw);
        let lost = || {
            success(&end)?;
            let export = newest(&copies.raw)?;
            let counted = [export.header.egress_record_offset, export.header.dlq_record_offset];
            for ((bytes, records), name) in sinks(&copies.raw)?.iter().zip(counted).zip([files::EGRESS, files::DLQ]) {
                require(bytes.len() as u64 == records.wrapping_mul(128), || format!("{name} was to have the {records} records that the export counts, found {} bytes", bytes.len()))?;
            }
            let ledger = LedgerSlot(export.slot(constants.ledger(0)));
            let credited = StatementSlot(export.slot(constants.statement(0, 1))).payments();
            let found = (ledger.payment_next(), ledger.payments_window(), credited);
            require(found == (1, 0, 2_500), || format!("the export was to hold the first payment alone, 1 as the next number, 0 waiting and 2500 on the statement, found {found:?}"))
        };
        self.check("PROOF-923", lost());
        self.agrees(success(&end).map(|_| ()), &copies.raw, &base.manifest, &base.ingress)?;
        self.refusal("PROOF-322", &copies.guarded, error::STREAM_END, Unchanged::Nothing, None)
    }

    /// N13 with the offset moved past the PAYMENT of P1, or back before that of P2.
    // @spec NC-GYM-CARD-PROOF-653, NC-GYM-CARD-PROOF-920, NC-GYM-CARD-PROOF-921
    fn moved_over_a_payment(&mut self, skip: bool) -> Result<(), ProofError> {
        let stream = payments::of_case(if skip { "P1" } else { "P2" })?;
        let (dir, base) = self.paying(&stream)?;
        let reference = self.undisturbed(&dir, "reference")?.0;
        self.sides.run_to(&dir, if skip { 24 } else { 25 })?;
        let paid = payments::first_payment(&stream.records)? as u64;
        let (path, image) = image::newest(&dir)?.ok_or_else(|| ProofError::new(1, "the first life left no image"))?;
        let cursor = image.header.ingress_record_offset;
        let offset = if skip { paid.wrapping_add(1) } else { paid };
        if skip == (cursor > paid) {
            return Err(ProofError::new(1, format!("the PAYMENT at {paid} stands on the wrong side of the cursor {cursor}")));
        }
        let forged = edit::epoch_0(&fixtures::read(&path)?, Some(offset));
        let copies = self.copies(&dir)?;
        copies.each(|copy| {
            remove_images(copy)?;
            write(&copy.join(if path.ends_with(files::IMAGE_A) { files::IMAGE_A } else { files::IMAGE_B }), &forged)
        })?;

        let end = self.sides.raw(&copies.raw);
        let constants = run_constants(&base.manifest)?;
        let shows = || {
            success(&end)?;
            began_at(&end, offset)?;
            same_sinks(&copies.raw, &reference, "the undisturbed run")?;
            let (found, sound) = (newest(&copies.raw)?, newest(&reference)?);
            if !skip {
                return require(found.slots == sound.slots, || "the slots were to be those of the undisturbed run, found others".into());
            }
            for account in 0..stream.accounts {
                let ledger = LedgerSlot(found.slot(constants.ledger(account)));
                let taken = (ledger.payment_next(), ledger.payments_window(), ledger.cycle_payments());
                require(taken == (0, 0, 0), || format!("no ledger was to hold the payment, found next number, waiting and credited {taken:?} for account {account}"))?;
            }
            let statements = slots_of(&found, &constants, SlotKind::Statement).as_chunks::<64>().0;
            require(statements.iter().all(|slot| StatementSlot(slot).payments() == 0), || "no statement was to show a payment, found one".into())?;
            let flags = StatementSlot(found.slot(constants.statement(0, 1))).flags();
            require(flags & statement_flags::PAST_DUE != 0, || format!("the statement of 2 February was to be marked past due, found flags {flags}"))
        };
        self.check(if skip { "PROOF-920" } else { "PROOF-921" }, shows());
        self.refusal("PROOF-653", &copies.guarded, error::IMAGE_FOREIGN, Unchanged::EveryFile, None)
    }
}

fn is_checkpoint(record: &WireRecord) -> bool {
    record.status_flag == status::CHECKPOINT
}

/// Whether a dead letter was made from this record: the host changes neither of these fields.
fn same_record(dead: &WireRecord, record: &WireRecord) -> bool {
    let key = |r: &WireRecord| (r.sequence_id, r.timestamp_ns, r.domain_id, r.category_code, r.primary_value);
    key(dead) == key(record)
}

fn same_digest(end: &GuardedEnd, reference: [u8; 32]) -> Verdict {
    let found = printed_digest(end)?;
    require(found == hex(&reference), || format!("required the digest {}, found {found}", hex(&reference)))
}

fn remove_images(dir: &Path) -> Result<(), ProofError> {
    [files::IMAGE_A, files::IMAGE_B].into_iter().try_for_each(|name| remove(&dir.join(name)))
}

/// The newest image of a directory in which the suite has just run a first life.
pub(super) fn committed(dir: &Path) -> Result<Image, ProofError> {
    Ok(image::newest(dir)?.ok_or_else(|| ProofError::new(1, format!("{}: the first life left no image", dir.display())))?.1)
}

/// Length of the committed part of a sink. An empty one leaves nothing to attack.
fn committed_bytes(dir: &Path, sink: SinkName) -> Result<usize, ProofError> {
    let header = committed(dir)?.header;
    let records = if sink == SinkName::Egress { header.egress_record_offset } else { header.dlq_record_offset };
    if records == 0 {
        return Err(ProofError::new(1, format!("{}: nothing of {} was committed", dir.display(), file_of(sink))));
    }
    Ok((records as usize).wrapping_mul(128))
}
