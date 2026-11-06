#![allow(dead_code)]
use nc_abi::{bytemuck, WireRecord};
use nc_core::pipeline::Source;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use nc_ingress::storage::{FsStorage, OpenMode, Storage};

/// A fresh, empty scratch directory under the target directory.
pub fn scratch(name: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let base = option_env!("CARGO_TARGET_TMPDIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let d = base.join(format!("nc-ingress-{name}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn write(dir: &Path, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, bytes).unwrap();
    p
}

pub fn zeroed() -> WireRecord {
    <WireRecord as bytemuck::Zeroable>::zeroed()
}

/// Pulls until the source returns 0, `batch` records at a time.
pub fn drain(src: &mut dyn Source, batch: usize) -> Vec<WireRecord> {
    let mut out = Vec::new();
    let mut buf = vec![zeroed(); batch];
    loop {
        let n = src.pull(&mut buf).unwrap();
        if n == 0 {
            return out;
        }
        out.extend_from_slice(&buf[..n]);
    }
}

pub fn records_of(bytes: &[u8]) -> Vec<WireRecord> {
    assert_eq!(bytes.len() % 128, 0);
    bytes.chunks_exact(128).map(bytemuck::pod_read_unaligned).collect()
}

pub fn bytes_of(recs: &[WireRecord]) -> Vec<u8> {
    bytemuck::cast_slice(recs).to_vec()
}

pub fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_default()
}

pub fn read_str(p: &Path) -> String {
    String::from_utf8(read(p)).unwrap()
}

/// The data records (status NORMAL) of `recs`.
pub fn data(recs: &[WireRecord]) -> Vec<WireRecord> {
    recs.iter().copied().filter(|r| r.status_flag == nc_abi::status::NORMAL).collect()
}

/// A `Storage` over `FsStorage` that records every operation.
#[derive(Clone, Default)]
pub struct Rec {
    log: Arc<Mutex<Vec<String>>>,
}

impl Rec {
    pub fn log(&self, s: String) {
        self.log.lock().unwrap().push(s);
    }
    pub fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.log.lock().unwrap())
    }
}

pub fn name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

impl Storage for Rec {
    type File = (<FsStorage as Storage>::File, String);
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File> {
        self.log(format!("open {} {mode:?}", name(path)));
        Ok((FsStorage.open(path, mode)?, name(path)))
    }
    fn exists(&mut self, path: &Path) -> std::io::Result<bool> {
        self.log(format!("exists {}", name(path)));
        FsStorage.exists(path)
    }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> {
        self.log(format!("len {}", f.1));
        FsStorage.len(&mut f.0)
    }
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()> {
        self.log(format!("set_len {} {len}", f.1));
        FsStorage.set_len(&mut f.0, len)
    }
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()> {
        self.log(format!("write_at {} {offset} {}", f.1, buf.len()));
        FsStorage.write_at(&mut f.0, offset, buf)
    }
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.log(format!("read_at {} {offset} {}", f.1, buf.len()));
        FsStorage.read_at(&mut f.0, offset, buf)
    }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> {
        self.log(format!("sync_data {}", f.1));
        FsStorage.sync_data(&mut f.0)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.log(format!("rename {} {}", name(from), name(to)));
        FsStorage.rename(from, to)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.log("sync_dir".to_string());
        FsStorage.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.log(format!("remove {}", name(path)));
        FsStorage.remove(path)
    }
}

