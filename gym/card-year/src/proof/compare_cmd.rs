// lane: proof-compare
//! `card-year compare`, and a run directory as the subject of a comparison (`proof-design.md` §2, §9.2).

use super::args::{CompareArgs, EpochSelection};
use super::compare::{compare_with, lost, Comparison, Subject};
use super::epochs::Epochs;
use super::image::{self, Image, RunTag};
use super::predict::{self, read_error};
use super::run_cmd::entries::refuse_foreign_run;
use super::run_cmd::explain;
use super::rundir::{image_path, link_stream, lock_command, DirOps, OsDir};
use super::{CommandEnd, ProofError};
use crate::run::{check_inputs, files, run_constants, start, Expected, Options, Wrappers};
use crate::settle::Settlement;
use crate::world::Manifest;
use nanocrick::savepoint::{FsStorage, OpenMode, Storage};
use nanocrick::{FileSink, FileSource, NcError, SavepointHeader};
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Compares a finished run directory with the oracle; makes missing images in a scratch directory (§9.2;
/// PROOF-222, PROOF-475). Takes no `command.lock`. The suites call it.
pub fn compare_dir(dir: &Path, epochs: &EpochSelection) -> Result<Comparison, ProofError> {
    Ok(compare_run(dir, epochs)?.0)
}

/// The comparison of a run directory, and the directory to render it from.
// @spec NC-GYM-CARD-PROOF-216, NC-GYM-CARD-PROOF-533, NC-GYM-CARD-PROOF-733
fn compare_run(dir: &Path, epochs: &EpochSelection) -> Result<(Comparison, RunDir), ProofError> {
    let manifest = check_inputs(dir, &Options::default())?;
    // Only now: a refused directory keeps every file (PROOF-666).
    remove_scratch(&dir.join(AGAIN))?;
    let mut model = predict::model(&manifest)?;
    let constants = run_constants(&manifest)?;
    let mut subject = RunDir::open(dir, manifest, epochs)?;
    let mut comparison = compare_with(&mut model, &constants, &mut subject, epochs)?;
    comparison.notes.append(&mut subject.notes);
    comparison.lost = subject.lost()?;
    Ok((comparison, subject))
}

/// `card-year compare` (PROOF-216 to PROOF-229).
// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-534
pub fn compare(args: &CompareArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    if !args.dir.is_dir() {
        // Before the lock file would be made. The check names the error.
        check_inputs(&args.dir, &Options::default())?;
        return Err(ProofError::new(66, format!("{} is no directory", args.dir.display())));
    }
    let _lock = lock_command(&args.dir)?;
    let (comparison, subject) = compare_run(&args.dir, &args.epochs)?;
    let text = comparison.render(&subject, subject.manifest.rules_version())?;
    out.write_all(text.as_bytes()).map_err(|e| ProofError::new(74, format!("the report cannot be written: {e}")))?;
    Ok(command_end(&comparison))
}

/// What a comparison means for the exit code: a difference is a failed check, an epoch the run did not commit
/// or a comparison of nothing is something that could not be done (§2; PROOF-224, PROOF-471).
// @spec NC-GYM-CARD-PROOF-224, NC-GYM-CARD-PROOF-471, NC-GYM-CARD-PROOF-732
pub fn command_end(comparison: &Comparison) -> CommandEnd {
    let failed: Vec<String> = comparison.difference.iter().map(|d| d.summary()).chain(comparison.lost.map(lost)).collect();
    let mut unavailable: Vec<String> =
        comparison.not_committed.iter().map(|id| format!("epoch {id} was not committed by this run")).collect();
    // Whatever kept the comparison from passing, it is never exit 0.
    if failed.is_empty() && unavailable.is_empty() && !comparison.passed() {
        let what = if comparison.compared.is_empty() { "no epoch was compared" } else { "the sinks were not compared" };
        unavailable.push(what.into());
    }
    CommandEnd { failed, unavailable }
}

/// A run directory whose inputs were checked.
struct RunDir {
    dir: PathBuf,
    manifest: Manifest,
    epochs: Epochs,
    /// The request, which tells a run made again which images are wanted.
    selection: EpochSelection,
    /// The valid images of the savepoint pair and their epochs, once they were asked for.
    pair: Option<Vec<(PathBuf, u64)>>,
    /// The epochs of which an image in the directory itself was taken.
    held: BTreeSet<u64>,
    /// The run made again, once an image was missing.
    again: Option<Again>,
    notes: Vec<String>,
}

impl RunDir {
    fn open(dir: &Path, manifest: Manifest, epochs: &EpochSelection) -> Result<RunDir, ProofError> {
        Ok(RunDir {
            dir: dir.into(),
            epochs: Epochs::read(dir)?,
            manifest,
            selection: epochs.clone(),
            pair: None,
            held: BTreeSet::new(),
            again: None,
            notes: vec![],
        })
    }
    /// Judges one file as the image of an epoch: `None` when it does not exist, the inner `Err` when it is no
    /// valid image. An image of another run is refused.
    fn read(&mut self, path: &Path) -> Result<Option<Result<Image, String>>, ProofError> {
        let Some(found) = Image::read(path)? else { return Ok(None) };
        let image = match found {
            Ok(image) => image,
            Err(why) => return Ok(Some(Err(format!("{}: {why}", path.display())))),
        };
        if let Some(note) = run_tag_note(&image, &self.manifest)? {
            self.notes.push(format!("{}: {note}", path.display()));
        }
        Ok(Some(Ok(image)))
    }
    /// The file of the savepoint pair that holds a valid image of an epoch. One of the pair may be torn or of
    /// another epoch; that is no finding about this one.
    fn in_pair(&mut self, epoch_id: u64) -> Result<Option<PathBuf>, ProofError> {
        if self.pair.is_none() {
            let mut pair = vec![];
            for path in [files::IMAGE_A, files::IMAGE_B].map(|name| self.dir.join(name)) {
                if let Some(Ok(image)) = Image::read(&path)? {
                    image::check_belongs(&image, &self.manifest)?;
                    pair.push((path, image.header.epoch_id));
                }
            }
            self.pair = Some(pair);
        }
        Ok(self.pair.iter().flatten().find(|(_, id)| *id == epoch_id).map(|(path, _)| path.clone()))
    }
    /// The requested epochs from `first` on of which the directory has neither a kept image nor one in the pair.
    // @spec NC-GYM-CARD-PROOF-731
    fn missing(&mut self, first: u64) -> Result<BTreeSet<u64>, ProofError> {
        let committed = self.epochs.epochs.iter().map(|line| line.epoch_id);
        let asked: BTreeSet<u64> = match &self.selection {
            EpochSelection::Last => BTreeSet::from([first]),
            EpochSelection::All => committed.collect(),
            EpochSelection::Ids(ids) => ids.iter().copied().collect(),
        };
        let mut missing = BTreeSet::new();
        for id in asked.into_iter().filter(|id| *id >= first) {
            let kept = image_path(&self.dir, id);
            let kept = kept.try_exists().map_err(|e| ProofError::new(74, format!("{}: {e}", kept.display())))?;
            if !kept && self.in_pair(id)?.is_none() {
                missing.insert(id);
            }
        }
        Ok(missing)
    }
    /// The last epoch the run committed, when the directory holds no valid image of it.
    // @spec NC-GYM-CARD-PROOF-732
    fn lost(&mut self) -> Result<Option<u64>, ProofError> {
        let Some(last) = self.epochs.epochs.iter().map(|line| line.epoch_id).max() else { return Ok(None) };
        let holds = self.held.contains(&last)
            || matches!(Image::read(&image_path(&self.dir, last))?, Some(Ok(image)) if image.header.epoch_id == last)
            || self.in_pair(last)?.is_some();
        Ok((!holds).then_some(last))
    }
}

/// The line to print about an image that carries no run tag. An image of another run is refused with
/// `CARD-E-IMAGE-FOREIGN` (PROOF-536 to PROOF-538).
fn run_tag_note(image: &Image, manifest: &Manifest) -> Result<Option<&'static str>, ProofError> {
    Ok((image::check_belongs(image, manifest)? == RunTag::Absent).then_some(image::UNTAGGED))
}

fn read_file(path: &Path) -> Result<Vec<u8>, ProofError> {
    std::fs::read(path).map_err(|e| read_error(&path.display().to_string(), &e))
}

impl Subject for RunDir {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        let path = self.dir.join(files::INGRESS);
        let file = std::fs::File::open(&path).map_err(|e| read_error(&path.display().to_string(), &e))?;
        Ok(Box::new(file))
    }
    fn epochs(&self) -> &Epochs {
        &self.epochs
    }
    // @spec NC-GYM-CARD-PROOF-222, NC-GYM-CARD-PROOF-475, NC-GYM-CARD-PROOF-476
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        let kept = image_path(&self.dir, epoch_id);
        let own = match self.read(&kept)? {
            Some(found) => Some((kept, found)),
            None => match self.in_pair(epoch_id)? {
                Some(path) => self.read(&path)?.map(|found| (path, found)),
                None => None,
            },
        };
        if let Some((path, found)) = own {
            return Ok(found.and_then(|image| match image.header.epoch_id {
                id if id == epoch_id => {
                    self.held.insert(id);
                    Ok(image)
                }
                id => Err(format!("{}: it is an image of epoch {id}", path.display())),
            }));
        }
        if self.again.is_none() {
            let wanted = self.missing(epoch_id)?;
            self.again = Some(Again::run(&self.dir, wanted)?);
        }
        self.again.as_mut().expect("made above").image(epoch_id)
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        read_file(&self.dir.join(files::EGRESS))
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        read_file(&self.dir.join(files::DLQ))
    }
}

/// The name of the scratch directory, inside the run directory so that the ingress can be a hard link.
const AGAIN: &str = "compare.tmp";

/// Removes the scratch directory with all it holds; none is no error. Refuses one with something in it that no run makes.
// @spec NC-GYM-CARD-PROOF-997
fn remove_scratch(dir: &Path) -> Result<(), ProofError> {
    if !crate::plant(7) { refuse_foreign_run(dir)?; }
    OsDir.remove(dir).map_err(|e| ProofError::new(74, format!("{}: {e}", dir.display())))
}

/// A run made again in the scratch directory, on a thread of its own. Each wanted image comes over in memory
/// when its commit closes, so the directory never holds more than the savepoint pair of that run.
/// The directory is removed when the comparison ends.
struct Again {
    dir: PathBuf,
    /// `None` once no further image is asked for.
    images: Option<Receiver<Image>>,
    stop: Arc<AtomicBool>,
    run: Option<JoinHandle<Result<(), ProofError>>>,
}

impl Again {
    // @spec NC-GYM-CARD-PROOF-222, NC-GYM-CARD-PROOF-730
    fn run(of: &Path, wanted: BTreeSet<u64>) -> Result<Again, ProofError> {
        let dir = of.join(AGAIN);
        remove_scratch(&dir)?;
        // Nobody waits in the channel: the run goes on when the image has been taken.
        let (sender, images) = sync_channel(0);
        let stop = Arc::new(AtomicBool::new(false));
        let mut again = Again { dir: dir.clone(), images: Some(images), stop: stop.clone(), run: None };
        link_stream(of, &dir)?;
        let mut taps = Taps(Some(Tap { inner: FsStorage, wanted, images: sender, stop, header: None, renamed: None }));
        // Its own end checks are those of `run`. Here only its images count, and they are compared.
        let run = move || start(&dir, &Options::default(), &Expected::default(), &mut taps).map(|_| ()).map_err(explain);
        let run = std::thread::Builder::new().name("compare again".into()).spawn(run);
        again.run = Some(run.map_err(|e| ProofError::new(74, format!("no thread for the run made again: {e}")))?);
        Ok(again)
    }
    /// The image of a wanted epoch. They are asked for in the order of the stream; one that is passed over is dropped.
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        while let Some(image) = self.images.as_ref().and_then(|images| images.recv().ok()) {
            if image.header.epoch_id == epoch_id {
                return Ok(Ok(image));
            }
        }
        // The run is over. Its error says why, if it has one.
        self.end()?;
        Ok(Err("none was kept, and the pipeline run again over the same stream did not commit the epoch".into()))
    }
    /// Lets the run end at its next commit, if it has not, and gives its error.
    fn end(&mut self) -> Result<(), ProofError> {
        self.stop.store(true, Ordering::SeqCst);
        self.images = None;
        match self.run.take().map(JoinHandle::join) {
            Some(Ok(ended)) => ended,
            Some(Err(_)) => Err(ProofError::new(1, "the pipeline run again over the same stream panicked")),
            None => Ok(()),
        }
    }
}

// @spec NC-GYM-CARD-PROOF-734
impl Drop for Again {
    fn drop(&mut self) {
        let _ = self.end();
        let _ = remove_scratch(&self.dir);
    }
}

/// The file system under the savepoints of a run made again. It sees a commit close as the probe does
/// (`proof-design.md` §5.2): at the directory sync after the rename of a new image, or at the `sync_data` after a header written in place.
struct Tap {
    inner: FsStorage,
    wanted: BTreeSet<u64>,
    images: SyncSender<Image>,
    stop: Arc<AtomicBool>,
    /// The file whose header the commit has written.
    header: Option<PathBuf>,
    /// Where a new image was renamed to.
    renamed: Option<PathBuf>,
}

impl Tap {
    /// The commit of the image in `path` closed. An error ends the run: no further image is wanted.
    fn closed(&mut self, path: &Path) -> std::io::Result<()> {
        self.header = None;
        if !self.stop.load(Ordering::SeqCst) {
            let mut head = [0; 128];
            let mut file = std::fs::File::open(path)?;
            file.read_exact(&mut head)?;
            let epoch_id = nc_abi::bytemuck::cast::<_, SavepointHeader>(head).epoch_id;
            if !self.wanted.remove(&epoch_id) {
                return Ok(());
            }
            let image = Image::from_bytes(&std::fs::read(path)?).map_err(std::io::Error::other)?;
            if self.images.send(image).is_ok() && !self.wanted.is_empty() {
                return Ok(());
            }
        }
        Err(std::io::Error::other("no further image is wanted"))
    }
}

impl Storage for Tap {
    type File = (PathBuf, std::fs::File);
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        Ok((path.into(), self.inner.open(path, mode)?))
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        self.inner.len(&mut f.1)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        self.inner.set_len(&mut f.1, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.inner.write_at(&mut f.1, offset, buf)?;
        if offset == 0 {
            self.header = Some(f.0.clone());
        }
        Ok(())
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.inner.read_at(&mut f.1, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        self.inner.sync_data(&mut f.1)?;
        // A new image has its temporary name here and closes later.
        let in_place = [files::IMAGE_A, files::IMAGE_B].iter().any(|name| f.0.ends_with(name));
        if in_place && self.header.as_ref() == Some(&f.0) {
            self.closed(&f.0)?;
        }
        Ok(())
    }
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        self.inner.start_writeback(&mut f.1)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.inner.rename(from, to)?;
        self.renamed = Some(to.into());
        Ok(())
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.inner.sync_dir(dir)?;
        match self.renamed.take() {
            Some(path) => self.closed(&path),
            None => Ok(()),
        }
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}

/// The wrappers of a run made again: only its savepoint storage is wrapped. `start` asks for each once.
struct Taps(Option<Tap>);

impl Wrappers for Taps {
    type Source = FileSource;
    type Egress = FileSink;
    type Dlq = FileSink;
    type Storage = Tap;
    type Tick = Settlement;
    fn source(&mut self, inner: FileSource) -> Result<FileSource, NcError> {
        Ok(inner)
    }
    fn egress(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn storage(&mut self, _: FsStorage) -> Result<Tap, NcError> {
        Ok(self.0.take().expect("asked for once"))
    }
    fn tick(&mut self, inner: Settlement) -> Result<Settlement, NcError> {
        Ok(inner)
    }
}

#[cfg(test)]
mod tests;
