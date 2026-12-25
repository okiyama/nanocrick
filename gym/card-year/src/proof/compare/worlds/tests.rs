// lane: proof-compare
//! The comparison of the world sets over short streams: it passes a sound pipeline and fails each defective one of
//! the table in `proof-design.md` §9.2.

use super::*;
use crate::proof::compare::{failure, judge, oracle_with, run_case_with, stream_cases, Difference, SinkName};
use crate::proof::fixtures::{self, Stream};
use crate::proof::args::EpochSelection;
use crate::proof::{predict, Suite, SuiteContext, SuiteReport};
use crate::run::run_constants;
use crate::settle::Settlement;
use crate::wire::record::to_bytes;
use crate::wire::SlotKind;
use nanocrick::savepoint::{header_crc32, OpenMode, Storage};
use nanocrick::{SavepointHeader, Sink, Source, StateTable, TickHandler};
use nc_abi::{bytemuck, status};
use std::collections::BTreeSet;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp").join(format!("proof-compare-worlds-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn stream(test: &str, fixture: &str) -> Stream {
    Stream::load(fixture, &scratch(test)).unwrap()
}

/// The barriers of a stream as the oracle accepts them.
fn barriers(stream: &Stream) -> Vec<predict::Barrier> {
    let (mut model, mut ended, mut prediction) = (predict::model(&stream.manifest).unwrap(), false, predict::Prediction::default());
    for record in stream.records.iter() {
        prediction.push(&mut model, &mut ended, to_bytes(record));
    }
    prediction.barriers
}

// ---- defective pipelines ----

#[derive(Clone, Copy, Debug)]
enum Defect {
    /// Settlement changes `purchases` of the first cut statement at the TICK with this timestamp, and puts it back at the next.
    Settlement { at: u64 },
    /// The record of this index is changed on its way to a sink.
    Record { sink: SinkName, index: u64 },
    /// The header of this epoch's image gets another barrier timestamp.
    Timestamp { epoch_id: u64 },
    /// The header of this epoch's image gets another egress offset.
    Offset { epoch_id: u64 },
    /// The header of this epoch's image keeps a CRC that is wrong.
    Invalid { epoch_id: u64 },
    /// The CHECKPOINT of this epoch reaches the host damaged, so nothing is committed there.
    NoCommit { epoch_id: u64 },
    /// The source gives an error instead of a record from this index on.
    Source { index: u64 },
    /// The pipeline panics when it is put together.
    Panic,
}

/// The pipeline of the card year with a defect in one run, or in both.
struct Doctored {
    run: Option<Which>,
    defect: Defect,
    /// Changes of a slot that were made and undone again.
    undone: Arc<AtomicU64>,
}

fn doctored(run: Option<Which>, defect: Defect) -> Doctored {
    Doctored { run, defect, undone: Arc::default() }
}

impl Assembly for Doctored {
    fn assemble(&self, which: Which, manifest: &Manifest, seams: WorldSeams) -> Result<Pipeline, NcError> {
        let defect = self.run.is_none_or(|run| run == which).then_some(self.defect);
        let (mut at, mut epoch_id, mut fails, mut stamped, mut flipped) = (None, None, None, [None; 3], [None; 2]);
        match defect {
            Some(Defect::Settlement { at: tick }) => at = Some(tick),
            Some(Defect::Record { sink, index }) => flipped[usize::from(sink == SinkName::Dlq)] = Some(index),
            Some(Defect::Timestamp { epoch_id }) => stamped[0] = Some(epoch_id),
            Some(Defect::Offset { epoch_id }) => stamped[1] = Some(epoch_id),
            Some(Defect::Invalid { epoch_id }) => stamped[2] = Some(epoch_id),
            Some(Defect::NoCommit { epoch_id: id }) => epoch_id = Some(id),
            Some(Defect::Source { index }) => fails = Some(index),
            Some(Defect::Panic) => panic!("the pipeline fell apart"),
            None => {}
        }
        let seams = Seams {
            source: Damaging { inner: seams.source, epoch_id, fails, pulled: 0 },
            egress: Flipping { inner: seams.egress, index: flipped[0], seen: 0 },
            dlq: Flipping { inner: seams.dlq, index: flipped[1], seen: 0 },
            storage: Stamping { inner: seams.storage, timestamp: stamped[0], offset: stamped[1], invalid: stamped[2] },
        };
        let statements = run_constants(manifest)?.slots(SlotKind::Statement);
        let undone = self.undone.clone();
        assemble(manifest, &Options::default(), Path::new(BASE), seams, move |inner| Ok(Meddling { inner, at, statements, changed: None, undone }))
    }
}

struct Meddling {
    inner: Settlement,
    at: Option<u64>,
    statements: Range<u64>,
    changed: Option<(u32, [u8; 64])>,
    undone: Arc<AtomicU64>,
}

impl TickHandler for Meddling {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        if let Some((slot, bytes)) = self.changed.take() {
            state.write_slot(slot, &bytes);
            self.undone.fetch_add(1, Ordering::SeqCst);
        }
        self.inner.on_tick(tick_id, timestamp_ns, state);
        if self.at == Some(timestamp_ns) {
            let cut = self.statements.clone().map(|slot| slot as u32).find(|slot| state.read_slot(*slot) != [0; 64]);
            let slot = cut.expect("a statement is cut before this TICK");
            let bytes = state.read_slot(slot);
            let mut wrong = bytes;
            wrong[8] ^= 1;
            state.write_slot(slot, &wrong);
            self.changed = Some((slot, bytes));
        }
    }
}

struct Flipping<K> {
    inner: K,
    index: Option<u64>,
    seen: u64,
}

impl<K: Sink> Sink for Flipping<K> {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        let mut recs = recs.to_vec();
        if let Some(record) = self.index.and_then(|i| i.checked_sub(self.seen)).and_then(|i| recs.get_mut(i as usize)) {
            bytemuck::bytes_of_mut(record)[24] ^= 1;
        }
        self.seen += recs.len() as u64;
        self.inner.push(&recs)
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.inner.sync()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.seen = record_count;
        self.inner.truncate(record_count)
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}

struct Damaging<S> {
    inner: S,
    epoch_id: Option<u64>,
    fails: Option<u64>,
    pulled: u64,
}

impl<S: Source> Source for Damaging<S> {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let left = self.fails.map_or(buf.len(), |index| buf.len().min((index - self.pulled) as usize));
        if left == 0 {
            return Err(NcError::io("the failing source", std::io::Error::other("no record today")));
        }
        let n = self.inner.pull(&mut buf[..left])?;
        self.pulled += n as u64;
        for record in buf[..n].iter_mut().filter(|r| r.status_flag == status::CHECKPOINT && Some(r.sequence_id) == self.epoch_id) {
            record.record_crc32 ^= 1;
        }
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
}

struct Stamping<S> {
    inner: S,
    timestamp: Option<u64>,
    offset: Option<u64>,
    invalid: Option<u64>,
}

impl<S: Storage> Storage for Stamping<S> {
    type File = S::File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<S::File> {
        self.inner.open(path, mode)
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut S::File) -> std::io::Result<u64> {
        self.inner.len(f)
    }
    fn set_len(&mut self, f: &mut S::File, len: u64) -> std::io::Result<()> {
        self.inner.set_len(f, len)
    }
    fn write_at(&mut self, f: &mut S::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        if offset == 0 && buf.len() >= 128 {
            let mut header: SavepointHeader = bytemuck::pod_read_unaligned(&buf[..128]);
            let hit = [self.timestamp, self.offset, self.invalid].map(|epoch_id| epoch_id == Some(header.epoch_id));
            if hit.contains(&true) {
                header.barrier_timestamp_ns ^= u64::from(hit[0]);
                header.egress_record_offset += u64::from(hit[1]);
                header.header_crc32 = header_crc32(&header) ^ u32::from(hit[2]);
                let mut buf = buf.to_vec();
                buf[..128].copy_from_slice(bytemuck::bytes_of(&header));
                return self.inner.write_at(f, 0, &buf);
            }
        }
        self.inner.write_at(f, offset, buf)
    }
    fn read_at(&mut self, f: &mut S::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.inner.read_at(f, offset, buf)
    }
    fn sync_data(&mut self, f: &mut S::File) -> std::io::Result<()> {
        self.inner.sync_data(f)
    }
    fn start_writeback(&mut self, f: &mut S::File) -> std::io::Result<()> {
        self.inner.start_writeback(f)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}

/// The comparison of a stream with as many savepoints required as it has.
fn compared(stream: &Stream, assembly: &dyn Assembly) -> (Comparison, String) {
    compare_world(&stream.manifest, &stream.records, barriers(stream).len() as u64, assembly).unwrap()
}

/// Enters a comparison as the suite does, which has to fail the case; the one line that says why.
fn failed(comparison: &Comparison) -> String {
    let mut report = SuiteReport::new(Suite::Oracle, Scale::Fast);
    // `--case` applies no floor, and the case fails all the same.
    report.single_case = true;
    let case = OracleCase { id: "short".into(), fixture: "short".into(), seed: None, epochs: EpochSelection::All };
    judge(&mut report, &case, comparison);
    assert!(!report.passed() && (report.cases_passed, report.cases_failed) == (0, 1), "{}", report.render());
    let [why] = report.failures.as_slice() else { panic!("{:?}", report.failures) };
    assert!(why.ends_with(&failure(Scale::Fast, "short", "").split_once("; again").unwrap().1), "{why}");
    why.clone()
}

// ---- the comparison ----

// @spec NC-GYM-CARD-PROOF-926, NC-GYM-CARD-PROOF-931
#[test]
fn a_sound_pipeline_agrees_at_every_barrier_and_in_both_outputs() {
    for (name, savepoints) in [("short", Some(9)), ("hostile-short", None)] {
        let stream = stream(&format!("sound-{name}"), name);
        let ids: Vec<u64> = barriers(&stream).iter().map(|b| b.epoch_id).collect();
        assert!(savepoints.is_none_or(|n| n == ids.len()));
        let (c, text) = compared(&stream, &CardYearPipeline);
        assert!(c.passed(), "{text}");
        assert_eq!((c.compared, c.sinks_whole), (ids, Some(true)), "{name}");
        // The wrappers of this file change nothing by themselves.
        let (c, text) = compared(&stream, &doctored(None, Defect::Settlement { at: 0 }));
        assert!(c.passed(), "{text}");
    }
}

// @spec NC-GYM-CARD-PROOF-934
#[test]
fn a_byte_of_a_cut_statement_that_is_wrong_at_one_savepoint_and_right_again_fails_the_case_at_that_place() {
    let stream = stream("settlement", "short");
    let barriers = barriers(&stream);
    let barrier = barriers[6];
    assert_eq!((barrier.epoch_id, barriers.len()), (7, 9), "in the middle, with savepoints after it");
    // The oracle's own table says which statement is the first one cut.
    let mut model = predict::model(&stream.manifest).unwrap();
    for record in &stream.records[..=barrier.position as usize] {
        model.push(to_bytes(record));
    }
    let table = model.slots();
    let constants = run_constants(&stream.manifest).unwrap();
    let slot = constants.slots(SlotKind::Statement).find(|s| table[*s as usize * 64..][..64] != [0; 64]).unwrap() as u32;
    let right = i64::from_le_bytes(table[slot as usize * 64 + 8..][..8].try_into().unwrap());

    let pipeline = doctored(None, Defect::Settlement { at: stream.records[barrier.position as usize].timestamp_ns });
    let (c, text) = compared(&stream, &pipeline);
    assert!(pipeline.undone.load(Ordering::SeqCst) >= 1, "the first run went on and put the byte back");
    assert_eq!(c.compared, [1, 2, 3, 4, 5, 6, 7]);
    match &c.difference {
        Some(Difference::Slot { epoch_id: 7, slot: found, field: "purchases", bytes: (8, 16), engine, oracle, slots, .. }) => {
            assert_eq!((*found, *oracle, *engine, slots.as_slice()), (slot, right as i128, (right ^ 1) as i128, &[slot][..]));
        }
        other => panic!("{other:?}"),
    }
    let why = failed(&c);
    assert!(why.contains(&format!("epoch 7, slot {slot}, purchases")), "{why}");
    assert!(text.contains("epoch 7") && text.contains("STATEMENT"), "{text}");
}

// The blind spot that `proof-design.md` §13.2 names. It also shows that the change above is wholly undone.
// @spec NC-GYM-CARD-PROOF-934
#[test]
fn the_same_byte_wrong_only_between_two_savepoints_is_not_seen() {
    let stream = stream("between", "short");
    let after = barriers(&stream)[6].position as usize + 1;
    let tick = stream.records[after..].iter().find(|r| r.status_flag == status::TICK).unwrap().timestamp_ns;
    assert!(barriers(&stream).iter().all(|b| stream.records[b.position as usize].timestamp_ns != tick));
    let pipeline = doctored(None, Defect::Settlement { at: tick });
    let (c, text) = compared(&stream, &pipeline);
    assert!(c.passed(), "{text}");
    assert_eq!(pipeline.undone.load(Ordering::SeqCst), 2, "once in each run");
}

// @spec NC-GYM-CARD-PROOF-926, NC-GYM-CARD-PROOF-934
#[test]
fn a_record_changed_on_its_way_to_either_output_fails_the_case_with_its_index() {
    for (sink, words) in [(SinkName::Egress, "egress"), (SinkName::Dlq, "dead letters")] {
        let stream = stream(&format!("record-{words}"), "hostile-short");
        let (c, _) = compared(&stream, &doctored(None, Defect::Record { sink, index: 2 }));
        assert!(matches!(c.difference, Some(Difference::Sink { sink: s, index: 2, .. }) if s == sink), "{:?}", c.difference);
        assert_eq!(c.compared.len(), barriers(&stream).len(), "every table is right");
        let why = failed(&c);
        assert!(why.contains(&format!("{words}, record 2")), "{why}");
    }
}

// @spec NC-GYM-CARD-PROOF-931, NC-GYM-CARD-PROOF-934
#[test]
fn a_header_that_only_the_second_run_writes_otherwise_fails_the_case_with_epoch_and_field() {
    let stream = stream("header", "short");
    let (c, _) = compared(&stream, &doctored(Some(Which::Second), Defect::Timestamp { epoch_id: 5 }));
    assert!(matches!(c.difference, Some(Difference::Header { epoch_id: 5, field: "barrier_timestamp_ns", .. })), "{:?}", c.difference);
    let why = failed(&c);
    assert!(why.contains("epoch 5") && why.contains("barrier_timestamp_ns"), "{why}");
}

// Both runs alike: only the oracle and the stream can tell.
// @spec NC-GYM-CARD-PROOF-926
#[test]
fn a_barrier_timestamp_that_both_runs_write_wrongly_fails_the_case_against_the_checkpoint() {
    let stream = stream("timestamp", "short");
    let (c, _) = compared(&stream, &doctored(None, Defect::Timestamp { epoch_id: 5 }));
    assert!(matches!(c.difference, Some(Difference::Timestamp { epoch_id: 5, .. })), "{:?}", c.difference);
    assert!(failed(&c).contains("epoch 5"));
}

// @spec NC-GYM-CARD-PROOF-926
#[test]
fn an_offset_that_both_runs_write_wrongly_fails_the_case_against_the_count_of_the_oracle() {
    let stream = stream("offset", "short");
    let (c, _) = compared(&stream, &doctored(None, Defect::Offset { epoch_id: 5 }));
    match c.difference {
        Some(Difference::Offset { epoch_id: 5, offset: "egress", engine, oracle }) => assert_eq!(engine, oracle + 1),
        ref other => panic!("{other:?}"),
    }
    assert!(failed(&c).contains("epoch 5, egress offset"));
}

// @spec NC-GYM-CARD-PROOF-1046, NC-GYM-CARD-PROOF-934
#[test]
fn an_image_that_is_not_valid_fails_the_case_with_its_epoch() {
    let stream = stream("invalid", "short");
    let (c, _) = compared(&stream, &doctored(Some(Which::Second), Defect::Invalid { epoch_id: 5 }));
    assert!(matches!(c.difference, Some(Difference::BadImage { epoch_id: 5, .. })), "{:?}", c.difference);
    assert_eq!(c.compared, [1, 2, 3, 4]);
    assert!(failed(&c).contains("epoch 5"));
}

// The images are right, and they are not those of the run whose outputs are compared.
// @spec NC-GYM-CARD-PROOF-931
#[test]
fn a_table_that_only_the_first_run_had_wrong_fails_the_case_at_that_epoch() {
    let stream = stream("first-alone", "short");
    let at = stream.records[barriers(&stream)[6].position as usize].timestamp_ns;
    let (c, _) = compared(&stream, &doctored(Some(Which::First), Defect::Settlement { at }));
    assert_eq!(c.difference, Some(Difference::StateRoot { epoch_id: 7 }));
    assert!(failed(&c).contains("epoch 7"));
}

// @spec NC-GYM-CARD-PROOF-1045, NC-GYM-CARD-PROOF-934
#[test]
fn an_epoch_that_only_one_of_the_two_runs_commits_fails_the_case_with_that_epoch() {
    let stream = stream("one-run", "short");
    for (without, with) in [(Which::First, Which::Second), (Which::Second, Which::First)] {
        // The first, one in the middle, and the last, after which no image follows.
        for epoch_id in [1, 5, 9] {
            let (c, _) = compared(&stream, &doctored(Some(without), Defect::NoCommit { epoch_id }));
            assert_eq!(c.difference, Some(Difference::OneRun { epoch_id, committed_by: with }), "without in the {} run", without.name());
            let why = failed(&c);
            assert!(why.contains(&format!("epoch {epoch_id}:")) && why.contains(with.name()), "{why}");
        }
    }
}

// An epoch neither run commits is one the oracle has and the pipeline has not.
// @spec NC-GYM-CARD-PROOF-932, NC-GYM-CARD-PROOF-934
#[test]
fn an_epoch_that_neither_run_commits_fails_the_case() {
    let stream = stream("no-run", "short");
    let (c, text) = compared(&stream, &doctored(None, Defect::NoCommit { epoch_id: 9 }));
    assert!(!c.passed() && c.not_committed == [9], "{c:?}");
    assert!(text.contains("epoch 9"), "{text}");
    let why = failed(&c);
    assert!(why.contains("compared 8 savepoints, required 9") && why.contains("not committed: epochs 9"), "{why}");
}

// Judged with `--case`, as every failure of this file is.
// @spec NC-GYM-CARD-PROOF-932, NC-GYM-CARD-PROOF-934, NC-GYM-CARD-PROOF-524
#[test]
fn another_number_of_savepoints_than_required_fails_the_case_with_both_numbers() {
    let stream = stream("required", "short");
    for required in [8, 10] {
        let (c, text) = compare_world(&stream.manifest, &stream.records, required, &CardYearPipeline).unwrap();
        assert_eq!(c.difference, Some(Difference::Savepoints { compared: 9, required }));
        let why = failed(&c);
        assert!(why.contains("compared 9 savepoints") && why.contains(&format!("required {required}")), "{why}");
        assert!(text.contains(&format!("required {required}")), "{text}");
    }
    // A case that found a difference reports that and nothing about the number.
    let (c, _) = compare_world(&stream.manifest, &stream.records, 10, &doctored(None, Defect::Timestamp { epoch_id: 5 })).unwrap();
    assert!(matches!(c.difference, Some(Difference::Timestamp { .. })) && !failed(&c).contains("required 10"));
}

// @spec NC-GYM-CARD-PROOF-821, NC-GYM-CARD-PROOF-738
#[test]
fn a_run_that_panics_on_its_own_thread_ends_the_case_with_the_message() {
    let stream = stream("panic", "short");
    let e = compare_world(&stream.manifest, &stream.records, 9, &doctored(Some(Which::Second), Defect::Panic)).unwrap_err();
    assert!(e.message.contains("the pipeline fell apart"), "{e}");
}

// In the middle of the stream, where the other run went on, and after the last commit, where every savepoint was
// compared. Judged through the suite, so that the text is the one a user reads.
// @spec NC-GYM-CARD-PROOF-738, NC-GYM-CARD-PROOF-933, NC-GYM-CARD-PROOF-934, NC-GYM-CARD-PROOF-1045
#[test]
fn a_run_that_ends_with_an_error_fails_the_case_with_that_error_and_no_number() {
    let stream = stream("run-error", "short");
    let last = stream.records.iter().rposition(|r| r.status_flag == status::CHECKPOINT).unwrap();
    assert!(last + 1 < stream.records.len(), "a record is left for the error after the last commit");
    let case = OracleCase { id: "short".into(), fixture: "short".into(), seed: None, epochs: EpochSelection::All };
    for run in [Which::First, Which::Second] {
        for index in [last as u64 / 2, last as u64 + 1] {
            let ran = |_: &OracleCase| compare_world(&stream.manifest, &stream.records, 9, &doctored(Some(run), Defect::Source { index }));
            let report = oracle_with(&context(&format!("run-error-{}-{index}", run.name())), vec![case.clone()], &ran).unwrap();
            assert_eq!((report.cases_passed, report.cases_failed), (0, 1), "{run:?} {index}");
            let text = format!("{:?} {:?}", report.notes, report.failures);
            assert!(text.contains("no record today") && !text.contains("epochs compared"), "{run:?} {index}: {text}");
        }
    }
}

// ---- what a case holds ----

// @spec NC-GYM-CARD-PROOF-930
#[test]
fn the_second_run_stands_still_until_the_next_image_is_asked_for() {
    let stream = stream("still", "short");
    let gauge = Arc::<Gauge>::default();
    std::thread::scope(|scope| {
        let mut run = SecondRun::start(scope, &stream.manifest, &stream.records, &CardYearPipeline, gauge.clone());
        for epoch_id in 1..=9 {
            let (id, image) = run.next().expect("an image");
            assert_eq!((id, image.unwrap().header.epoch_id), (epoch_id, epoch_id));
            // Time enough for a run that does not wait to commit again.
            std::thread::sleep(Duration::from_millis(50));
            assert_eq!(gauge.taken[Which::Second as usize].load(Ordering::SeqCst), epoch_id);
        }
        assert!(run.next().is_none());
    });
}

/// What a gauge has read: images copied from the first run and from the second, those that exist, and the most at once.
fn read(gauge: &Gauge) -> [u64; 4] {
    [&gauge.taken[0], &gauge.taken[1], &gauge.held, &gauge.peak].map(|n| n.load(Ordering::SeqCst))
}

// @spec NC-GYM-CARD-PROOF-930
#[test]
fn a_case_copies_no_image_of_the_first_run_and_holds_one_of_the_second_at_a_time() {
    let stream = stream("gauge", "short");
    let gauge = Arc::default();
    let (c, text) = compare_gauged(&stream.manifest, &stream.records, 9, &CardYearPipeline, &gauge).unwrap();
    assert!(c.passed(), "{text}");
    assert_eq!(read(&gauge), [0, 9, 0, 1]);
}

// The gauge can tell: a reader that keeps what it was given holds all nine.
// @spec NC-GYM-CARD-PROOF-930
#[test]
fn the_gauge_shows_images_that_are_kept_after_their_comparison() {
    let stream = stream("kept", "short");
    let gauge = Arc::default();
    let kept = std::thread::scope(|scope| {
        let mut run = SecondRun::start(scope, &stream.manifest, &stream.records, &CardYearPipeline, Arc::clone(&gauge));
        std::iter::from_fn(|| run.next()).map(|(_, held)| held.unwrap()).collect::<Vec<_>>()
    });
    assert_eq!((kept.len(), read(&gauge)), (9, [0, 9, 9, 9]));
    drop(kept);
    assert_eq!(read(&gauge), [0, 9, 0, 9]);
}

// ---- the suite takes this way ----

fn context(name: &str) -> SuiteContext {
    SuiteContext { scale: Scale::Release, binary: "none".into(), scratch: scratch(name), case: None }
}

/// Notes which run is put together, and then gives no pipeline.
struct Refusing(std::sync::Mutex<Vec<Which>>);

impl Assembly for Refusing {
    fn assemble(&self, which: Which, _: &Manifest, _: WorldSeams) -> Result<Pipeline, NcError> {
        self.0.lock().unwrap().push(which);
        Err(NcError::io("the refusing assembly", std::io::Error::other("no pipeline today")))
    }
}

fn takes_this_way(name: &str, wanted: fn(&OracleCase) -> bool) -> usize {
    let cases: Vec<OracleCase> = stream_cases(Scale::Long).into_iter().filter(wanted).collect();
    for case in &cases {
        let refusing = Refusing(Default::default());
        let Err(e) = run_case_with(&context(&format!("{name}-{}", case.id)), case, &refusing) else { panic!("{case:?}") };
        assert!(e.message.contains("no pipeline today"), "{}: {e}", case.id);
        assert_eq!(*refusing.0.lock().unwrap(), [Which::First], "{}", case.id);
    }
    cases.len()
}

// One seed: a debug build takes its time to generate a month.
// @spec NC-GYM-CARD-PROOF-927, NC-GYM-CARD-PROOF-929
#[test]
fn a_case_of_the_suite_over_january_runs_the_comparison_of_this_file() {
    assert_eq!(takes_this_way("way", |c| c.id == "slice-seed-9001"), 1);
}

// @spec NC-GYM-CARD-PROOF-235, NC-GYM-CARD-PROOF-925, NC-GYM-CARD-PROOF-929
#[test]
#[ignore = "generates the year; run with --release"]
fn scale_release_the_cases_of_the_suite_over_the_two_world_sets_run_the_comparison_of_this_file() {
    assert_eq!(takes_this_way("way-sets", |c| c.id == "slice" || c.id == "year"), 2);
}

// @spec NC-GYM-CARD-PROOF-926, NC-GYM-CARD-PROOF-931, NC-GYM-CARD-PROOF-932
#[test]
#[ignore = "takes long in a debug build; run with --release"]
fn scale_release_a_defective_pipeline_fails_a_case_of_the_suite_over_january() {
    let case = world_cases(Scale::Release).into_iter().find(|c| c.id == "slice-seed-9001").unwrap();
    let ran = |run, defect| run_case_with(&context("suite-january"), &case, &doctored(run, defect)).unwrap().0;
    let c = ran(Some(Which::Second), Defect::Timestamp { epoch_id: 5 });
    assert!(matches!(c.difference, Some(Difference::Header { epoch_id: 5, field: "barrier_timestamp_ns", .. })), "{:?}", c.difference);
    let c = ran(None, Defect::NoCommit { epoch_id: 32 });
    assert_eq!((c.not_committed, c.difference), (vec![32], Some(Difference::Savepoints { compared: 31, required: 32 })));
}

/// Notes the files of the case's directory whenever a run begins and at each TICK.
struct Watching {
    dir: PathBuf,
    seen: Arc<std::sync::Mutex<Vec<BTreeSet<String>>>>,
}

fn names(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
}

impl Assembly for Watching {
    fn assemble(&self, which: Which, manifest: &Manifest, seams: WorldSeams) -> Result<Pipeline, NcError> {
        let _ = which;
        let (dir, seen) = (self.dir.clone(), self.seen.clone());
        seen.lock().unwrap().push(names(&dir));
        assemble(manifest, &Options::default(), Path::new(BASE), seams, move |mut inner: Settlement| {
            Ok(move |tick_id: u64, timestamp_ns: u64, state: &StateTable| {
                seen.lock().unwrap().push(names(&dir));
                inner.on_tick(tick_id, timestamp_ns, state);
            })
        })
    }
}

// @spec NC-GYM-CARD-PROOF-929
#[test]
fn a_case_leaves_the_stream_and_its_manifest_alone_in_its_directory_and_runs_in_memory() {
    let dir = scratch("files");
    let watching = Watching { dir: dir.clone(), seen: Default::default() };
    let (c, text) = run_world(&fixtures::fixture("short").unwrap().params, &dir, 9, &watching).unwrap();
    assert!(c.passed(), "{text}");
    let stream = BTreeSet::from(["ingress.bin".to_owned(), "ingress.manifest".to_owned()]);
    let seen = watching.seen.lock().unwrap();
    // `short` has a TICK every four hours of its eight days, and both runs meet them all.
    assert!(seen.len() >= 2 * (1 + 8 * 6) && seen.iter().all(|names| *names == stream), "{seen:?}");
    assert_eq!(names(&dir), stream);
}

// ---- which cases ----

fn of(scale: Scale, fixture: &str) -> Vec<OracleCase> {
    world_cases(scale).into_iter().filter(|c| c.fixture == fixture).collect()
}

/// Every case compares every barrier and names its seed; the seeds, none of which is the set's own or there twice.
fn further_seeds(cases: &[OracleCase], own: u64) -> BTreeSet<u64> {
    let seeds: BTreeSet<u64> = cases.iter().filter_map(|c| c.seed).collect();
    let named = |c: &&OracleCase| c.seed.is_some_and(|seed| c.id == format!("{}-seed-{seed}", c.fixture));
    assert_eq!(cases.iter().filter(named).count(), cases.len(), "{cases:?}");
    assert!(cases.iter().all(|c| c.epochs == EpochSelection::All) && seeds.len() == cases.len() && !seeds.contains(&own), "{cases:?}");
    seeds
}

// @spec NC-GYM-CARD-PROOF-925, NC-GYM-CARD-PROOF-1048
#[test]
fn the_long_scale_compares_every_barrier_of_the_year_under_three_seeds() {
    assert_eq!((WorldParams::year().rules.version(), WorldParams::slice().rules.version()), (2, 1));
    let year = of(Scale::Long, "year");
    let (own, further) = year.split_first().unwrap();
    assert_eq!(*own, OracleCase { id: "year".into(), fixture: "year".into(), seed: None, epochs: EpochSelection::All });
    assert_eq!(further_seeds(further, WorldParams::year().seed).len(), 2);
    assert!(of(Scale::Fast, "year").is_empty() && of(Scale::Release, "year").is_empty());
    assert!(stream_cases(Scale::Long)[..3].iter().all(|c| c.fixture == "year"), "the longest cases are handed out first");
}

// @spec NC-GYM-CARD-PROOF-927, NC-GYM-CARD-PROOF-1048
#[test]
fn the_release_and_long_scales_compare_every_barrier_of_slice_under_three_further_seeds() {
    for scale in [Scale::Release, Scale::Long] {
        assert_eq!(further_seeds(&of(scale, "slice"), WorldParams::slice().seed).len(), 3);
    }
    assert_eq!(of(Scale::Release, "slice"), of(Scale::Long, "slice"));
}

// @spec NC-GYM-CARD-PROOF-928
#[test]
fn the_release_scale_compares_every_barrier_of_payments_under_three_of_the_seeds_of_the_long_scale() {
    let release = further_seeds(&of(Scale::Release, "payments"), WorldParams::payments().seed);
    let long: BTreeSet<u64> = crate::proof::compare::payment_fixture_cases(Scale::Long, &[]).iter().filter_map(|c| c.seed).collect();
    assert_eq!((release.len(), long.len()), (3, 10));
    assert!(release.is_subset(&long));
    // There the ten are cases already.
    assert!(of(Scale::Long, "payments").is_empty());
}

// @spec NC-GYM-CARD-PROOF-925
#[test]
fn the_fast_scale_has_no_world_set_and_no_id_stands_twice_at_any_scale() {
    assert!(world_cases(Scale::Fast).is_empty());
    for scale in [Scale::Release, Scale::Long] {
        let mut ids: Vec<String> = world_cases(scale).into_iter().map(|c| c.id).collect();
        ids.extend(crate::proof::compare::cases(scale, &[]).into_iter().chain(crate::proof::compare::payment_fixture_cases(scale, &[])).map(|c| c.id));
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len(), "{ids:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-932, NC-GYM-CARD-PROOF-929
#[test]
fn every_case_over_every_barrier_of_a_world_set_requires_the_savepoints_of_its_days() {
    let long = world_cases(Scale::Long).into_iter().chain(crate::proof::compare::cases(Scale::Long, &[]));
    let mut found = BTreeSet::new();
    for case in long {
        let required = required_savepoints(&case);
        match case.fixture.as_str() {
            "year" => assert_eq!(required, Some(367), "{case:?}"),
            "slice" => assert_eq!(required, Some(32), "{case:?}"),
            _ => assert_eq!(required, None, "{case:?}"),
        }
        found.insert(case.fixture);
    }
    assert!(found.contains("year") && found.contains("slice") && found.contains("golden"));
    // One a day and the one at the start.
    assert_eq!((WorldParams::year().days(), WorldParams::slice().days()), (366, 31));
    // The last barrier alone, at the scale `release`, is no such case.
    let last = crate::proof::compare::cases(Scale::Release, &[]).into_iter().find(|c| c.fixture == "slice").unwrap();
    assert_eq!((last.epochs.clone(), required_savepoints(&last)), (EpochSelection::Last, None));
}
