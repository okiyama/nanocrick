//! File source and file sinks (runtime-design §5).
use super::{Sink, Source};
use crate::NcError;
use nc_abi::{bytemuck, WireRecord};
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

const REC: u64 = 128;

/// Starts writing back `len` bytes of `file` at `offset` (`len` 0: to the end of the file) without
/// waiting and without making anything durable; `fdatasync` stays the only durability point.
/// Linux `sync_file_range(SYNC_FILE_RANGE_WRITE)`; elsewhere nothing. Advisory: a failure here
/// would surface at the next `fdatasync`, so it is ignored.
pub(crate) fn start_writeback(file: &File, offset: u64, len: u64) {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        extern "C" {
            fn sync_file_range(fd: i32, offset: i64, nbytes: i64, flags: u32) -> i32;
        }
        const SYNC_FILE_RANGE_WRITE: u32 = 2;
        // SAFETY: a plain system call on a descriptor `file` keeps open; no memory is passed.
        let _ = unsafe { sync_file_range(file.as_raw_fd(), offset as i64, len as i64, SYNC_FILE_RANGE_WRITE) };
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (file, offset, len);
}

/// Reads whole 128-byte records; a trailing partial record is `NC-E-INPUT-TRUNCATED`
/// once every complete record before it has been pulled.
pub struct FileSource {
    file: File,
    path: PathBuf,
    len_bytes: u64,
    /// Next record index to read.
    pos: u64,
}

impl FileSource {
    /// Opens `path` for reading from record 0; `NC-E-INPUT-MISSING` when it does not exist, `NC-E-IO` for any other failure including a directory.
    pub fn open(path: &Path) -> Result<FileSource, NcError> {
        let file = File::open(path).map_err(|e| match e.kind() {
            ErrorKind::NotFound => NcError::new("NC-E-INPUT-MISSING", format!("{}: {e}", path.display())),
            _ => NcError::io(path.display(), e),
        })?;
        let meta = file.metadata().map_err(|e| NcError::io(path.display(), e))?;
        if meta.is_dir() {
            return Err(NcError::io(path.display(), std::io::Error::new(ErrorKind::Other, "is a directory")));
        }
        let len_bytes = meta.len();
        Ok(FileSource { file, path: path.to_path_buf(), len_bytes, pos: 0 })
    }
}

impl Source for FileSource {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let whole = self.len_bytes / REC;
        let n = whole.saturating_sub(self.pos).min(buf.len() as u64) as usize;
        if n == 0 {
            if self.pos >= whole && !self.len_bytes.is_multiple_of(REC) && !buf.is_empty() {
                return Err(NcError::new(
                    "NC-E-INPUT-TRUNCATED",
                    format!("{}: {} trailing bytes after record {whole}", self.path.display(), self.len_bytes % REC),
                ));
            }
            return Ok(0);
        }
        let bytes: &mut [u8] = bytemuck::cast_slice_mut(&mut buf[..n]);
        self.file.read_exact_at(bytes, self.pos * REC).map_err(|e| NcError::io(self.path.display(), e))?;
        self.pos += n as u64;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.pos = record_index;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(self.len_bytes / REC)
    }
}

/// Appends whole records; `sync` is `fdatasync`; `truncate(n)` sets the length to `n * 128`.
pub struct FileSink {
    /// `None` only for a sink made by `open_lazy` that has not been used yet.
    file: Option<File>,
    path: PathBuf,
    records: u64,
}

fn check_parent(path: &Path) -> Result<(), NcError> {
    match path.parent().filter(|d| !d.as_os_str().is_empty()) {
        Some(d) if !d.is_dir() => Err(NcError::new("NC-E-IO", format!("{}: parent directory does not exist", path.display()))),
        _ => Ok(()),
    }
}

impl FileSink {
    /// Opens (creating if missing, never truncating) the sink file.
    // @spec NC-CORE-STATE-044
    pub fn open(path: &Path) -> Result<FileSink, NcError> {
        let mut sink = FileSink::open_lazy(path)?;
        sink.file()?;
        Ok(sink)
    }

    /// Like `open`, but creates nothing yet: the file is created (never truncated) by the first
    /// `push`, `sync` or `truncate`, and until then it counts as holding 0 records. The CLI opens
    /// its sinks this way, so a run that fails a check before the restore leaves no new sink file
    /// behind (NC-CORE-RT-043). The parent directory is checked here (`NC-E-IO`).
    // @spec NC-CORE-STATE-044
    pub fn open_lazy(path: &Path) -> Result<FileSink, NcError> {
        check_parent(path)?;
        Ok(FileSink { file: None, path: path.to_path_buf(), records: 0 })
    }

    /// The sink file, opened (creating it if missing) on first use.
    fn file(&mut self) -> Result<&mut File, NcError> {
        let file = match self.file.take() {
            Some(file) => file,
            None => {
                let file = OpenOptions::new().read(true).append(true).create(true).open(&self.path).map_err(|e| NcError::io(self.path.display(), e))?;
                self.records = file.metadata().map_err(|e| NcError::io(self.path.display(), e))?.len() / REC;
                file
            }
        };
        Ok(self.file.insert(file))
    }
}

impl Sink for FileSink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if recs.is_empty() {
            return Ok(());
        }
        // Opening the file (lazily) sets `records` from its length, so `at` is read after it.
        self.file()?;
        let at = self.records * REC;
        let (file, path) = (self.file.as_ref().expect("opened above"), &self.path);
        (&*file).write_all(bytemuck::cast_slice(recs)).map_err(|e| NcError::io(path.display(), e))?;
        start_writeback(file, at, recs.len() as u64 * REC);
        self.records += recs.len() as u64;
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.file()?.sync_data().map_err(|e| NcError::io(self.path.display(), e))?;
        Ok(self.records)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.file()?.set_len(record_count * REC).map_err(|e| NcError::io(self.path.display(), e))?;
        self.records = record_count;
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        let len = match &self.file {
            Some(file) => file.metadata(),
            None => std::fs::metadata(&self.path),
        };
        match len {
            Ok(m) => Ok(m.len() / REC),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(0),
            Err(e) => Err(NcError::io(self.path.display(), e)),
        }
    }
}
