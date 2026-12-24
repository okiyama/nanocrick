// lane: proof-evidence
//! Kills from outside, mutants, the evidence files and the tiers (`proof-design.md` §5.7, §11.2, §12, §15).

#[path = "proof-evidence/evidence.rs"]
mod evidence;
#[path = "proof-evidence/external.rs"]
mod external;
#[path = "proof-evidence/mutants.rs"]
mod mutants;
#[path = "proof-evidence/tiers.rs"]
mod tiers;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// An empty directory of one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-evidence-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The workspace this test was built from.
fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn shell(dir: &Path, script: &str) -> Output {
    let out = Command::new("sh").arg("-c").arg(script).current_dir(dir).output().unwrap();
    assert!(out.status.success(), "{script}: {}", String::from_utf8_lossy(&out.stderr));
    out
}

/// Puts an executable shell script at `path`. A child process copies it into place: a file this process
/// had open for writing could still be open in a child that another test is just starting, and then it
/// cannot be executed.
fn executable(path: &Path, script: &str) {
    let plain = path.with_extension("txt");
    write(&plain, &format!("#!/bin/sh\n{script}"));
    shell(path.parent().unwrap(), &format!("cp '{0}' '{1}' && chmod +x '{1}'", plain.display(), path.display()));
}

/// A workspace of one source file with two entries in its mutant list, under Git, and a `cargo` in `bin/`
/// that logs its arguments and what the source file holds to `cargo.log` and then runs `script`.
struct Small {
    root: PathBuf,
    bin: PathBuf,
}

const SMALL_LIST: &str = "\
mutant M-ONE
covers card.edge
file src/a.rs
test nc-gym-card lib guards_one
find
|let one = 1;
replace
|let one = 2;

mutant M-TWO
covers card.issuer
file src/a.rs
test nc-gym-card lib guards_two
find
|let two = 2;
replace
|let two = 3;
";
const SMALL_SOURCE: &str = "let one = 1;\nlet two = 2;\n";

impl Small {
    fn new(name: &str, script: &str) -> Small {
        let root = scratch(name).join("workspace");
        write(&root.join("Cargo.toml"), "[workspace]\n");
        write(&root.join("src/a.rs"), SMALL_SOURCE);
        write(&root.join(nc_gym_card::proof::mutants::LIST), SMALL_LIST);
        write(&root.join(nc_gym_card::proof::evidence::BREAKS), "# Breaks\n\n## Surviving mutants\n\n- M-TWO: no test reads it.\n");
        write(&root.join(".gitignore"), "target/\n");
        commit(&root);
        let bin = root.parent().unwrap().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let log = root.parent().unwrap().join("cargo.log");
        executable(&bin.join("cargo"), &format!("echo \"$*\" >> '{}'\n{script}", log.display()));
        Small { root, bin }
    }
    /// `card-year` with these arguments in the workspace, the scripted `cargo` first on the path.
    fn card_year(&self, args: &[&str]) -> Output {
        let path = format!("{}:{}", self.bin.display(), std::env::var("PATH").unwrap());
        Command::new(env!("CARGO_BIN_EXE_card-year")).args(args).current_dir(&self.root).env("PATH", path).env_remove("CARGO").output().unwrap()
    }
    fn log(&self) -> String {
        std::fs::read_to_string(self.root.parent().unwrap().join("cargo.log")).unwrap_or_default()
    }
}

/// Makes `dir` a repository, if it is none, and commits everything in it.
fn commit(dir: &Path) {
    shell(dir, "git init -q . && git add -A && git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false commit -q -m state");
}

/// What the scripted `cargo` says when one test ran and passed.
const ONE_PASSED: &str = "echo 'running 1 test'; echo 'test x ... ok'; echo; echo 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out'\n";
