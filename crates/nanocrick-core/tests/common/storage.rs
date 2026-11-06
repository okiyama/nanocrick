//! Test storages behind the `Storage` seam (state-design §9): files kept in memory, and a wrapper
//! that records every operation and can fail or slow down a chosen one.
#![allow(dead_code)]
use nc_core::savepoint::{OpenMode, Storage};
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// One `Storage` operation: operation, path, offset, length and the bytes written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Open(PathBuf, OpenMode),
    Exists(PathBuf),
    Len(PathBuf),
    SetLen(PathBuf, u64),
    WriteAt(PathBuf, u64, Vec<u8>),
    ReadAt(PathBuf, u64, usize),
    SyncData(PathBuf),
    StartWriteback(PathBuf),
    Rename(PathBuf, PathBuf),
    SyncDir(PathBuf),
    Remove(PathBuf),
}

impl Op {
    /// The operation's name.
    pub fn name(&self) -> &'static str {
        match self {
            Op::Open(..) => "open",
            Op::Exists(..) => "exists",
            Op::Len(..) => "len",
            Op::SetLen(..) => "set_len",
            Op::WriteAt(..) => "write_at",
            Op::ReadAt(..) => "read_at",
            Op::SyncData(..) => "sync_data",
            Op::StartWriteback(..) => "start_writeback",
            Op::Rename(..) => "rename",
            Op::SyncDir(..) => "sync_dir",
            Op::Remove(..) => "remove",
        }
    }
}

/// The files of a `MemStorage`, shared with the test that inspects them.
pub type Files = Arc<Mutex<BTreeMap<PathBuf, Vec<u8>>>>;

/// Files kept in memory; nothing reaches the file system.
#[derive(Clone, Default)]
pub struct MemStorage {
    pub files: Files,
}

/// An open `MemStorage` file.
pub struct MemFile {
    path: PathBuf,
    read: bool,
    write: bool,
}

fn denied() -> io::Error {
    io::Error::new(ErrorKind::PermissionDenied, "mode does not allow it")
}

impl MemStorage {
    fn with<R>(&self, f: &MemFile, op: impl FnOnce(&mut Vec<u8>) -> io::Result<R>) -> io::Result<R> {
        let mut files = self.files.lock().unwrap();
        let bytes = files.get_mut(&f.path).ok_or(ErrorKind::NotFound)?;
        op(bytes)
    }
}

impl Storage for MemStorage {
    type File = MemFile;
    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<MemFile> {
        let mut files = self.files.lock().unwrap();
        let (read, write) = match mode {
            OpenMode::Read => (true, false),
            OpenMode::ReadWrite => (true, true),
            OpenMode::CreateTruncate => (false, true),
        };
        if mode == OpenMode::CreateTruncate {
            files.insert(path.to_path_buf(), Vec::new());
        } else if !files.contains_key(path) {
            return Err(ErrorKind::NotFound.into());
        }
        Ok(MemFile { path: path.to_path_buf(), read, write })
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        Ok(self.files.lock().unwrap().contains_key(path))
    }
    fn len(&mut self, f: &mut MemFile) -> io::Result<u64> {
        self.with(f, |b| Ok(b.len() as u64))
    }
    fn set_len(&mut self, f: &mut MemFile, len: u64) -> io::Result<()> {
        if !f.write {
            return Err(denied());
        }
        self.with(f, |b| {
            b.resize(len as usize, 0);
            Ok(())
        })
    }
    fn write_at(&mut self, f: &mut MemFile, offset: u64, buf: &[u8]) -> io::Result<()> {
        if !f.write {
            return Err(denied());
        }
        self.with(f, |b| {
            let end = offset as usize + buf.len();
            if b.len() < end {
                b.resize(end, 0);
            }
            b[offset as usize..end].copy_from_slice(buf);
            Ok(())
        })
    }
    fn read_at(&mut self, f: &mut MemFile, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        if !f.read {
            return Err(denied());
        }
        self.with(f, |b| {
            let end = offset as usize + buf.len();
            if b.len() < end {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            buf.copy_from_slice(&b[offset as usize..end]);
            Ok(())
        })
    }
    fn sync_data(&mut self, f: &mut MemFile) -> io::Result<()> {
        self.with(f, |_| Ok(()))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let mut files = self.files.lock().unwrap();
        let bytes = files.remove(from).ok_or(ErrorKind::NotFound)?;
        files.insert(to.to_path_buf(), bytes);
        Ok(())
    }
    fn sync_dir(&mut self, _dir: &Path) -> io::Result<()> {
        Ok(())
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.files.lock().unwrap().remove(path).map(|_| ()).ok_or_else(|| ErrorKind::NotFound.into())
    }
}

/// What a `Recording` storage has seen and what it injects.
#[derive(Default)]
pub struct Control {
    /// Every operation attempted, the failing one included.
    pub log: Vec<Op>,
    /// Fails the operation of this 0-based index (counted over `log`) with this error kind.
    pub fail_at: Option<(usize, ErrorKind)>,
    /// Sleeps this long in every `read_at`.
    pub slow_reads: Option<Duration>,
}

/// A storage that records every operation into a shared `Control` and delegates to `inner`.
pub struct Recording<S> {
    pub inner: S,
    pub ctl: Arc<Mutex<Control>>,
}

impl<S> Recording<S> {
    pub fn new(inner: S) -> (Recording<S>, Arc<Mutex<Control>>) {
        let ctl = Arc::new(Mutex::new(Control::default()));
        (Recording { inner, ctl: ctl.clone() }, ctl)
    }
    /// Records `op` and returns the injected error, if this is the operation to fail.
    fn note(&self, op: Op) -> io::Result<()> {
        let mut c = self.ctl.lock().unwrap();
        let i = c.log.len();
        c.log.push(op);
        match c.fail_at {
            Some((k, kind)) if k == i => Err(io::Error::new(kind, format!("injected failure of operation {i}"))),
            _ => Ok(()),
        }
    }
}

impl<S: Storage> Storage for Recording<S> {
    type File = (PathBuf, S::File);
    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<Self::File> {
        self.note(Op::Open(path.to_path_buf(), mode))?;
        Ok((path.to_path_buf(), self.inner.open(path, mode)?))
    }
    fn exists(&mut self, path: &Path) -> io::Result<bool> {
        self.note(Op::Exists(path.to_path_buf()))?;
        self.inner.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> io::Result<u64> {
        self.note(Op::Len(f.0.clone()))?;
        self.inner.len(&mut f.1)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> io::Result<()> {
        self.note(Op::SetLen(f.0.clone(), len))?;
        self.inner.set_len(&mut f.1, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> io::Result<()> {
        self.note(Op::WriteAt(f.0.clone(), offset, buf.to_vec()))?;
        self.inner.write_at(&mut f.1, offset, buf)
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.note(Op::ReadAt(f.0.clone(), offset, buf.len()))?;
        let slow = self.ctl.lock().unwrap().slow_reads;
        if let Some(d) = slow {
            std::thread::sleep(d);
        }
        self.inner.read_at(&mut f.1, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> io::Result<()> {
        self.note(Op::SyncData(f.0.clone()))?;
        self.inner.sync_data(&mut f.1)
    }
    fn start_writeback(&mut self, f: &mut Self::File) -> io::Result<()> {
        self.note(Op::StartWriteback(f.0.clone()))?;
        self.inner.start_writeback(&mut f.1)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.note(Op::Rename(from.to_path_buf(), to.to_path_buf()))?;
        self.inner.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.note(Op::SyncDir(dir.to_path_buf()))?;
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.note(Op::Remove(path.to_path_buf()))?;
        self.inner.remove(path)
    }
}
