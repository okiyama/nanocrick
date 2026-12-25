// lane: proof-compare
//! A savepoint storage that tells when a commit has closed, so that its image can be taken before the next one
//! replaces a file of the pair (`proof-design.md` §9.2).

use crate::run::files;
use nanocrick::savepoint::{OpenMode, Storage};
use std::path::{Path, PathBuf};

/// Called with the path of an image when its commit has closed, on the thread that commits. An error ends the run.
pub(crate) type Closed = Box<dyn FnMut(&Path) -> std::io::Result<()> + Send>;

/// The storage under the savepoints of a run whose images are handed over. It sees a commit close as the probe does
/// (§5.2): at the directory sync after the rename of a new image, or at the `sync_data` after a header written in place.
pub(crate) struct Tap<S> {
    inner: S,
    closed: Closed,
    /// The file whose header the commit has written.
    header: Option<PathBuf>,
    /// Where a new image was renamed to.
    renamed: Option<PathBuf>,
}

impl<S> Tap<S> {
    /// A storage that calls `closed` at the close of each commit.
    pub(crate) fn new(inner: S, closed: Closed) -> Tap<S> {
        Tap { inner, closed, header: None, renamed: None }
    }
}

impl<S: Storage> Storage for Tap<S> {
    type File = (PathBuf, S::File);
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
            self.header = None;
            (self.closed)(&f.0)?;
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
            Some(path) => {
                self.header = None;
                (self.closed)(&path)
            }
            None => Ok(()),
        }
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.inner.remove(path)
    }
}
