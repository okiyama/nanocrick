//! How the harness resolves its runtimes (the `NC_*_BIN` variables and the fallback builds) and its other
//! preconditions: the build-failure class of NC-MUSEUM-HS-052.
mod common;
use common::*;
use std::fs;
use std::path::PathBuf;

fn reference_half() -> Vec<String> {
    ["g1/ref-e1", "export g1/ref-e1", "g1/ref-e2", "export g1/ref-e2", "g1/ref-full", "export g1/ref-full"].map(String::from).to_vec()
}

// @spec NC-MUSEUM-HS-052
#[test]
fn unavailable_relay_runtimes_end_the_run_with_exit_2_after_the_reference_half_and_the_golden_check() {
    let mut env = Env::new("rt-missing");
    env.unset_var("NC_GO_BIN");
    env.unset_var("NC_ELIXIR_BIN");
    let o = env.run();
    o.assert_code(2);
    assert_eq!(env.trace(), reference_half(), "{}", o.all());
    o.assert_stdout_has("handshake: G1 golden ok");
    let reasons: Vec<&str> = o.stderr.lines().filter(|l| l.contains("runtime missing")).collect();
    assert_eq!(
        reasons,
        ["handshake: FAIL build: runtime missing: nc-elixir (set NC_ELIXIR_BIN to its executable); runtime missing: nc-go (set NC_GO_BIN to its executable)"],
        "{}",
        o.all()
    );
    assert_eq!(o.kept_dirs().len(), 4, "the G1 stream and the three reference runs are kept as evidence");
}

// @spec NC-MUSEUM-HS-052
#[test]
fn only_the_unavailable_relay_runtime_is_named() {
    let mut env = Env::new("rt-missing-go");
    env.unset_var("NC_GO_BIN");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL build: runtime missing: nc-go (set NC_GO_BIN to its executable)\n");
    assert!(!o.stderr.contains("nc-elixir"), "{}", o.all());
    assert_eq!(env.trace(), reference_half());
}

// @spec NC-MUSEUM-HS-052
#[test]
fn a_variable_naming_a_file_that_is_not_executable_makes_the_relay_runtime_unavailable() {
    let mut env = Env::new("rt-not-executable");
    let plain = env.root.join("plain-file");
    fs::write(&plain, "not a program\n").unwrap();
    env.set_var("NC_GO_BIN", plain.to_str().unwrap());
    env.set_var("NC_ELIXIR_BIN", "/nonexistent/nc-elixir");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has(&format!(
        "handshake: FAIL build: runtime missing: nc-elixir (NC_ELIXIR_BIN=/nonexistent/nc-elixir is not an executable file); runtime missing: nc-go (NC_GO_BIN={} is not an executable file)\n",
        plain.display()
    ));
}

// @spec NC-MUSEUM-HS-052
#[test]
fn nc_go_is_built_from_its_source_directory_when_its_variable_is_unset() {
    let mut env = Env::new("rt-build-go");
    let go_log = env.use_stub_go();
    let build = env.root.join("build");
    env.set_var("NC_BUILD_DIR", build.to_str().unwrap());
    let before = tree_listing(&env.repo);
    let o = env.run();
    o.assert_code(0);
    let log = fs::read_to_string(go_log).unwrap();
    let src = env.repo.join("libraries/runtimes/nc-go");
    assert!(log.contains("version (cwd"), "the toolchain is checked with `go version`\n{log}");
    assert!(log.contains(&format!("build -o {}/nc-go ./cmd/nc-go (cwd {})", build.display(), src.display())), "{log}");
    for c in env.runs().iter().filter(|c| c.role == "nc-go") {
        assert_eq!(PathBuf::from(&c.exe), build.join("nc-go"));
    }
    assert_eq!(tree_listing(&env.repo), before, "the source tree is unchanged");
}

// @spec NC-MUSEUM-HS-052
#[test]
fn nc_elixir_is_built_in_a_copy_of_its_project_inside_the_build_directory() {
    let mut env = Env::new("rt-build-elixir");
    let log = env.use_stub_elixir();
    let build = env.root.join("build");
    env.set_var("NC_BUILD_DIR", build.to_str().unwrap());
    let before = tree_listing(&env.repo);
    let o = env.run();
    o.assert_code(0);
    let text = fs::read_to_string(log).unwrap();
    let copy = build.join("nc-elixir-src");
    assert!(text.contains("elixir --version"), "the toolchain is checked with `elixir --version`\n{text}");
    assert!(text.contains(&format!("mix escript.build (cwd {})", copy.display())), "{text}");
    assert!(copy.join("mix.exs").is_file(), "the project was copied");
    for c in env.runs().iter().filter(|c| c.role == "nc-elixir") {
        assert_eq!(PathBuf::from(&c.exe), copy.join("nc-elixir"));
    }
    assert_eq!(tree_listing(&env.repo), before, "mix wrote its escript outside the source tree");
}

// @spec NC-MUSEUM-HS-052
#[test]
fn a_missing_go_toolchain_is_reported_by_name_after_the_reference_half() {
    let mut env = Env::new("rt-no-go-toolchain");
    env.use_stub_go();
    env.set_var("STUB_GO_BROKEN", "1");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL build: toolchain missing: go\n");
    assert_eq!(env.trace(), reference_half());
}

// @spec NC-MUSEUM-HS-052
#[test]
fn a_missing_elixir_toolchain_is_reported_by_name() {
    let mut env = Env::new("rt-no-elixir-toolchain");
    env.use_stub_elixir();
    env.set_var("STUB_ELIXIR_BROKEN", "1");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL build: toolchain missing: elixir\n");
}

// @spec NC-MUSEUM-HS-052
#[test]
fn a_failing_go_build_is_a_build_failure_naming_the_runtime() {
    let mut env = Env::new("rt-go-build-fails");
    env.use_stub_go();
    env.set_var("STUB_GO_FAIL_BUILD", "1");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL build: build failed: nc-go (go exited with status 1; see ");
    o.assert_stderr_has("go: stub build failure");
    assert_eq!(env.trace(), reference_half());
}

// @spec NC-MUSEUM-HS-001
#[test]
fn a_fixture_stream_that_cannot_be_written_exits_2_before_any_run() {
    let env = Env::new("rt-datagen-fails");
    env.put_root("datagen-fail-g1", "");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL fixture=G1 stream: nc-datagen emit g1 failed with status 1");
    assert!(env.runs().is_empty());
}

// @spec NC-MUSEUM-HS-001
#[test]
fn a_later_fixtures_stream_is_written_only_when_that_fixture_is_reached() {
    let env = Env::new("rt-datagen-g2-fails");
    env.put_root("datagen-fail-g2", "");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL fixture=G2 stream: nc-datagen emit g2 failed with status 1");
    assert_eq!(env.trace(), passing_trace(&["g1"]), "G1 completed before G2's stream was needed");
}

// @spec NC-MUSEUM-HS-034
#[test]
fn a_fixture_stream_without_end_of_stream_exits_2_because_the_leg_3_cursor_is_unknown() {
    let env = Env::new("rt-no-eos");
    env.put_root("datagen-noeos-g1", "");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL fixture=G1 stream: no END_OF_STREAM record (status 0xFE) in ");
    assert!(env.runs().is_empty());
}

// Not an HS requirement: the script is configured by environment variables only (README), so an argument is refused.
#[test]
fn an_argument_is_a_usage_error_with_exit_2() {
    let env = Env::new("rt-args");
    let o = std::process::Command::new(env.script()).arg("--bogus").current_dir(&env.root).output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("usage: verify_handshake.sh"));
}

// Not an HS requirement: a runtime executable may be named by a path relative to the current directory.
#[test]
fn a_relative_runtime_path_is_resolved_against_the_current_directory() {
    let mut env = Env::new("rt-relative");
    env.set_var("NC_RUST_BIN", "bin/nc-rust");
    env.set_var("NC_GO_BIN", "bin/nc-go");
    let o = env.run();
    o.assert_code(0);
    for c in env.runs().iter().filter(|c| c.role == "nc-rust" || c.role == "nc-go") {
        assert_eq!(PathBuf::from(&c.exe), env.root.join("bin").join(&c.role), "{}/{}", c.fx, c.dir);
    }
}

// Not an HS requirement: --help prints the usage line and succeeds.
#[test]
fn help_prints_the_usage_line_and_exits_0() {
    let env = Env::new("rt-help");
    let o = std::process::Command::new(env.script()).arg("--help").current_dir(&env.root).output().unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&o.stdout).contains("usage: verify_handshake.sh"));
}
