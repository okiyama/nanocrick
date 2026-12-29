// lane: proof-barriers
//! What the real file adapters ask of the kernel (`proof-design.md` §11.3). No kill can show a missing `sync`, because
//! the page cache survives the process, and the probe sees only that the engine called the seam. This binary therefore
//! defines `fdatasync` and `fsync` itself: the linker resolves the standard library's references to them here. Each notes
//! the file behind the descriptor and makes the system call. The notes are of the whole process, so the binary has one test.
#![cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]

use nc_gym_card::proof::epochs::{EpochLine, EpochsWriter, Mark};
use nc_gym_card::proof::fixtures::{fixture, make};
use nc_gym_card::proof::{export_cmd, image};
use nc_gym_card::run::{start, Expected, NoWrappers, Options, Verdict};
use std::ffi::{c_int, c_long};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The numbers of `fsync` and `fdatasync`.
#[cfg(target_arch = "x86_64")]
const NUMBERS: (c_long, c_long) = (74, 75);
#[cfg(target_arch = "aarch64")]
const NUMBERS: (c_long, c_long) = (82, 83);

/// The files synced, in order. Only syncs that the kernel answered with success are here.
static SYNCED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

unsafe extern "C" {
    fn syscall(number: c_long, ...) -> c_long;
}

fn sync(number: c_long, fd: c_int) -> c_int {
    let file = std::fs::read_link(format!("/proc/self/fd/{fd}"));
    // SAFETY: both calls take one descriptor and no memory; a bad descriptor is an error the kernel returns.
    let result = unsafe { syscall(number, fd) } as c_int;
    if let (0, Ok(file), Ok(mut synced)) = (result, file, SYNCED.lock()) {
        synced.push(file);
    }
    result
}

/// In the place of the C library's.
#[unsafe(no_mangle)]
pub extern "C" fn fsync(fd: c_int) -> c_int {
    sync(NUMBERS.0, fd)
}

/// In the place of the C library's.
#[unsafe(no_mangle)]
pub extern "C" fn fdatasync(fd: c_int) -> c_int {
    sync(NUMBERS.1, fd)
}

/// The syncs since the last call, by file name, `.` for `dir` itself. One of a file elsewhere keeps its path.
fn synced(dir: &Path) -> Vec<String> {
    let taken = std::mem::take(&mut *SYNCED.lock().unwrap());
    let name = |file: &PathBuf| match file.strip_prefix(dir) {
        Ok(name) if name.as_os_str().is_empty() => ".".to_owned(),
        Ok(name) => name.display().to_string(),
        Err(_) => file.display().to_string(),
    };
    taken.iter().map(name).collect()
}

/// What a life has to sync that commits the epochs at these positions: the directory once both sinks are in it (B-010);
/// then for each epoch egress, the dead letters and the image, whose name a creation makes durable; and both sinks at
/// the end of the stream, which a life told to stop at an epoch does not reach (§5.2). The first two commits of a run
/// create their image, and the first commit of every later life replaces its own through a temporary file.
fn due(positions: std::ops::RangeInclusive<u64>, to_the_end: bool) -> Vec<&'static str> {
    let first = *positions.start();
    let mut due = vec!["."];
    for g in positions {
        due.extend(["egress.bin", "dlq.bin"]);
        due.extend(match g {
            g if (g <= 2 || g == first) && g % 2 == 1 => ["sp.a.tmp", "."],
            g if g <= 2 || g == first => ["sp.b.tmp", "."],
            // The slots and the trailer, then the header.
            g if g % 2 == 1 => ["sp.a", "sp.a"],
            _ => ["sp.b", "sp.b"],
        });
    }
    if to_the_end {
        due.extend(["egress.bin", "dlq.bin"]);
    }
    due
}

// @spec NC-GYM-CARD-PROOF-831, NC-GYM-CARD-PROOF-832, NC-GYM-CARD-PROOF-833
#[test]
fn every_commit_syncs_both_sinks_and_then_its_image_and_the_directory_when_it_gains_a_name() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sync-calls");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();

    // Without this, a toolchain that binds the standard library to the C library's functions would look like an engine
    // that syncs nothing.
    let file = std::fs::File::create(dir.join("own")).unwrap();
    synced(&dir);
    file.sync_data().unwrap();
    file.sync_all().unwrap();
    assert_eq!(synced(&dir), ["own", "own"], "the standard library's syncs do not come through this file");
    std::fs::remove_file(dir.join("own")).unwrap();

    make(&fixture("hostile-short").unwrap(), &dir).unwrap();
    synced(&dir);
    let life = |stop_at_epoch| {
        let options = Options { stop_at_epoch, ..Options::default() };
        let outcome = start(&dir, &options, &Expected::default(), &mut NoWrappers).unwrap();
        assert_eq!(outcome.verdict, Verdict::Pass);
        (outcome.report.epochs_committed, synced(&dir))
    };
    // The epoch ids are 1 and 3 to 9. The first life ends after the fourth; the second begins with a replacement.
    let (committed, first) = life(Some(5));
    assert_eq!((committed, first), (4, due(1..=4, false).into_iter().map(String::from).collect()));
    let (committed, second) = life(None);
    assert_eq!((committed, second), (4, due(5..=8, true).into_iter().map(String::from).collect()));

    // `card-year export` syncs its temporary file and then the directory that gained the name.
    // @spec NC-GYM-CARD-PROOF-1023
    // What the runs above committed is recorded here by hand, since no probe wrote it.
    let (_, newest) = image::newest(&dir).unwrap().unwrap();
    let line = EpochLine::from_header(Mark::Closed, 0, &newest.header);
    EpochsWriter::open(&dir).unwrap().epoch(&line).unwrap();
    synced(&dir);
    export_cmd::export(&dir, None, Some(&dir.join("mine.img")), &mut Vec::new()).unwrap();
    assert_eq!(synced(&dir), [format!("card-year-export-{}-0.tmp", std::process::id()), ".".to_owned()]);
}
