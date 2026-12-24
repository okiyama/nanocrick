// lane: fix-life
//! The scratch directory of a suite and what a killed command leaves of it.

use super::*;

/// Removes like [`rundir::OsDir`], but stops at one removal when half of the directory is gone, as a kill would.
struct Stopping {
    /// How many removals still pass; `None` for all.
    left: Option<usize>,
}

impl DirOps for Stopping {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        match &mut self.left {
            Some(0) => {
                rundir::OsDir.remove(&path.join("a"))?;
                return Err(std::io::Error::other("stopped"));
            }
            Some(left) => *left -= 1,
            None => {}
        }
        rundir::OsDir.remove(path)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        rundir::OsDir.sync_dir(dir)
    }
}

fn put(dir: &Path, what: &str) {
    ["a", "b"].iter().for_each(|name| std::fs::write(dir.join(name), what).unwrap());
}

/// What the evidence consists of: the files `a` and `b`, where they exist.
fn evidence(dir: &Path) -> [Option<String>; 2] {
    ["a", "b"].map(|name| std::fs::read_to_string(dir.join(name)).ok())
}

// @spec NC-GYM-CARD-PROOF-976, NC-GYM-CARD-PROOF-977
#[test]
fn a_replay_stopped_in_the_middle_of_any_removal_leaves_whole_evidence_for_the_next_command() {
    let tmp = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/attack-scratch");
    let whole = |what: &str| [Some(what.to_owned()), Some(what.to_owned())];
    let (mut stopped_after_the_case, mut passes) = (0, 0);
    while passes < 50 {
        rundir::OsDir.remove(&tmp).unwrap();
        let scratch = Scratch::of(&tmp, Suite::Sim);
        std::fs::create_dir_all(&scratch.dir).unwrap();
        put(&scratch.dir, "old");
        let mut ops = Stopping { left: Some(passes) };
        let mut case_ran = false;
        let ended = scratch.prepare(true, &mut ops).and_then(|()| {
            put(&scratch.dir, "new");
            case_ran = true;
            scratch.settle(true, &mut ops)
        });
        // The next command is refused.
        scratch.prepare(true, &mut rundir::OsDir).unwrap();
        scratch.settle(false, &mut rundir::OsDir).unwrap();
        let left = evidence(&scratch.dir);
        assert!(left == whole("old") || case_ran && left == whole("new"), "stopped at removal {passes}: {left:?}");
        assert!(!scratch.before.exists() && !scratch.rubbish.exists());
        if ended.is_ok() {
            assert_eq!(left, whole("new"));
            break;
        }
        stopped_after_the_case += usize::from(case_ran);
        passes += 1;
    }
    assert!(stopped_after_the_case > 0 && passes < 50, "{stopped_after_the_case} of {passes}");
}
