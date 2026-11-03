//! Creation-commit syscall order (conformance-design §6.1 syscall-trace check, §6.3).
//! Parses `strace -f -y` output and checks write → fdatasync(target.tmp) → rename → fsync(dir).
use crate::cell::{resolve, RunDir, RunSpec, Runtime, Tally};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Write(PathBuf),
    Fdatasync(PathBuf),
    Fsync(PathBuf),
    Rename(PathBuf, PathBuf),
}

/// Strips the `[pid N] ` or `N ` prefix that `strace -f` adds; returns (pid, rest).
fn split_pid(line: &str) -> (String, &str) {
    if let Some(r) = line.strip_prefix("[pid ") {
        if let Some((pid, rest)) = r.split_once("] ") {
            return (pid.trim().to_string(), rest);
        }
    }
    match line.split_once(' ') {
        Some((pid, rest)) if pid.chars().all(|c| c.is_ascii_digit()) && !pid.is_empty() => (pid.to_string(), rest),
        _ => (String::new(), line),
    }
}

/// The path `-y` prints for the first fd argument: `N</path>`.
fn fd_path(args: &str) -> Option<PathBuf> {
    let s = args.find('<')?;
    let e = args[s..].find('>')? + s;
    Some(PathBuf::from(&args[s + 1..e]))
}

/// Quoted strings of the argument list, each joined with the `-y` path of the dirfd before it
/// when relative (`renameat(AT_FDCWD</d>, "a", ...)`).
fn quoted_paths(args: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut rest = args;
    let mut last_dir: Option<PathBuf> = None;
    loop {
        let q = rest.find('"');
        let a = rest.find('<');
        match (q, a) {
            (Some(qi), Some(ai)) if ai < qi => {
                last_dir = fd_path(&rest[ai..]);
                rest = &rest[ai + rest[ai..].find('>').unwrap_or(0) + 1..];
            }
            (Some(qi), _) => {
                let after = &rest[qi + 1..];
                let Some(end) = after.find('"') else { break };
                let p = PathBuf::from(&after[..end]);
                out.push(match (&last_dir, p.is_absolute()) {
                    (Some(d), false) => d.join(p),
                    _ => p,
                });
                last_dir = None;
                rest = &after[end + 1..];
            }
            _ => break,
        }
    }
    out
}

/// Parses an `strace -f -y` transcript into the successful events of interest, in start order.
/// An `<unfinished ...>` call takes its result from the matching `<... resumed>` line.
pub fn parse(text: &str) -> Vec<Event> {
    let mut events: Vec<(Event, Option<bool>)> = Vec::new();
    let mut pending: Vec<(String, String, usize)> = Vec::new(); // (pid, syscall, event index)
    let ok_of = |tail: &str| tail.rsplit_once(" = ").map(|(_, r)| !r.trim_start().starts_with('-'));
    for line in text.lines() {
        let (pid, rest) = split_pid(line.trim_end());
        if let Some(r) = rest.strip_prefix("<... ") {
            let Some((name, tail)) = r.split_once(" resumed>") else { continue };
            if let Some(k) = pending.iter().rposition(|(p, n, _)| *p == pid && n == name) {
                let (_, _, idx) = pending.remove(k);
                events[idx].1 = ok_of(tail);
            }
            continue;
        }
        let Some((name, args)) = rest.split_once('(') else { continue };
        let ev = match name {
            "write" | "pwrite64" | "pwritev" | "pwritev2" | "writev" => fd_path(args).map(Event::Write),
            "fdatasync" => fd_path(args).map(Event::Fdatasync),
            "fsync" => fd_path(args).map(Event::Fsync),
            "rename" | "renameat" | "renameat2" => {
                let q = quoted_paths(args);
                (q.len() >= 2).then(|| Event::Rename(q[0].clone(), q[1].clone()))
            }
            _ => None,
        };
        let Some(ev) = ev else { continue };
        if rest.contains("<unfinished ...>") {
            pending.push((pid, name.to_string(), events.len()));
            events.push((ev, Some(true)));
        } else {
            events.push((ev, ok_of(args)));
        }
    }
    events.into_iter().filter(|(_, ok)| *ok == Some(true)).map(|(e, _)| e).collect()
}

fn with_suffix(p: &Path, s: &str) -> PathBuf {
    let mut o = p.as_os_str().to_owned();
    o.push(s);
    PathBuf::from(o)
}

/// Checks every rename of `B.{a,b}.tmp` to `B.{a,b}`: image writes to the tmp file before it, an
/// `fdatasync` of the tmp file after its last write and before the rename, and an `fsync` of the
/// parent directory after the rename and before the next write to any savepoint file.
/// Returns the number of creation commits.
// @spec NC-LIB-CONF-025
pub fn check_creation_commits(events: &[Event], base: &Path) -> Result<usize, String> {
    let targets = [with_suffix(base, ".a"), with_suffix(base, ".b")];
    let is_sp_file = |p: &Path| targets.iter().any(|t| p == t || p == with_suffix(t, ".tmp"));
    let dir = base.parent().unwrap_or(Path::new("."));
    let mut commits = 0;
    let mut prev_rename = 0usize;
    for (k, e) in events.iter().enumerate() {
        let Event::Rename(from, to) = e else { continue };
        if !targets.contains(to) {
            continue;
        }
        let tmp = with_suffix(to, ".tmp");
        if *from != tmp {
            return Err(format!("rename of {} comes from {}, not {}", to.display(), from.display(), tmp.display()));
        }
        let last_write = (prev_rename..k).rev().find(|&j| events[j] == Event::Write(tmp.clone()));
        let Some(w) = last_write else {
            return Err(format!("creation commit of {}: no image write to {} before its rename", to.display(), tmp.display()));
        };
        if !(w + 1..k).any(|j| events[j] == Event::Fdatasync(tmp.clone())) {
            return Err(format!("creation commit of {}: no fdatasync({}) between its last write and the rename", to.display(), tmp.display()));
        }
        let next_sp_write = (k + 1..events.len()).find(|&j| matches!(&events[j], Event::Write(p) if is_sp_file(p))).unwrap_or(events.len());
        if !(k + 1..next_sp_write).any(|j| events[j] == Event::Fsync(dir.to_path_buf())) {
            return Err(format!(
                "creation commit of {}: no fsync({}) after the rename and before the next savepoint write",
                to.display(),
                dir.display()
            ));
        }
        commits += 1;
        prev_rename = k + 1;
    }
    Ok(commits)
}

pub struct Options {
    pub out: PathBuf,
    pub nc_rust: Option<PathBuf>,
}

/// The traced runtimes (conformance-design §6.3 `syscall-order`): `nc-rust` with native operators,
/// `nc-rust` with the C reference operators (`--operator-impl c-ffi`) and `nc-go`. A trace is
/// reported, and its run directory named, by the runtime name `matrix.tsv` uses.
const TRACED: [Runtime; 3] = [Runtime::RustNative, Runtime::RustCffi, Runtime::Go];

/// Runs `G1` under `strace` in each traced runtime and checks both creation commits of each
/// trace; returns the exit code.
// @spec NC-LIB-CONF-025
pub fn run(o: &Options, print: &mut dyn FnMut(&str)) -> i32 {
    let t0 = Instant::now();
    let mut tally = Tally::default();
    let strace_runs = Command::new("strace").arg("-V").stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false);
    let input = o.out.join("g1.bin");
    if strace_runs {
        if let Err(e) = std::fs::create_dir_all(&o.out).and_then(|_| nc_datagen::write_file(&input, &nc_datagen::g1())) {
            print(&format!("FAIL: {}: {e}", input.display()));
            return 1;
        }
    }
    for rt in TRACED {
        let label = rt.slug();
        tally.total += 1;
        let exe = if !strace_runs { Err("toolchain missing: strace".to_string()) } else { resolve(rt, o.nc_rust.as_deref()) };
        let exe = match exe {
            Ok(e) => e,
            Err(why) => {
                print(&format!("{label}: unavailable ({why})"));
                *tally.unavailable.entry((label.to_string(), why)).or_default() += 1;
                continue;
            }
        };
        let res = (|| -> Result<usize, String> {
            let d = RunDir::fresh(o.out.join(label)).map_err(|e| e.to_string())?;
            let trace = d.p("strace.txt");
            let spec = RunSpec { slots: 3000, partition: "3".into(), batch: None, ring: None, verify_ownership: false };
            let st = Command::new("strace")
                .args(["-f", "-y", "-e", "trace=openat,write,pwrite64,fdatasync,fsync,rename,renameat,renameat2", "-o"])
                .arg(&trace)
                .arg(&exe.path)
                .args(d.run_args(&exe, &input, &spec))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| e.to_string())?;
            if !st.success() {
                return Err(format!("traced run failed: {st}"));
            }
            let text = std::fs::read_to_string(&trace).map_err(|e| e.to_string())?;
            let n = check_creation_commits(&parse(&text), &d.p("sp"))?;
            if n != 2 {
                return Err(format!("expected 2 creation commits (epochs 1 and 2), found {n}"));
            }
            Ok(n)
        })();
        match res {
            Ok(n) => {
                tally.passed += 1;
                print(&format!("{label}: {n} creation commits in order (write, fdatasync(tmp), rename, fsync(dir))"));
            }
            Err(m) => {
                tally.failed += 1;
                print(&format!("{label}: FAILED {m}"));
            }
        }
    }
    print(&tally.summary("runtime traces", t0.elapsed()));
    tally.exit()
}
