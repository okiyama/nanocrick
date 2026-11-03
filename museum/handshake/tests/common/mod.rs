//! Shared support for the nc-handshake-tests: a sandbox holding a copy of the repository layout (the script
//! and the committed digests), stub runtimes and a healthy scenario, plus helpers to run
//! `verify_handshake.sh` and to read what the stubs logged.
#![allow(dead_code)]

use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const FIXTURES: [&str; 3] = ["g1", "g2", "g3"];
pub const HEADER_LEN: usize = 4096;
/// `align4096(3000 * 64)`.
pub const SLOT_REGION_LEN: usize = 192_512;
pub const TRAILER_OFFSET: usize = HEADER_LEN + SLOT_REGION_LEN;
pub const EXPORT_LEN: usize = TRAILER_OFFSET + 4096;
pub const RECORD: usize = 128;
const US: char = '\u{1f}';

const STUB_RUNTIME: &str = include_str!("../stubs/stub-runtime.sh");
const STUB_DATAGEN: &str = include_str!("../stubs/stub-datagen.sh");

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Deterministic pseudo-random bytes.
pub fn pattern(seed: u64, len: usize) -> Vec<u8> {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..len)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 24) as u8
        })
        .collect()
}

/// A savepoint export image for 3000 slots: header page with the fields of `NCSVPT.cpy`, slot region,
/// Merkle trailer. The slots and leaves are pseudo-random; the harness never validates them.
pub fn export_image(seed: u64, epoch: u64, ingress: u64, egress: u64, dlq: u64) -> Vec<u8> {
    export_image_slots(seed, 3000, epoch, ingress, egress, dlq)
}

/// The offset of the Merkle trailer of an export for `slots` slots: `4096 + align4096(slots * 64)`.
pub fn trailer_offset(slots: u64) -> usize {
    HEADER_LEN + (slots as usize * 64).div_ceil(4096) * 4096
}

/// `export_image` for `slots` slots: the slot region is `align4096(slots * 64)` bytes and the trailer one page.
pub fn export_image_slots(seed: u64, slots: u64, epoch: u64, ingress: u64, egress: u64, dlq: u64) -> Vec<u8> {
    let mut v = pattern(seed, trailer_offset(slots) + 4096);
    v[..HEADER_LEN].fill(0);
    v[0..8].copy_from_slice(b"NCRKSVPT");
    v[8..10].copy_from_slice(&1u16.to_le_bytes());
    v[10..12].copy_from_slice(&128u16.to_le_bytes());
    v[12..14].copy_from_slice(&64u16.to_le_bytes());
    v[14..16].copy_from_slice(&1u16.to_le_bytes());
    v[16..20].copy_from_slice(&65536u32.to_le_bytes());
    v[20..24].copy_from_slice(&3u32.to_le_bytes());
    for (off, val) in [(24, slots), (32, epoch), (40, ingress), (48, egress), (56, dlq)] {
        v[off..off + 8].copy_from_slice(&val.to_le_bytes());
    }
    let root = pattern(seed ^ 0x55, 32);
    v[64..96].copy_from_slice(&root);
    v[96..104].copy_from_slice(&(1_700_000_000_000_000_000u64 + epoch).to_le_bytes());
    v
}

/// The JSON stop line a runtime writes on stderr (runtime-design §7), with `records_dropped` derived.
pub fn stop_line(stop: &str, records_in: u64, out: u64, dlq: u64, control: u64, epochs: u64, last_epoch: u64) -> String {
    let dropped = records_in - out - dlq - control;
    format!(
        "{{\"code\":\"NC-OK\",\"records_in\":{records_in},\"records_out\":{out},\"records_dlq\":{dlq},\"records_dropped\":{dropped},\"records_control\":{control},\"epochs_committed\":{epochs},\"last_epoch\":{last_epoch},\"stop\":\"{stop}\",\"elapsed_ns\":123456}}\n"
    )
}

/// What one run leaves behind: its export image, egress and DLQ bytes and the stop line it prints.
#[derive(Clone)]
pub struct Run {
    pub export: Vec<u8>,
    pub egress: Vec<u8>,
    pub dlq: Vec<u8>,
    pub stderr: String,
}

/// The healthy scenario of fixture index `fx`: the three reference runs and the three relay legs, each leg
/// leaving exactly the artifacts of the reference run it is compared with and reporting the stop line a
/// correct resume reports (`records_in` = stop cursor - restore cursor).
pub fn healthy(fx: usize) -> Vec<(&'static str, Run)> {
    let seed = 1000 * (fx as u64 + 1);
    let egress = pattern(seed + 1, 80 * RECORD);
    let dlq = pattern(seed + 2, 12 * RECORD);
    let at = |e: u64, stderr: String| Run {
        export: export_image(seed + 10 * e, e, 2500 * e, 20 * e, 3 * e),
        egress: egress[..(20 * e) as usize * RECORD].to_vec(),
        dlq: dlq[..(3 * e) as usize * RECORD].to_vec(),
        stderr,
    };
    vec![
        ("ref-e1", at(1, stop_line("stop_at_epoch", 2500, 20, 3, 1, 1, 1))),
        ("ref-e2", at(2, stop_line("stop_at_epoch", 5000, 40, 6, 2, 2, 2))),
        ("ref-full", at(4, stop_line("end_of_stream", 10001, 80, 12, 5, 4, 4))),
        ("leg1", at(1, stop_line("stop_at_epoch", 2500, 20, 3, 1, 1, 1))),
        ("leg2", at(2, stop_line("stop_at_epoch", 2500, 20, 3, 1, 1, 2))),
        ("leg3", at(4, stop_line("end_of_stream", 5001, 40, 6, 3, 2, 4))),
    ]
}

/// The result of one run of the script.
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    pub fn all(&self) -> String {
        format!("--- stdout ---\n{}--- stderr ---\n{}", self.stdout, self.stderr)
    }

    pub fn assert_code(&self, want: i32) {
        assert_eq!(self.code, want, "{}", self.all());
    }

    /// The scratch directories the script reports keeping.
    pub fn kept_dirs(&self) -> Vec<PathBuf> {
        self.stderr
            .lines()
            .filter_map(|l| l.strip_prefix("handshake: scratch directory kept: "))
            .map(PathBuf::from)
            .collect()
    }

    pub fn assert_stderr_has(&self, needle: &str) {
        assert!(self.stderr.contains(needle), "stderr lacks {needle:?}\n{}", self.all());
    }

    pub fn assert_stdout_has(&self, needle: &str) {
        assert!(self.stdout.contains(needle), "stdout lacks {needle:?}\n{}", self.all());
    }
}

/// One line of the stubs' invocation log.
#[derive(Clone, Debug)]
pub struct Call {
    /// `run`, `run-end`, `export` or `datagen`.
    pub kind: String,
    pub role: String,
    pub fx: String,
    pub dir: String,
    /// `run`: the state of the base, egress and DLQ before the run; `run-end`: after; `export`: which base files existed.
    pub state: String,
    /// The path the stub was invoked by.
    pub exe: String,
    pub args: Vec<String>,
}

impl Call {
    pub fn value(&self, flag: &str) -> Option<&str> {
        self.args.iter().position(|a| a == flag).and_then(|i| self.args.get(i + 1)).map(String::as_str)
    }

    pub fn has(&self, flag: &str) -> bool {
        self.args.iter().any(|a| a == flag)
    }

    pub fn path(&self, flag: &str) -> PathBuf {
        PathBuf::from(self.value(flag).unwrap_or_else(|| panic!("{flag} missing in {:?}", self.args)))
    }
}

/// A sandbox for one test: `repo/` is the repository layout the script is copied into, `tmp/` its `TMPDIR`.
pub struct Env {
    pub root: PathBuf,
    pub repo: PathBuf,
    pub tmp: PathBuf,
    pub scn: PathBuf,
    pub bin: PathBuf,
    pub log: PathBuf,
    vars: Vec<(String, Option<String>)>,
}

pub fn real_script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("verify_handshake.sh")
}

fn write_exec(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

impl Env {
    /// A sandbox with the healthy scenario for G1, G2 and G3, the golden digests of its `ref-full` runs, and the
    /// four stub executables named by the `NC_*_BIN` variables.
    pub fn new(name: &str) -> Env {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("hs-{name}"));
        let _ = fs::remove_dir_all(&root);
        let env = Env {
            repo: root.join("repo"),
            tmp: root.join("tmp"),
            scn: root.join("scenario"),
            bin: root.join("bin"),
            log: root.join("stub.log"),
            vars: Vec::new(),
            root,
        };
        for d in [&env.tmp, &env.scn, &env.bin, &env.repo.join("museum/handshake")] {
            fs::create_dir_all(d).unwrap();
        }
        fs::copy(real_script(), env.repo.join("museum/handshake/verify_handshake.sh")).unwrap();
        for role in ["nc-rust", "nc-go", "nc-elixir"] {
            write_exec(&env.bin.join(role), STUB_RUNTIME);
        }
        write_exec(&env.bin.join("nc-datagen"), STUB_DATAGEN);
        for (i, fx) in FIXTURES.iter().enumerate() {
            let runs = healthy(i);
            for (dir, run) in &runs {
                env.put(fx, dir, "export", &run.export);
                env.put(fx, dir, "egress", &run.egress);
                env.put(fx, dir, "dlq", &run.dlq);
                env.put(fx, dir, "stderr", run.stderr.as_bytes());
            }
            let full = &runs.iter().find(|(d, _)| *d == "ref-full").unwrap().1;
            env.set_golden(fx, "export", &sha256(&full.export));
            env.set_golden(fx, "egress", &sha256(&full.egress));
            env.set_golden(fx, "dlq", &sha256(&full.dlq));
        }
        let mut env = env;
        let path = |p: PathBuf| p.to_str().unwrap().to_string();
        let defaults = [
            ("TMPDIR", path(env.tmp.clone())),
            ("NC_RUST_BIN", path(env.bin.join("nc-rust"))),
            ("NC_GO_BIN", path(env.bin.join("nc-go"))),
            ("NC_ELIXIR_BIN", path(env.bin.join("nc-elixir"))),
            ("NC_DATAGEN_BIN", path(env.bin.join("nc-datagen"))),
            ("CARGO", "/nonexistent/cargo".to_string()),
            ("STUB_SCENARIO", path(env.scn.clone())),
            ("STUB_LOG", path(env.log.clone())),
            ("STUB_BIN_DIR", path(env.bin.clone())),
            ("NC_HANDSHAKE_TIMEOUT_S", "30".to_string()),
        ];
        for (k, v) in defaults {
            env.set_var(k, &v);
        }
        env.unset_var("NC_BUILD_DIR");
        env
    }

    pub fn script(&self) -> PathBuf {
        self.repo.join("museum/handshake/verify_handshake.sh")
    }

    pub fn set_var(&mut self, key: &str, value: &str) {
        self.vars.retain(|(k, _)| k != key);
        self.vars.push((key.to_string(), Some(value.to_string())));
    }

    pub fn unset_var(&mut self, key: &str) {
        self.vars.retain(|(k, _)| k != key);
        self.vars.push((key.to_string(), None));
    }

    /// Puts `dir` first on the script's `PATH`.
    pub fn prepend_path(&mut self, dir: &Path) {
        let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap_or_default());
        self.set_var("PATH", &path);
    }

    /// An executable named `name` in the sandbox's `bin/`.
    pub fn stub_script(&self, name: &str, body: &str) -> PathBuf {
        let p = self.bin.join(name);
        write_exec(&p, body);
        p
    }

    pub fn scenario_file(&self, fx: &str, dir: &str, file: &str) -> PathBuf {
        self.scn.join(fx).join(dir).join(file)
    }

    pub fn put(&self, fx: &str, dir: &str, file: &str, bytes: impl AsRef<[u8]>) {
        let p = self.scenario_file(fx, dir, file);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }

    pub fn get(&self, fx: &str, dir: &str, file: &str) -> Vec<u8> {
        fs::read(self.scenario_file(fx, dir, file)).unwrap()
    }

    /// Replaces byte `offset` of a scenario file with its complement.
    pub fn flip(&self, fx: &str, dir: &str, file: &str, offset: usize) {
        let mut b = self.get(fx, dir, file);
        b[offset] ^= 0xFF;
        self.put(fx, dir, file, b);
    }

    /// A file directly in the scenario directory (the datagen stub's switches).
    pub fn put_root(&self, name: &str, bytes: impl AsRef<[u8]>) {
        fs::write(self.scn.join(name), bytes).unwrap();
    }

    pub fn flag(&self, fx: &str, dir: &str, name: &str) {
        self.put(fx, dir, name, "");
    }

    pub fn set_exit(&self, fx: &str, dir: &str, code: i32) {
        self.put(fx, dir, "exit", format!("{code}\n"));
    }

    pub fn set_stop_line(&self, fx: &str, dir: &str, line: &str) {
        self.put(fx, dir, "stderr", format!("{line}\n"));
    }

    pub fn golden_path(&self, fx: &str, artifact: &str) -> PathBuf {
        let d = self.repo.join("libraries/conformance/fixtures").join(fx);
        fs::create_dir_all(&d).unwrap();
        d.join(format!("{artifact}.sha256"))
    }

    pub fn set_golden(&self, fx: &str, artifact: &str, digest: &str) {
        fs::write(self.golden_path(fx, artifact), format!("{digest}\n")).unwrap();
    }

    /// A command that runs the script with the sandbox's environment.
    pub fn command(&self) -> Command {
        let mut c = Command::new(self.script());
        c.current_dir(&self.root);
        for (k, v) in &self.vars {
            match v {
                Some(v) => c.env(k, v),
                None => c.env_remove(k),
            };
        }
        c
    }

    /// Runs the script with the sandbox's environment.
    pub fn run(&self) -> Outcome {
        let o: Output = self.command().output().unwrap();
        Outcome {
            code: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        }
    }

    /// Everything the stubs logged, in order.
    pub fn calls(&self) -> Vec<Call> {
        let text = fs::read_to_string(&self.log).unwrap_or_default();
        text.lines()
            .map(|l| {
                let f: Vec<&str> = l.split(US).collect();
                if f[0] == "datagen" {
                    Call { kind: "datagen".into(), role: "nc-datagen".into(), fx: f.get(2).unwrap_or(&"").to_string(), dir: String::new(), state: String::new(), exe: String::new(), args: f[1..].iter().map(|s| s.to_string()).collect() }
                } else {
                    Call {
                        kind: f[0].into(),
                        role: f[1].into(),
                        fx: f[2].into(),
                        dir: f[3].into(),
                        state: f[4].into(),
                        exe: f.get(5).unwrap_or(&"").to_string(),
                        args: f[6.min(f.len())..].iter().map(|s| s.to_string()).collect(),
                    }
                }
            })
            .collect()
    }

    /// The `run` invocations, in order.
    pub fn runs(&self) -> Vec<Call> {
        self.calls().into_iter().filter(|c| c.kind == "run").collect()
    }

    pub fn exports(&self) -> Vec<Call> {
        self.calls().into_iter().filter(|c| c.kind == "export").collect()
    }

    /// `fx/dir` of every `run` and `export` call, in order, e.g. `["g1/ref-e1", "export g1/ref-e1", ...]`.
    pub fn trace(&self) -> Vec<String> {
        self.calls()
            .iter()
            .filter(|c| c.kind == "run" || c.kind == "export")
            .map(|c| if c.kind == "export" { format!("export {}/{}", c.fx, c.dir) } else { format!("{}/{}", c.fx, c.dir) })
            .collect()
    }

    /// Entries left in the sandbox's `TMPDIR`.
    pub fn leftovers(&self) -> Vec<PathBuf> {
        fs::read_dir(&self.tmp).map(|d| d.map(|e| e.unwrap().path()).collect()).unwrap_or_default()
    }
}

/// A passing test removes its sandbox; a failing one leaves it for inspection.
impl Drop for Env {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
}

/// The full trace of a passing handshake over the given fixtures.
pub fn passing_trace(fixtures: &[&str]) -> Vec<String> {
    let mut t = Vec::new();
    for fx in fixtures {
        for r in ["ref-e1", "ref-e2", "ref-full"] {
            t.push(format!("{fx}/{r}"));
            t.push(format!("export {fx}/{r}"));
        }
        for l in ["leg1", "leg2", "leg3"] {
            t.push(format!("{fx}/{l}"));
            t.push(format!("export {fx}/{l}"));
        }
    }
    t
}

/// The scratch directory a `run` call used: the parent of its savepoint base.
pub fn scratch_of(c: &Call) -> PathBuf {
    c.path("--savepoint").parent().unwrap().to_path_buf()
}

const STUB_CARGO: &str = r#"#!/usr/bin/env bash
# Stand-in for cargo: records its arguments and "builds" the stub nc-rust or nc-datagen into --target-dir.
printf '%s\n' "$*" >>"${STUB_CARGO_LOG:?}"
args=("$@")
manifest='' target=''
for ((i = 0; i < ${#args[@]}; i++)); do
    case ${args[i]} in
        --manifest-path) manifest=${args[i + 1]} ;;
        --target-dir) target=${args[i + 1]} ;;
    esac
done
case $manifest in
    *nc-rust*) which=nc-rust ;;
    *datagen*) which=nc-datagen ;;
    *) echo "stub cargo: unexpected manifest '$manifest'" >&2; exit 2 ;;
esac
if [ "${STUB_CARGO_FAIL:-}" = "$which" ] || [ "${STUB_CARGO_FAIL:-}" = all ]; then
    echo "error: stub cargo failing on request ($which)" >&2
    exit 101
fi
mkdir -p "$target/release"
cp "${STUB_BIN_DIR:?}/$which" "$target/release/$which"
"#;

const STUB_GO: &str = r#"#!/usr/bin/env bash
# Stand-in for go: `go version` and `go build -o OUT ./cmd/nc-go`.
printf '%s (cwd %s)\n' "$*" "$PWD" >>"${STUB_GO_LOG:?}"
case ${1:-} in
    version) [ -n "${STUB_GO_BROKEN:-}" ] && exit 1; echo "go version stub"; exit 0 ;;
    build)
        [ -n "${STUB_GO_FAIL_BUILD:-}" ] && { echo "go: stub build failure" >&2; exit 1; }
        out=''
        while [ $# -gt 0 ]; do [ "$1" = -o ] && out=$2; shift; done
        cp "${STUB_BIN_DIR:?}/nc-go" "$out"
        exit 0 ;;
esac
exit 2
"#;

const STUB_ELIXIR: &str = r#"#!/usr/bin/env bash
printf 'elixir %s\n' "$*" >>"${STUB_ELIXIR_LOG:?}"
[ -n "${STUB_ELIXIR_BROKEN:-}" ] && exit 1
echo "Elixir stub"
"#;

const STUB_MIX: &str = r#"#!/usr/bin/env bash
# Stand-in for mix: `mix escript.build` writes ./nc-elixir, as the project's mix.exs configures.
printf 'mix %s (cwd %s)\n' "$*" "$PWD" >>"${STUB_ELIXIR_LOG:?}"
case ${1:-} in
    escript.build) cp "${STUB_BIN_DIR:?}/nc-elixir" ./nc-elixir; exit 0 ;;
esac
exit 2
"#;

const STUB_TIMEOUT: &str = r#"#!/usr/bin/env bash
# Records the duration it is given, then behaves as /usr/bin/timeout.
for a in "$@"; do
    case $a in -*) ;; *) echo "$a" >>"${STUB_TIMEOUT_LOG:?}"; break ;; esac
done
exec /usr/bin/timeout "$@"
"#;

impl Env {
    /// Makes the script build `nc-rust` and `nc-datagen` with a stub `cargo` instead of using prebuilt executables.
    pub fn use_stub_cargo(&mut self) -> PathBuf {
        for manifest in ["libraries/runtimes/nc-rust/Cargo.toml", "libraries/conformance/datagen/Cargo.toml"] {
            let p = self.repo.join(manifest);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "[package]\n").unwrap();
        }
        let cargo = self.stub_script("cargo", STUB_CARGO);
        let log = self.root.join("cargo.log");
        self.set_var("CARGO", cargo.to_str().unwrap());
        self.set_var("STUB_CARGO_LOG", log.to_str().unwrap());
        self.unset_var("NC_RUST_BIN");
        self.unset_var("NC_DATAGEN_BIN");
        log
    }

    /// Creates `libraries/runtimes/nc-go/` and puts a stub `go` first on `PATH`.
    pub fn use_stub_go(&mut self) -> PathBuf {
        let dir = self.repo.join("libraries/runtimes/nc-go/cmd/nc-go");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.go"), "package main\n").unwrap();
        let tools = self.root.join("tools");
        fs::create_dir_all(&tools).unwrap();
        write_exec(&tools.join("go"), STUB_GO);
        let log = self.root.join("go.log");
        self.set_var("STUB_GO_LOG", log.to_str().unwrap());
        self.prepend_path(&tools);
        self.unset_var("NC_GO_BIN");
        log
    }

    /// Creates `libraries/runtimes/nc-elixir/` and puts stub `elixir` and `mix` first on `PATH`.
    pub fn use_stub_elixir(&mut self) -> PathBuf {
        let dir = self.repo.join("libraries/runtimes/nc-elixir");
        fs::create_dir_all(dir.join("lib")).unwrap();
        fs::write(dir.join("mix.exs"), "defmodule Stub.MixProject do\nend\n").unwrap();
        let tools = self.root.join("tools");
        fs::create_dir_all(&tools).unwrap();
        write_exec(&tools.join("elixir"), STUB_ELIXIR);
        write_exec(&tools.join("mix"), STUB_MIX);
        let log = self.root.join("elixir.log");
        self.set_var("STUB_ELIXIR_LOG", log.to_str().unwrap());
        self.prepend_path(&tools);
        self.unset_var("NC_ELIXIR_BIN");
        log
    }

    /// Puts a `timeout` that records its duration argument first on `PATH`.
    pub fn use_recording_timeout(&mut self) -> PathBuf {
        let tools = self.root.join("tools-timeout");
        fs::create_dir_all(&tools).unwrap();
        write_exec(&tools.join("timeout"), STUB_TIMEOUT);
        let log = self.root.join("timeout.log");
        self.set_var("STUB_TIMEOUT_LOG", log.to_str().unwrap());
        self.prepend_path(&tools);
        log
    }
}

/// Runs the repository's real script (not a sandbox copy) with `TMPDIR` set to `tmp`.
pub fn run_real_script(tmp: &Path, vars: &[(&str, &str)], unset: &[&str]) -> Outcome {
    let mut c = Command::new(real_script());
    c.current_dir(tmp);
    for k in unset {
        c.env_remove(k);
    }
    c.env("TMPDIR", tmp);
    for (k, v) in vars {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    Outcome {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

/// Every file and directory under `root`, sorted, as paths relative to it.
pub fn tree_listing(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            out.push(p.strip_prefix(root).unwrap().display().to_string());
            if p.is_dir() {
                walk(&p, root, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}
