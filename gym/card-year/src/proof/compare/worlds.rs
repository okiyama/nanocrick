// lane: proof-compare
//! The world sets `slice` and `year` against the oracle at every barrier (`proof-design.md` §9.2): two runs in memory,
//! the second of which hands over its images one at a time.

use super::handover::{Closed, Tap};
use super::{compare_with, Comparison, Difference, EpochSelection, Looked, OracleCase, Subject, FURTHER_SEEDS};
use crate::proof::epochs::{EpochLine, Epochs, LifeLine, Mark};
use crate::proof::image::Image;
use crate::proof::pool::guarded;
use crate::proof::{fixtures, predict, ProofError, Scale};
use crate::run::{assemble, files, run_constants, Options, Seams};
use crate::wire::record::from_bytes;
use crate::world::{generate, Manifest, WorldParams};
use nanocrick::{NcError, Pipeline, SavepointHeader, WireRecord};
use nc_abi::bytemuck;
use nc_dst::scenario::{bytes_of, BASE};
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use std::io::Read;
use std::ops::Deref;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::Scope;

/// One of the two runs of a case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// The run whose outputs and headers are compared.
    First,
    /// The run whose images are compared.
    Second,
}

impl Which {
    /// The word in reports.
    pub const fn name(self) -> &'static str {
        match self {
            Which::First => "first",
            Which::Second => "second",
        }
    }
}

/// The seams of a run in memory.
pub(crate) type WorldSeams = Seams<SimSource, SimSink, SimSink, Tap<SimStorage>>;

/// How the pipeline of a run is put together; a seam, so that a test can give the comparison a defective one.
pub(crate) trait Assembly: Sync {
    /// The pipeline over the seams.
    fn assemble(&self, which: Which, manifest: &Manifest, seams: WorldSeams) -> Result<Pipeline, NcError>;
}

/// The pipeline of the card year, in the default topology.
pub(crate) struct CardYearPipeline;

impl Assembly for CardYearPipeline {
    fn assemble(&self, _: Which, manifest: &Manifest, seams: WorldSeams) -> Result<Pipeline, NcError> {
        assemble(manifest, &Options::default(), Path::new(BASE), seams, Ok)
    }
}

/// The name of the world set that is no fixture.
pub(super) const YEAR: &str = "year";
/// The world set of one month, January 2028.
const SLICE: &str = "slice";

/// The cases over world sets and over further seeds that a scale adds to those of the fixtures; the longest come first.
// @spec NC-GYM-CARD-PROOF-925, NC-GYM-CARD-PROOF-927, NC-GYM-CARD-PROOF-928, NC-GYM-CARD-PROOF-1048
pub fn world_cases(scale: Scale) -> Vec<OracleCase> {
    let own = |set: &str| OracleCase { id: set.into(), fixture: set.into(), seed: None, epochs: EpochSelection::All };
    let further = |set: &str, seeds: usize| {
        let case = own(set);
        let seeded = |seed: &u64| OracleCase { id: format!("{}-seed-{seed}", case.fixture), seed: Some(*seed), ..case.clone() };
        FURTHER_SEEDS[..seeds].iter().map(seeded).collect::<Vec<_>>()
    };
    match scale {
        Scale::Fast => vec![],
        Scale::Release => [further(SLICE, 3), further("payments", 3)].concat(),
        // The ten seeds of `payments` are cases of this scale already.
        Scale::Long => [vec![own(YEAR)], further(YEAR, 2), further(SLICE, 3)].concat(),
    }
}

/// The savepoints a case has to compare: those of its world set, `None` for a case that keeps its images. The numbers
/// are written down, so that a stream that came out too short is noticed.
// @spec NC-GYM-CARD-PROOF-932
pub fn required_savepoints(case: &OracleCase) -> Option<u64> {
    match (case.fixture.as_str(), &case.epochs) {
        (YEAR, EpochSelection::All) => Some(367),
        (SLICE, EpochSelection::All) => Some(32),
        _ => None,
    }
}

/// The parameters of a world set.
pub(super) fn world_params(set: &str) -> Option<WorldParams> {
    match set {
        YEAR => Some(WorldParams::year()),
        _ => fixtures::fixture(set).map(|f| f.params),
    }
}

/// Makes the stream of the parameters in `dir` and compares it with [`compare_world`].
// @spec NC-GYM-CARD-PROOF-929
pub(crate) fn run_world(params: &WorldParams, dir: &Path, required: u64, assembly: &dyn Assembly) -> Result<(Comparison, String), ProofError> {
    let manifest = generate(params, dir)?;
    let path = dir.join(files::INGRESS);
    let bytes = std::fs::read(&path).map_err(|e| predict::read_error(&path.display().to_string(), &e))?;
    let records: Arc<[WireRecord]> = bytes.chunks_exact(128).map(|r| from_bytes(r.try_into().expect("128 bytes"))).collect();
    drop(bytes);
    compare_world(&manifest, &records, required, assembly)
}

/// Runs the pipeline twice over the stream and compares every barrier and both outputs with the oracle; the comparison
/// and its report.
pub(crate) fn compare_world(
    manifest: &Manifest,
    ingress: &Arc<[WireRecord]>,
    required: u64,
    assembly: &dyn Assembly,
) -> Result<(Comparison, String), ProofError> {
    compare_gauged(manifest, ingress, required, assembly, &Arc::default())
}

/// [`compare_world`] with the gauge that counts the images it takes.
// @spec NC-GYM-CARD-PROOF-926, NC-GYM-CARD-PROOF-930, NC-GYM-CARD-PROOF-931, NC-GYM-CARD-PROOF-932, NC-GYM-CARD-PROOF-934
fn compare_gauged(
    manifest: &Manifest,
    ingress: &Arc<[WireRecord]>,
    required: u64,
    assembly: &dyn Assembly,
    gauge: &Arc<Gauge>,
) -> Result<(Comparison, String), ProofError> {
    let first = first_run(manifest, ingress, assembly)?;
    std::thread::scope(|scope| {
        let second = SecondRun::start(scope, manifest, ingress, assembly, gauge.clone());
        let mut subject = World { ingress: ingress.clone(), first, second, alone: None };
        let mut c = compare_with(&mut predict::model(manifest)?, &run_constants(manifest)?, &mut subject, &EpochSelection::All)?;
        if c.difference.is_none() {
            // The run goes on to its end: it may commit an epoch nobody asked for, or fail.
            subject.finish()?;
        }
        c.difference = subject.alone.take().or(c.difference);
        let compared = c.compared.len() as u64;
        if c.difference.is_none() && compared != required {
            c.difference = Some(Difference::Savepoints { compared, required });
        }
        let text = c.render(&subject, manifest.rules_version())?;
        Ok((c, text))
    })
}

/// How many images were copied out of the memory of a run, and how many existed at once.
#[derive(Debug, Default)]
pub(crate) struct Gauge {
    taken: [AtomicU64; 2],
    held: AtomicU64,
    peak: AtomicU64,
}

/// An image copied out of the memory of a run. The gauge counts it for as long as it exists.
pub(crate) struct Held {
    image: Image,
    gauge: Arc<Gauge>,
}

impl Held {
    /// Reads the image in `path`. The one place of this module that copies one.
    fn take(world: &SimWorld, path: &Path, which: Which, gauge: &Arc<Gauge>) -> Result<Held, String> {
        gauge.taken[which as usize].fetch_add(1, Ordering::SeqCst);
        let held = gauge.held.fetch_add(1, Ordering::SeqCst) + 1;
        gauge.peak.fetch_max(held, Ordering::SeqCst);
        let read = world.lock().files.get(path).ok_or_else(|| "the file of the commit is gone".to_owned()).and_then(|bytes| Image::from_bytes(bytes));
        match read {
            Ok(image) => Ok(Held { image, gauge: gauge.clone() }),
            Err(why) => {
                gauge.held.fetch_sub(1, Ordering::SeqCst);
                Err(why)
            }
        }
    }
}

impl Deref for Held {
    type Target = Image;
    fn deref(&self) -> &Image {
        &self.image
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.gauge.held.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Runs the pipeline once in a memory of its own, with `closed` called at the close of each commit; its outputs.
fn run(
    which: Which,
    manifest: &Manifest,
    ingress: &Arc<[WireRecord]>,
    assembly: &dyn Assembly,
    closed: impl FnOnce(SimWorld) -> Closed,
) -> Result<(Vec<u8>, Vec<u8>), ProofError> {
    let world = SimWorld::new();
    let seams = Seams {
        source: SimSource::new(&world, ingress.clone()),
        egress: SimSink::new(&world, SinkKind::Egress),
        dlq: SimSink::new(&world, SinkKind::Dlq),
        storage: Tap::new(SimStorage::new(&world), closed(world.clone())),
    };
    assembly.assemble(which, manifest, seams)?.run()?;
    let w = world.lock();
    Ok((bytes_of(&w.egress), bytes_of(&w.dlq)))
}

/// The header of the image in `path`, read where it lies: the image is not copied.
fn header_in(world: &SimWorld, path: &Path) -> std::io::Result<SavepointHeader> {
    let w = world.lock();
    let bytes = w.files.get(path).and_then(|bytes| bytes.get(..128));
    Ok(bytemuck::pod_read_unaligned(bytes.ok_or_else(|| std::io::Error::other("a commit closed without a header"))?))
}

/// What is kept of the first run: both outputs and the header of each commit.
struct FirstRun {
    epochs: Epochs,
    egress: Vec<u8>,
    dlq: Vec<u8>,
}

fn first_run(manifest: &Manifest, ingress: &Arc<[WireRecord]>, assembly: &dyn Assembly) -> Result<FirstRun, ProofError> {
    let headers = Arc::new(Mutex::new(vec![]));
    let into = headers.clone();
    let (egress, dlq) = run(Which::First, manifest, ingress, assembly, |world| {
        Box::new(move |path| {
            into.lock().unwrap_or_else(PoisonError::into_inner).push(header_in(&world, path)?);
            Ok(())
        })
    })?;
    let headers = headers.lock().unwrap_or_else(PoisonError::into_inner);
    let epochs = headers.iter().map(|header| EpochLine::from_header(Mark::Closed, 0, header)).collect();
    Ok(FirstRun { epochs: Epochs { lives: vec![LifeLine { life: 0, epoch_id: 0, ingress: 0 }], applied: Vec::new(), epochs }, egress, dlq })
}

/// What the second run says.
enum Said {
    /// A commit closed; the run waits.
    Commit(u64, Result<Held, String>),
    /// The run is over.
    End(Result<(), ProofError>),
}

/// The second run, on a thread of its own. From the close of a commit it stands still until it is told to go on.
pub(crate) struct SecondRun {
    said: Receiver<Said>,
    go: Sender<()>,
    /// The run waits.
    waits: bool,
    ended: Option<Result<(), ProofError>>,
}

impl SecondRun {
    /// Starts the run, whose images `gauge` counts.
    // @spec NC-GYM-CARD-PROOF-930
    fn start<'scope, 'env: 'scope>(
        scope: &'scope Scope<'scope, 'env>,
        manifest: &'env Manifest,
        ingress: &Arc<[WireRecord]>,
        assembly: &'env dyn Assembly,
        gauge: Arc<Gauge>,
    ) -> SecondRun {
        let (say, said) = sync_channel(0);
        let (go, wait) = channel();
        let ingress = ingress.clone();
        scope.spawn(move || {
            let hand = hand_over(say.clone(), wait, gauge);
            let ended = guarded(|| run(Which::Second, manifest, &ingress, assembly, hand)).map(drop);
            // Nobody listens any more when the comparison ended first.
            let _ = say.send(Said::End(ended));
        });
        SecondRun { said, go, waits: false, ended: None }
    }
    /// Lets the run go on, if it waits.
    fn release(&mut self) {
        if std::mem::take(&mut self.waits) {
            // A run that is gone says so when it is asked for its next image.
            let _ = self.go.send(());
        }
    }
    /// Lets the run go on to its next commit and gives that image with its epoch, `None` when the run has ended.
    pub(crate) fn next(&mut self) -> Option<(u64, Result<Held, String>)> {
        self.release();
        if self.ended.is_some() {
            return None;
        }
        match self.said.recv() {
            Ok(Said::Commit(epoch_id, held)) => {
                self.waits = true;
                Some((epoch_id, held))
            }
            Ok(Said::End(ended)) => {
                self.ended = Some(ended);
                None
            }
            Err(_) => {
                self.ended = Some(Err(ProofError::new(70, "the second run ended without a word")));
                None
            }
        }
    }
}

/// What the second run does when a commit closes: it hands over the image and waits for the word to go on. An error
/// ends the run: nobody compares any more.
fn hand_over(say: SyncSender<Said>, wait: Receiver<()>, gauge: Arc<Gauge>) -> impl FnOnce(SimWorld) -> Closed {
    move |world| {
        Box::new(move |path| {
            let epoch_id = header_in(&world, path)?.epoch_id;
            let over = |_| std::io::Error::other("the comparison is over");
            say.send(Said::Commit(epoch_id, Held::take(&world, path, Which::Second, &gauge))).map_err(|_| over(()))?;
            wait.recv().map_err(|_| over(()))
        })
    }
}

/// The two runs as the subject of a comparison: outputs and headers of the first, images of the second.
struct World {
    ingress: Arc<[WireRecord]>,
    first: FirstRun,
    second: SecondRun,
    /// An epoch that only one of the two runs committed.
    alone: Option<Difference>,
}

impl World {
    fn first_has(&self, epoch_id: u64) -> bool {
        self.first.epochs.epochs.iter().any(|line| line.epoch_id == epoch_id)
    }
    /// The image of an epoch that the first run committed. Both runs commit in ascending order.
    // @spec NC-GYM-CARD-PROOF-1045, NC-GYM-CARD-PROOF-1046
    fn take(&mut self, epoch_id: u64) -> Result<Result<Held, String>, ProofError> {
        let (alone, committed_by) = loop {
            match self.second.next() {
                Some((id, held)) if id == epoch_id => return Ok(held),
                Some((id, _)) if id < epoch_id => {
                    if !self.first_has(id) {
                        break (id, Which::Second);
                    }
                    // Both committed an epoch that is no barrier. The comparison says so at its end. It is no epoch
                    // committed a second time: the engine refuses a CHECKPOINT whose id is not above the last one's.
                }
                Some(_) => break (epoch_id, Which::First),
                None => {
                    self.ended()?;
                    break (epoch_id, Which::First);
                }
            }
        };
        let difference = Difference::OneRun { epoch_id: alone, committed_by };
        let why = difference.summary();
        self.alone = Some(difference);
        Ok(Err(why))
    }
    /// The error of a second run that is over.
    fn ended(&mut self) -> Result<(), ProofError> {
        self.second.ended.take().unwrap_or(Ok(()))
    }
    /// Lets the second run go to its end. An epoch it commits there and the first did not is a difference.
    fn finish(&mut self) -> Result<(), ProofError> {
        while let Some((epoch_id, _)) = self.second.next() {
            if !self.first_has(epoch_id) {
                self.alone = Some(Difference::OneRun { epoch_id, committed_by: Which::Second });
                return Ok(());
            }
        }
        self.ended()
    }
}

impl Subject for World {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        Ok(Box::new(bytemuck::cast_slice::<WireRecord, u8>(&self.ingress)))
    }
    fn epochs(&self) -> &Epochs {
        &self.first.epochs
    }
    /// Not used: [`Subject::with_image`] lends the image, so that it is gone before the run goes on.
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        Err(ProofError::new(70, format!("the image of epoch {epoch_id} is lent and not given away")))
    }
    fn with_image(&mut self, epoch_id: u64, look: &mut dyn FnMut(&Image) -> Looked) -> Result<Result<Looked, String>, ProofError> {
        let looked = self.take(epoch_id)?.map(|held| look(&held));
        self.second.release();
        Ok(looked)
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.first.egress.clone())
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.first.dlq.clone())
    }
}

#[cfg(test)]
mod tests;
