//! `SimStorage` (sim-design §4.1): the `Storage` seam of the savepoint store over files held in
//! memory by a `SimWorld`, with the operation log and the storage faults of the fault plan.
use crate::world::{sim_crash, Fault, HeaderWrite, Image, Method, Mode, OpEntry, Point, SimWorld, Trigger, WorldState};
use nc_abi::{bytemuck, SavepointHeader};
use nc_core::savepoint::{OpenMode, Storage};
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

/// An open file of `SimStorage`: the inode it names and the path it was opened with.
#[derive(Clone, Debug)]
pub struct SimFile {
    inode: u64,
    path: PathBuf,
}

/// The in-memory `Storage` of a `SimWorld`. It performs no `std::fs` call: its results are those
/// `std::fs` gives on the same file state, every applied operation is durable at once, and a
/// crash discards nothing that was applied.
#[derive(Clone)]
pub struct SimStorage {
    world: SimWorld,
}

impl SimStorage {
    /// A storage over `world`'s files.
    pub fn new(world: &SimWorld) -> SimStorage {
        SimStorage { world: world.clone() }
    }
}

fn not_found(p: &Path) -> Error {
    Error::new(ErrorKind::NotFound, format!("{}: no such file", p.display()))
}

/// What the fault plan decided for one operation.
enum Decision {
    Apply,
    Crash,
    Torn(usize),
}

/// Logs the operation (when the world is not crashed), consults the plan and returns its
/// decision; a crashed world refuses the call without an index and without a log entry.
// @spec NC-DST-SIM-STOR-006, NC-DST-SIM-STOR-010, NC-DST-SIM-STOR-017, NC-DST-SIM-FAULT-003, NC-DST-SIM-FAULT-023
fn begin(w: &mut WorldState, clock: u64, method: Method, path: &Path, offset: u64, length: u64, buf: Option<&[u8]>) -> Result<(u64, Decision)> {
    if w.crashed {
        return Err(sim_crash());
    }
    let index = w.next_op;
    w.next_op += 1;
    let op = OpEntry { index, method, path: path.to_path_buf(), offset, length };
    let (point, header) = w.tracker.feed(&op);
    if let Some((p, e)) = point {
        w.run.points.push((p, e, index));
    }
    if header {
        if let Some(b) = buf.filter(|b| b.len() >= 128) {
            let h: SavepointHeader = bytemuck::pod_read_unaligned(&b[..128]);
            let mut bytes = [0u8; 128];
            bytes.copy_from_slice(&b[..128]);
            w.run.header_writes.push(HeaderWrite { index, path: path.to_path_buf(), t: clock, ingress_record_offset: h.ingress_record_offset, epoch_id: h.epoch_id, header: bytes });
        }
    }
    let is_write = op.method == Method::WriteAt;
    w.run.log.push(op);
    let mut decision = Decision::Apply;
    for (trigger, fault, fired) in w.plan.storage.iter_mut() {
        if *fired {
            continue;
        }
        let hit = match *trigger {
            Trigger::Op(n) => n == index,
            Trigger::Point(tp, te) => point == Some((tp, te)),
        };
        if !hit {
            continue;
        }
        match *fault {
            Fault::Crash => decision = Decision::Crash,
            Fault::TornWrite { at_byte } if is_write && (length as usize) > at_byte => decision = Decision::Torn(at_byte),
            Fault::TornWrite { .. } => continue,
        }
        *fired = true;
        break;
    }
    match decision {
        Decision::Crash => w.counters.crashes += 1,
        Decision::Torn(_) => w.counters.torn += 1,
        Decision::Apply => {}
    }
    Ok((index, decision))
}

/// Ends an applied operation: a crash decision marks the world crashed and returns the
/// simulated-crash error.
// @spec NC-DST-SIM-FAULT-001, NC-DST-SIM-FAULT-002
fn finish<T>(w: &mut WorldState, d: &Decision, v: Result<T>) -> Result<T> {
    match d {
        Decision::Apply => v,
        Decision::Crash | Decision::Torn(_) => {
            w.crashed = true;
            Err(sim_crash())
        }
    }
}

/// Where operation `index` is the last of a commit, keeps the file the commit left.
fn keep_image(w: &mut WorldState, index: u64) {
    let last = matches!(w.run.points.last(), Some((Point::Synced | Point::DirSynced, _, i)) if *i == index);
    if !(w.keep_images && last) {
        return;
    }
    let Some(h) = w.run.header_writes.last() else { return };
    let (epoch, path) = (h.epoch_id, if h.path.extension().is_some_and(|e| e == "tmp") { h.path.with_extension("") } else { h.path.clone() });
    if let Some(bytes) = w.files.get(&path).cloned() {
        w.run.images.push(Image { epoch, path, index, bytes });
    }
}

impl SimStorage {
    fn bytes<'a>(w: &'a mut WorldState, f: &SimFile) -> Result<&'a mut Vec<u8>> {
        w.files.inodes.get_mut(&f.inode).ok_or_else(|| not_found(&f.path))
    }
}

// @spec NC-DST-SIM-STOR-001, NC-DST-SIM-STOR-002, NC-DST-SIM-STOR-003, NC-DST-SIM-STOR-004, NC-DST-SIM-STOR-005, NC-DST-SIM-STOR-014, NC-DST-SIM-STOR-015, NC-DST-SIM-STOR-016
impl Storage for SimStorage {
    type File = SimFile;

    fn open(&mut self, path: &Path, mode: OpenMode) -> Result<SimFile> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let m = match mode {
            OpenMode::Read => Mode::Read,
            OpenMode::ReadWrite => Mode::ReadWrite,
            OpenMode::CreateTruncate => Mode::CreateTruncate,
        };
        let (_, d) = begin(&mut w, t, Method::Open(m), path, 0, 0, None)?;
        let r = match m {
            Mode::Read | Mode::ReadWrite => w.files.paths.get(path).map(|&inode| SimFile { inode, path: path.to_path_buf() }).ok_or_else(|| not_found(path)),
            Mode::CreateTruncate => {
                let inode = match w.files.paths.get(path) {
                    Some(&i) => {
                        w.files.inodes.insert(i, Vec::new());
                        i
                    }
                    None => w.files.create(path),
                };
                Ok(SimFile { inode, path: path.to_path_buf() })
            }
        };
        finish(&mut w, &d, r)
    }

    fn exists(&mut self, path: &Path) -> Result<bool> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::Exists, path, 0, 0, None)?;
        let r = Ok(w.files.paths.contains_key(path));
        finish(&mut w, &d, r)
    }

    fn len(&mut self, f: &mut SimFile) -> Result<u64> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::Len, &f.path, 0, 0, None)?;
        let r = Self::bytes(&mut w, f).map(|b| b.len() as u64);
        finish(&mut w, &d, r)
    }

    fn set_len(&mut self, f: &mut SimFile, len: u64) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::SetLen, &f.path, 0, len, None)?;
        let r = Self::bytes(&mut w, f).map(|b| b.resize(len as usize, 0));
        finish(&mut w, &d, r)
    }

    fn write_at(&mut self, f: &mut SimFile, offset: u64, buf: &[u8]) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::WriteAt, &f.path, offset, buf.len() as u64, Some(buf))?;
        let n = match d {
            Decision::Torn(k) => k,
            _ => buf.len(),
        };
        let r = Self::bytes(&mut w, f).map(|b| {
            let end = offset as usize + n;
            if b.len() < end {
                b.resize(end, 0);
            }
            b[offset as usize..end].copy_from_slice(&buf[..n]);
        });
        finish(&mut w, &d, r)
    }

    fn read_at(&mut self, f: &mut SimFile, offset: u64, buf: &mut [u8]) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::ReadAt, &f.path, offset, buf.len() as u64, None)?;
        let r = Self::bytes(&mut w, f).and_then(|b| {
            let end = offset as usize + buf.len();
            if end > b.len() {
                return Err(Error::new(ErrorKind::UnexpectedEof, "failed to fill whole buffer"));
            }
            buf.copy_from_slice(&b[offset as usize..end]);
            Ok(())
        });
        finish(&mut w, &d, r)
    }

    fn sync_data(&mut self, f: &mut SimFile) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (index, d) = begin(&mut w, t, Method::SyncData, &f.path, 0, 0, None)?;
        keep_image(&mut w, index);
        finish(&mut w, &d, Ok(()))
    }

    fn start_writeback(&mut self, f: &mut SimFile) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::StartWriteback, &f.path, 0, 0, None)?;
        finish(&mut w, &d, Ok(()))
    }

    fn rename(&mut self, from: &Path, to: &Path) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::Rename(to.to_path_buf()), from, 0, 0, None)?;
        let r = match w.files.paths.remove(from) {
            Some(i) => {
                w.files.paths.insert(to.to_path_buf(), i);
                Ok(())
            }
            None => Err(not_found(from)),
        };
        finish(&mut w, &d, r)
    }

    fn sync_dir(&mut self, dir: &Path) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (index, d) = begin(&mut w, t, Method::SyncDir, dir, 0, 0, None)?;
        keep_image(&mut w, index);
        finish(&mut w, &d, Ok(()))
    }

    fn remove(&mut self, path: &Path) -> Result<()> {
        let t = self.world.clock();
        let mut w = self.world.lock();
        let (_, d) = begin(&mut w, t, Method::Remove, path, 0, 0, None)?;
        let r = w.files.paths.remove(path).map(|_| ()).ok_or_else(|| not_found(path));
        finish(&mut w, &d, r)
    }
}
