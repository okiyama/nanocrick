// lane: run-start
use super::*;
use nanocrick::abi::{bytemuck, layout, profile, status, NC_ABI_VERSION};
use nanocrick::{Algebra, FileSink, FileSource, OpCtx, OpInfo, Operator, Pipeline, RunReport, SlotRef, StopReason, Verdict, DROP};
use std::path::{Path, PathBuf};

fn control(status_flag: u8, sequence_id: u64) -> WireRecord {
    let mut r = <WireRecord as bytemuck::Zeroable>::zeroed();
    r.status_flag = status_flag;
    r.sequence_id = sequence_id;
    r
}

/// A source that notes every call and answers with values of its own, whatever it is asked.
struct Scripted {
    calls: Arc<Mutex<Vec<String>>>,
    /// The `sequence_id`s its pulls yield, one record per pull.
    ids: Vec<u64>,
    fail: bool,
}

impl Scripted {
    fn new(ids: &[u64]) -> (Scripted, Arc<Mutex<Vec<String>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        (Scripted { calls: calls.clone(), ids: ids.to_vec(), fail: false }, calls)
    }
    fn note(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
    fn answer<T>(&self, value: T) -> Result<T, NcError> {
        if self.fail {
            return Err(NcError { exit_code: 99, sequence_id: Some(17), ..NcError::new("TEST-E-SOURCE", "said the source") });
        }
        Ok(value)
    }
}

impl Source for Scripted {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.note(format!("pull {}", buf.len()));
        self.answer(())?;
        if self.ids.is_empty() {
            return Ok(0);
        }
        buf[0] = control(status::CHECKPOINT, self.ids.remove(0));
        Ok(1)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.note(format!("seek {record_index}"));
        self.answer(())
    }
    fn len_records(&self) -> Option<u64> {
        self.note("len_records".into());
        Some(4_711)
    }
    fn sidecar_offset(&self) -> u64 {
        self.note("sidecar_offset".into());
        815
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.note(format!("restore_sidecar {committed}"));
        self.answer(())
    }
}

fn one() -> [WireRecord; 1] {
    [control(0, 0)]
}

// @spec NC-GYM-CARD-ENGINE-RUN-129
#[test]
fn every_call_of_the_engine_reaches_the_wrapped_source_and_its_result_comes_back() {
    let (source, calls) = Scripted::new(&[9]);
    let (mut observed, _observation) = observe(source);
    let mut buf = [control(0, 0); 3];
    assert_eq!(observed.len_records(), Some(4_711));
    observed.seek(6).unwrap();
    assert_eq!(observed.pull(&mut buf).unwrap(), 1);
    assert_eq!(buf[0], control(status::CHECKPOINT, 9));
    assert_eq!(observed.pull(&mut buf).unwrap(), 0);
    assert_eq!(observed.sidecar_offset(), 815, "not the trait's default");
    observed.restore_sidecar(33).unwrap();
    assert_eq!(*calls.lock().unwrap(), ["len_records", "seek 6", "pull 3", "pull 3", "sidecar_offset", "restore_sidecar 33"]);
}

// @spec NC-GYM-CARD-ENGINE-RUN-129
#[test]
fn an_error_of_the_wrapped_source_comes_back_unchanged() {
    let (mut source, _calls) = Scripted::new(&[]);
    source.fail = true;
    let (mut observed, _observation) = observe(source);
    let errors = [observed.pull(&mut one()).map(|_| ()), observed.seek(1), observed.restore_sidecar(1)];
    for e in errors {
        let e = e.unwrap_err();
        assert_eq!((e.code, e.exit_code, e.detail.as_str(), e.sequence_id), ("TEST-E-SOURCE", 99, "said the source", Some(17)));
    }
}

/// Answers every pull with one record more than the buffer holds.
struct Boasting(Scripted);

impl Source for Boasting {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.0.pull(buf).map(|_| buf.len() + 1)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.0.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.0.len_records()
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-129
#[test]
fn a_count_beyond_the_buffer_comes_back_unchanged_and_without_a_panic() {
    let (mut observed, _observation) = observe(Boasting(Scripted::new(&[7]).0));
    assert_eq!(observed.pull(&mut one()).unwrap(), 2);
    assert_eq!(observed.pull(&mut []).unwrap(), 1, "no record in the buffer, one claimed");
}

// @spec NC-GYM-CARD-ENGINE-RUN-076
#[test]
fn a_run_that_seeks_record_zero_and_pulls_nothing_before_it_is_fresh() {
    let (source, _calls) = Scripted::new(&[5, 6]);
    let (mut observed, observation) = observe(source);
    observed.seek(0).unwrap();
    assert_eq!(observation.resume_point(), ResumePoint { resumed: false, epoch: 0, first_record: 0 });
    // The records of the run itself come after the last seek and change nothing.
    observed.pull(&mut one()).unwrap();
    observed.pull(&mut one()).unwrap();
    assert_eq!(observation.resume_point(), ResumePoint { resumed: false, epoch: 0, first_record: 0 });
}

// @spec NC-GYM-CARD-ENGINE-RUN-075, NC-GYM-CARD-ENGINE-RUN-077, NC-GYM-CARD-ENGINE-RUN-078
#[test]
fn a_restored_run_names_the_epoch_of_the_barrier_it_read_and_the_target_of_the_last_seek() {
    let (source, _calls) = Scripted::new(&[12, 90, 91]);
    let (mut observed, observation) = observe(source);
    observed.seek(499).unwrap();
    observed.pull(&mut one()).unwrap();
    observed.seek(500).unwrap();
    let want = ResumePoint { resumed: true, epoch: 12, first_record: 500 };
    assert_eq!(observation.resume_point(), want);
    observed.pull(&mut one()).unwrap();
    observed.pull(&mut one()).unwrap();
    assert_eq!(observation.resume_point(), want, "records pulled after the last seek belong to the run");
}

/// Shifts every seek and repeats it, as a buffering wrapper might.
struct Shifting(Scripted);

impl Source for Shifting {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        self.0.pull(buf)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.0.seek(record_index / 64 * 64)?;
        self.0.seek(record_index / 64 * 64)
    }
    fn len_records(&self) -> Option<u64> {
        self.0.len_records()
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-128
#[test]
fn the_resume_point_describes_the_engines_calls_and_not_what_the_wrapper_makes_of_them() {
    let (source, calls) = Scripted::new(&[3]);
    let (mut observed, observation) = observe(Shifting(source));
    observed.seek(99).unwrap();
    observed.pull(&mut one()).unwrap();
    observed.seek(100).unwrap();
    assert_eq!(*calls.lock().unwrap(), ["seek 64", "seek 64", "pull 1", "seek 64", "seek 64"]);
    assert_eq!(observation.resume_point(), ResumePoint { resumed: true, epoch: 3, first_record: 100 });
}

struct Nothing;

impl Operator for Nothing {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "test.nothing",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::APP_FIRST,
            profile_id: profile::APP_FIRST,
            owned_slot_bytes: 0,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        DROP
    }
}

fn run_engine(dir: &Path, stop_at_epoch: Option<u64>) -> (RunReport, ResumePoint) {
    let (observed, observation) = observe(FileSource::open(&dir.join("in.bin")).unwrap());
    let mut builder = Pipeline::builder()
        .source(observed)
        .sink(FileSink::open(&dir.join("egress.bin")).unwrap())
        .dlq(FileSink::open(&dir.join("dlq.bin")).unwrap())
        .savepoint(dir.join("sp"))
        .layout(layout::APP_FIRST)
        .profile(profile::APP_FIRST)
        .slot_count(4)
        .operators(vec![Box::new(Nothing)]);
    if let Some(epoch) = stop_at_epoch {
        builder = builder.stop_at_epoch(epoch);
    }
    let report = builder.build().unwrap().run().unwrap();
    (report, observation.resume_point())
}

/// The observer rests on the order in which the engine's restore calls the source; this holds it to that.
// @spec NC-GYM-CARD-ENGINE-RUN-075, NC-GYM-CARD-ENGINE-RUN-076, NC-GYM-CARD-ENGINE-RUN-077, NC-GYM-CARD-ENGINE-RUN-078
#[test]
fn behind_the_real_engine_the_observer_reports_a_fresh_start_and_a_resume_across_an_epoch_gap() {
    let dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/run-start-unit/observer"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let stream = [
        control(status::TICK, 1),
        control(status::CHECKPOINT, 5),
        control(status::TICK, 2),
        control(status::CHECKPOINT, 9),
        control(status::END_OF_STREAM, 0),
    ];
    std::fs::write(dir.join("in.bin"), bytemuck::cast_slice::<WireRecord, u8>(&stream)).unwrap();
    let (report, resume) = run_engine(&dir, Some(5));
    assert_eq!(report.stop, StopReason::StopAtEpoch(5));
    assert_eq!(resume, ResumePoint { resumed: false, epoch: 0, first_record: 0 });
    let (report, resume) = run_engine(&dir, None);
    assert_eq!((report.stop, report.records_in), (StopReason::EndOfStream, 3));
    assert_eq!(resume, ResumePoint { resumed: true, epoch: 5, first_record: 2 });
}
