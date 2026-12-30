// lane: proof-matrix
//! A run in memory: `assemble` over in-memory source, sinks and storage (`proof-design.md` §7). The suites
//! `matrix`, `invariants` and `oracle` use it.

use super::compare::Subject;
use super::epochs::{EpochLine, Epochs, LifeLine, Mark};
use super::image::{export_bytes, Image};
use super::ProofError;
use crate::run::{assemble_witnessed, Options, Seams, Topology};
use crate::world::Manifest;
use nanocrick::savepoint::{OpenMode, Storage};
use nanocrick::{NcError, Pipeline, RunReport, SavepointHeader, WireRecord};
use nc_abi::bytemuck;
use nc_dst::scenario::{bytes_of, export, BASE};
use nc_dst::{SimFile, SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

/// Everything a run in memory leaves.
#[derive(Clone)]
pub struct MemoryRun {
    /// The engine's report.
    pub report: RunReport,
    /// The topology the engine's builder was given; `None` stands for its default.
    pub topology: Topology,
    /// Egress bytes.
    pub egress: Vec<u8>,
    /// DLQ bytes.
    pub dlq: Vec<u8>,
    /// The export of the newest valid image, empty when there is none.
    pub export: Vec<u8>,
    /// One `closed` line per committed epoch, life 0.
    pub epochs: Epochs,
    /// Epoch id and image of every commit, when asked for.
    pub images: Vec<(u64, Image)>,
}

/// A commit seen closing: the header, and the whole file when images are kept.
type Commit = (SavepointHeader, Option<Vec<u8>>);

/// The simulator's storage, noting each commit as it closes: at the `sync_dir` after a rename onto an
/// image, or at the `sync_data` after a header written in place (`proof-design.md` §5.2).
struct Recorder {
    inner: SimStorage,
    world: SimWorld,
    keep_images: bool,
    commits: Arc<Mutex<Vec<Commit>>>,
    /// An image that was installed and is not durable yet.
    installed: Option<PathBuf>,
}

/// A file and the path it was opened with.
struct RecordedFile {
    inner: SimFile,
    path: PathBuf,
}

impl Recorder {
    /// The commit of the installed image, if one is, has closed.
    fn close(&mut self) {
        let Some(bytes) = self.installed.take().and_then(|path| self.world.file(&path)) else { return };
        if let Some(header) = bytes.get(..core::mem::size_of::<SavepointHeader>()) {
            let header = bytemuck::pod_read_unaligned(header);
            let image = self.keep_images.then_some(bytes);
            self.commits.lock().unwrap_or_else(PoisonError::into_inner).push((header, image));
        }
    }
}

impl Storage for Recorder {
    type File = RecordedFile;

    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<RecordedFile> {
        Ok(RecordedFile { inner: self.inner.open(path, mode)?, path: path.to_owned() })
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut RecordedFile) -> std::io::Result<u64> {
        self.inner.len(&mut f.inner)
    }
    fn set_len(&mut self, f: &mut RecordedFile, len: u64) -> std::io::Result<()> {
        self.inner.set_len(&mut f.inner, len)
    }
    fn write_at(&mut self, f: &mut RecordedFile, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.inner.write_at(&mut f.inner, offset, buf)?;
        if offset == 0 && f.path.extension().is_none_or(|e| e != "tmp") {
            self.installed = Some(f.path.clone());
        }
        Ok(())
    }
    fn read_at(&mut self, f: &mut RecordedFile, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.inner.read_at(&mut f.inner, offset, buf)
    }
    fn sync_data(&mut self, f: &mut RecordedFile) -> std::io::Result<()> {
        self.inner.sync_data(&mut f.inner)?;
        if self.installed.as_ref() == Some(&f.path) {
            self.close();
        }
        Ok(())
    }
    fn start_writeback(&mut self, f: &mut RecordedFile) -> std::io::Result<()> {
        self.inner.start_writeback(&mut f.inner)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.inner.rename(from, to)?;
        self.installed = Some(to.to_owned());
        Ok(())
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.inner.sync_dir(dir)?;
        self.close();
        Ok(())
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}

/// What a run left in its world, before any of it is read as an image.
struct Raw {
    report: RunReport,
    egress: Vec<u8>,
    dlq: Vec<u8>,
    newest: Option<Vec<u8>>,
    commits: Vec<Commit>,
}

type MemorySeams = Seams<SimSource, SimSink, SimSink, Recorder>;

/// Runs the pipeline that `build` makes from seams in memory.
fn execute(ingress: Arc<[WireRecord]>, keep_images: bool, build: impl FnOnce(MemorySeams) -> Result<Pipeline, NcError>) -> Result<Raw, NcError> {
    let world = SimWorld::new();
    let commits = Arc::new(Mutex::new(Vec::new()));
    let storage = Recorder { inner: SimStorage::new(&world), world: world.clone(), keep_images, commits: commits.clone(), installed: None };
    let seams = Seams { source: SimSource::new(&world, ingress), egress: SimSink::new(&world, SinkKind::Egress), dlq: SimSink::new(&world, SinkKind::Dlq), storage };
    let report = build(seams)?.run()?;
    let (egress, dlq) = {
        let w = world.lock();
        (bytes_of(&w.egress), bytes_of(&w.dlq))
    };
    let commits = std::mem::take(&mut *commits.lock().unwrap_or_else(PoisonError::into_inner));
    Ok(Raw { report, egress, dlq, newest: export(&world).map(|(bytes, _)| bytes), commits })
}

/// Runs a stream from record 0 to its end.
pub fn run_in_memory(
    manifest: &Manifest,
    ingress: Arc<[WireRecord]>,
    topology: &Topology,
    keep_images: bool,
) -> Result<MemoryRun, ProofError> {
    let options = Options { topology: topology.clone(), ..Options::default() };
    let mut witnessed = Topology::default();
    let raw = execute(ingress, keep_images, |seams| {
        let (pipeline, topology) = assemble_witnessed(manifest, &options, Path::new(BASE), seams, Ok)?;
        witnessed = topology;
        Ok(pipeline)
    })?;
    let image = |bytes: &[u8]| Image::from_bytes(bytes).map_err(|why| ProofError::new(70, format!("a committed image is not valid: {why}")));
    let mut epochs = Epochs { lives: vec![LifeLine { life: 0, epoch_id: 0, ingress: 0 }], applied: Vec::new(), epochs: Vec::new() };
    let mut images = Vec::new();
    for (header, file) in &raw.commits {
        epochs.epochs.push(EpochLine::from_header(Mark::Closed, 0, header));
        if let Some(file) = file {
            images.push((header.epoch_id, image(file)?));
        }
    }
    let export = match &raw.newest {
        Some(file) => export_bytes(&image(file)?),
        None => Vec::new(),
    };
    Ok(MemoryRun { report: raw.report, topology: witnessed, egress: raw.egress, dlq: raw.dlq, export, epochs, images })
}

/// A run in memory as the comparison with the oracle sees it. Its images must have been kept.
pub struct MemorySubject {
    /// The stream.
    pub ingress: Arc<[WireRecord]>,
    /// The run over it.
    pub run: MemoryRun,
}

impl Subject for MemorySubject {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        Ok(Box::new(bytemuck::cast_slice::<WireRecord, u8>(&self.ingress)))
    }
    fn epochs(&self) -> &Epochs {
        &self.run.epochs
    }
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        let kept = self.run.images.iter().find(|(id, _)| *id == epoch_id);
        Ok(kept.map(|(_, image)| image.clone()).ok_or_else(|| format!("the run in memory kept no image of epoch {epoch_id}")))
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.run.egress.clone())
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.run.dlq.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nanocrick::savepoint::validate_bytes;
    use nanocrick::{Algebra, OpCtx, OpInfo, Operator, SlotRef, StateTable, Verdict, EMIT};
    use nc_abi::{bytemuck::Zeroable, status, NC_ABI_VERSION};

    /// Passes everything on and touches nothing.
    struct Idle;

    impl Operator for Idle {
        fn info(&self) -> OpInfo {
            OpInfo { name: "idle", abi_version: NC_ABI_VERSION, layout_id: 0xA0, profile_id: 0x8020, owned_slot_bytes: 0, owned_scratch_bytes: 0, algebra: Algebra::default() }
        }
        fn apply(&mut self, _: &OpCtx, _: &mut WireRecord, _: SlotRef<'_>) -> Verdict {
            EMIT
        }
    }

    fn rec(status_flag: u8, sequence_id: u64, layout_id: u8) -> WireRecord {
        let mut r = WireRecord::zeroed();
        (r.status_flag, r.sequence_id, r.timestamp_ns, r.layout_id) = (status_flag, sequence_id, sequence_id, layout_id);
        r
    }

    /// Epoch ids 1, 2, 4 and 9, one data record before each; the second is a dead letter.
    fn run(keep_images: bool) -> Raw {
        let mut stream = Vec::new();
        for epoch in [1, 2, 4, 9] {
            stream.push(rec(if epoch == 2 { status::POISON } else { status::NORMAL }, epoch, 0xA0));
            stream.push(rec(status::TICK, epoch, 0));
            stream.push(rec(status::CHECKPOINT, epoch, 0));
        }
        stream.push(rec(status::END_OF_STREAM, 0, 0));
        execute(stream.into(), keep_images, |seams| {
            Pipeline::builder()
                .layout(0xA0)
                .profile(0x8020)
                .slot_count(70)
                .operators(vec![Box::new(Idle)])
                .tick_handler(|tick: u64, _: u64, state: &StateTable| {
                    // Another state in every epoch, so that an old image is not taken for a new one.
                    state.slot(3).set_u64(0, tick);
                })
                .source(seams.source)
                .sink(seams.egress)
                .dlq(seams.dlq)
                .storage(seams.storage)
                .savepoint(BASE)
                .build()
        })
        .unwrap()
    }

    // The runs of the matrix and the images of the coverage floor stand on this.
    // @spec NC-GYM-CARD-PROOF-169, NC-GYM-CARD-PROOF-256
    #[test]
    fn a_run_in_memory_records_every_commit_once_in_order_with_the_image_it_installed() {
        let raw = run(true);
        assert_eq!((raw.report.epochs_committed, raw.egress.len(), raw.dlq.len()), (4, 3 * 128, 128));
        assert_eq!(raw.commits.iter().map(|(h, _)| h.epoch_id).collect::<Vec<_>>(), [1, 2, 4, 9]);
        for (i, (header, file)) in raw.commits.iter().enumerate() {
            let file = file.as_ref().unwrap();
            let read = validate_bytes(file).unwrap();
            assert_eq!((read.epoch_id, read.state_root), (header.epoch_id, header.state_root));
            assert_eq!(header.ingress_record_offset, 3 * (i as u64 + 1));
            assert_eq!(file[4096 + 3 * 64..][..8], header.epoch_id.to_le_bytes());
        }
        assert_eq!(raw.newest, raw.commits[3].1);
    }

    // @spec NC-GYM-CARD-PROOF-169
    #[test]
    fn images_are_kept_only_when_asked_for() {
        let raw = run(false);
        assert_eq!(raw.commits.len(), 4);
        assert!(raw.commits.iter().all(|(_, file)| file.is_none()));
    }
}
