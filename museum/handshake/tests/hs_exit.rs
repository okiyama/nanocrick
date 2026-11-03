//! NC-MUSEUM-HS-050..060: the verdict, the exit codes, timeouts, the build directory and the scratch directories.
mod common;
use common::*;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const DIRS: [&str; 6] = ["ref-e1", "ref-e2", "ref-full", "leg1", "leg2", "leg3"];

/// The trace of a G1 handshake up to and including the start of `dir` (a run that then fails is not exported).
fn g1_trace_through(dir: &str) -> Vec<String> {
    let full = passing_trace(&["g1"]);
    let i = full.iter().position(|t| *t == format!("g1/{dir}")).unwrap();
    full[..=i].to_vec()
}

// @spec NC-MUSEUM-HS-050
#[test]
fn exit_0_when_every_comparison_and_check_passes_for_g1_g2_and_g3() {
    let env = Env::new("hs050");
    let o = env.run();
    o.assert_code(0);
    assert!(o.stdout.trim_end().ends_with("handshake: PASS (G1 G2 G3)"), "{}", o.all());
    assert_eq!(o.stderr, "", "a passing handshake prints nothing on stderr");
}

// @spec NC-MUSEUM-HS-051
#[test]
fn a_digest_golden_stop_line_records_in_or_savepoint_existence_failure_exits_1() {
    type Edit = Box<dyn Fn(&Env)>;
    let cases: Vec<(&str, Edit)> = vec![
        ("digest-comparison", Box::new(|e| e.flip("g1", "leg2", "egress", 0))),
        ("golden-digest-check", Box::new(|e| e.set_golden("g1", "export", &"0".repeat(64)))),
        ("stop-line-check", Box::new(|e| e.set_stop_line("g1", "leg1", stop_line("end_of_input", 2500, 20, 3, 1, 1, 1).trim_end()))),
        ("records-in-check", Box::new(|e| e.set_stop_line("g1", "leg3", stop_line("end_of_stream", 10001, 40, 6, 3, 2, 4).trim_end()))),
        ("savepoint-existence-check", Box::new(|e| e.flag("g1", "leg1", "export-delete-base"))),
    ];
    for (name, edit) in cases {
        let env = Env::new(&format!("hs051-{name}"));
        edit(&env);
        let o = env.run();
        assert_eq!(o.code, 1, "{name}\n{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-052
#[test]
fn a_failing_nc_rust_build_exits_2_before_any_run() {
    let mut env = Env::new("hs052-rust");
    env.use_stub_cargo();
    env.set_var("STUB_CARGO_FAIL", "nc-rust");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL build: build failed: nc-rust (cargo exited with status 101; see ");
    o.assert_stderr_has("error: stub cargo failing on request (nc-rust)");
    assert!(env.calls().is_empty(), "no run starts after a failed build");
}

// @spec NC-MUSEUM-HS-052
#[test]
fn a_failing_nc_datagen_build_exits_2_before_any_run() {
    let mut env = Env::new("hs052-datagen");
    env.use_stub_cargo();
    env.set_var("STUB_CARGO_FAIL", "nc-datagen");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL build: build failed: nc-datagen (cargo exited with status 101; see ");
    assert!(env.calls().is_empty());
}

// @spec NC-MUSEUM-HS-052
#[test]
fn an_nc_rust_variable_naming_no_executable_exits_2_before_any_run() {
    let mut env = Env::new("hs052-var");
    env.set_var("NC_RUST_BIN", "/nonexistent/nc-rust");
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has("handshake: FAIL build: runtime missing: nc-rust (NC_RUST_BIN=/nonexistent/nc-rust is not an executable file)");
    assert!(env.calls().is_empty());
}

// @spec NC-MUSEUM-HS-053
#[test]
fn a_reference_run_or_relay_leg_exiting_non_zero_exits_3_and_starts_no_further_run() {
    for dir in DIRS {
        let env = Env::new(&format!("hs053-{dir}"));
        env.set_exit("g1", dir, 70);
        let o = env.run();
        o.assert_code(3);
        o.assert_stderr_has(&format!("handshake: FAIL fixture=G1 run={dir}: exited with status 70"));
        assert_eq!(env.trace(), g1_trace_through(dir), "{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-054
#[test]
fn a_failing_savepoint_export_exits_4_and_starts_no_further_run() {
    for dir in DIRS {
        let env = Env::new(&format!("hs054-{dir}"));
        env.put("g1", dir, "export-exit", "65\n");
        let o = env.run();
        o.assert_code(4);
        o.assert_stderr_has(&format!("handshake: FAIL fixture=G1 run={dir}: savepoint export exited with status 65"));
        let mut want = g1_trace_through(dir);
        want.push(format!("export g1/{dir}"));
        assert_eq!(env.trace(), want, "{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-055
#[test]
fn a_run_or_leg_exceeding_the_timeout_is_terminated_and_exits_5() {
    for dir in ["ref-e2", "leg2"] {
        let mut env = Env::new(&format!("hs055-{dir}"));
        env.set_var("NC_HANDSHAKE_TIMEOUT_S", "3");
        env.flag("g1", dir, "hang");
        let t = Instant::now();
        let o = env.run();
        o.assert_code(5);
        assert!(t.elapsed() < Duration::from_secs(20), "the stub hangs for 120 s; the script must terminate it");
        o.assert_stderr_has(&format!("handshake: FAIL fixture=G1 run={dir}: timed out after 3 s"));
        assert_eq!(env.trace(), g1_trace_through(dir), "{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-055
#[test]
fn a_run_that_ignores_the_termination_signal_is_killed_and_still_exits_5() {
    let mut env = Env::new("hs055-kill");
    env.set_var("NC_HANDSHAKE_TIMEOUT_S", "3");
    env.flag("g1", "leg1", "hang-ignoring-term");
    let t = Instant::now();
    let o = env.run();
    o.assert_code(5);
    assert!(t.elapsed() < Duration::from_secs(30), "killed 5 s after the termination signal");
    o.assert_stderr_has("handshake: FAIL fixture=G1 run=leg1: timed out after 3 s");
}

// @spec NC-MUSEUM-HS-053, NC-MUSEUM-HS-055
#[test]
fn a_run_killed_by_another_process_is_a_run_that_exited_non_zero_with_exit_3_not_a_timeout() {
    for dir in ["ref-e1", "leg2"] {
        let env = Env::new(&format!("hs053-killed-{dir}"));
        env.flag("g1", dir, "killed");
        let o = env.run();
        o.assert_code(3);
        o.assert_stderr_has(&format!("handshake: FAIL fixture=G1 run={dir}: exited with status 137"));
        assert!(!o.stderr.contains("timed out"), "{}", o.all());
        assert_eq!(env.trace(), g1_trace_through(dir), "{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-055
#[test]
fn a_run_that_outlives_the_timeout_exits_5_on_timeouts_own_report_whether_term_or_kill_ended_it() {
    for (flag, signal) in [("hang", "TERM"), ("hang-ignoring-term", "KILL")] {
        let mut env = Env::new(&format!("hs055-report-{flag}"));
        env.set_var("NC_HANDSHAKE_TIMEOUT_S", "2");
        env.flag("g1", "ref-e1", flag);
        let o = env.run();
        o.assert_code(5);
        o.assert_stderr_has("handshake: FAIL fixture=G1 run=ref-e1: timed out after 2 s");
        let run_dir = scratch_of(&env.runs()[0]);
        let report = fs::read_to_string(run_dir.join("ref-e1.timeout")).unwrap_or_default();
        assert!(report.contains(signal), "timeout's report names {signal}: {report:?}\n{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-055
#[test]
fn a_savepoint_export_exceeding_the_timeout_is_a_failed_export_with_exit_4() {
    let mut env = Env::new("hs055-export");
    env.set_var("NC_HANDSHAKE_TIMEOUT_S", "3");
    env.flag("g1", "ref-e1", "hang-export");
    let o = env.run();
    o.assert_code(4);
    o.assert_stderr_has("handshake: FAIL fixture=G1 run=ref-e1: savepoint export timed out after 3 s");
}

// @spec NC-MUSEUM-HS-056
#[test]
fn the_per_run_timeout_is_300_seconds_unless_nc_handshake_timeout_s_sets_another() {
    let mut env = Env::new("hs056");
    let log = env.use_recording_timeout();
    env.unset_var("NC_HANDSHAKE_TIMEOUT_S");
    env.run().assert_code(0);
    let seconds: Vec<String> = fs::read_to_string(&log).unwrap().lines().map(String::from).collect();
    assert_eq!(seconds.len(), 36, "18 runs and 18 exports run under the timeout");
    assert!(seconds.iter().all(|s| s == "300"), "{seconds:?}");

    fs::remove_file(&log).unwrap();
    env.set_var("NC_HANDSHAKE_TIMEOUT_S", "7");
    env.run().assert_code(0);
    let seconds: Vec<String> = fs::read_to_string(&log).unwrap().lines().map(String::from).collect();
    assert_eq!(seconds.len(), 36);
    assert!(seconds.iter().all(|s| s == "7"), "{seconds:?}");
}

// @spec NC-MUSEUM-HS-056
#[test]
fn a_timeout_that_is_not_a_positive_number_exits_2_before_any_run() {
    for bad in ["abc", "0", "-5", "1x", "1e3"] {
        let mut env = Env::new("hs056-bad");
        env.set_var("NC_HANDSHAKE_TIMEOUT_S", bad);
        let o = env.run();
        assert_eq!(o.code, 2, "{bad:?}\n{}", o.all());
        assert!(o.stderr.contains(&format!("handshake: FAIL build: NC_HANDSHAKE_TIMEOUT_S={bad} is not a positive whole number of seconds")), "{}", o.all());
        assert!(env.calls().is_empty());
    }
}

// @spec NC-MUSEUM-HS-056
#[test]
fn a_timeout_with_a_fractional_part_exits_2_before_any_run() {
    for bad in ["0.5", "1.5", "2.0"] {
        let mut env = Env::new("hs056-fraction");
        env.set_var("NC_HANDSHAKE_TIMEOUT_S", bad);
        let o = env.run();
        assert_eq!(o.code, 2, "{bad:?}\n{}", o.all());
        o.assert_stderr_has(&format!("handshake: FAIL build: NC_HANDSHAKE_TIMEOUT_S={bad} is not a positive whole number of seconds"));
        assert!(env.calls().is_empty());
    }
}

// @spec NC-MUSEUM-HS-057
#[test]
fn after_a_failure_no_further_run_starts_and_no_later_fixture_is_touched() {
    let env = Env::new("hs057");
    env.flip("g1", "leg2", "dlq", 0);
    let o = env.run();
    o.assert_code(1);
    assert_eq!(env.trace().last().map(String::as_str), Some("export g1/leg2"), "{}", o.all());
    assert!(env.calls().iter().all(|c| c.fx != "g2" && c.fx != "g3"));
    let streams: Vec<String> = env.calls().iter().filter(|c| c.kind == "datagen").map(|c| c.fx.clone()).collect();
    assert_eq!(streams, ["g1"], "the streams of later fixtures are not even written");
}

// @spec NC-MUSEUM-HS-058
#[test]
fn build_outputs_go_to_a_new_directory_outside_the_source_tree_by_default() {
    let mut env = Env::new("hs058-default");
    let cargo_log = env.use_stub_cargo();
    let before = tree_listing(&env.repo);
    let o = env.run();
    o.assert_code(0);
    let log = fs::read_to_string(cargo_log).unwrap();
    let builds: Vec<&str> = log.lines().collect();
    assert_eq!(builds.len(), 2, "{log}");
    let manifest = |m: &str| format!("--manifest-path {}/{m}", env.repo.display());
    assert!(builds[0].starts_with("build --release -p nc-cli ") && builds[0].contains(&manifest("libraries/runtimes/nc-rust/Cargo.toml")), "{log}");
    assert!(builds[1].starts_with("build --release ") && builds[1].contains(&manifest("libraries/conformance/datagen/Cargo.toml")), "{log}");
    let targets: BTreeSet<PathBuf> = builds.iter().map(|b| PathBuf::from(b.split("--target-dir ").nth(1).unwrap().split(' ').next().unwrap())).collect();
    assert_eq!(targets.len(), 1, "one build directory: {log}");
    let target = targets.into_iter().next().unwrap();
    assert!(target.starts_with(&env.tmp), "{} is a new directory under TMPDIR", target.display());
    assert!(!target.starts_with(&env.repo));
    for c in env.runs().iter().filter(|c| c.role == "nc-rust") {
        assert_eq!(PathBuf::from(&c.exe), target.join("release/nc-rust"), "runs use the built nc-rust");
    }
    assert_eq!(tree_listing(&env.repo), before, "the source tree is unchanged");
    assert!(env.leftovers().is_empty(), "a default build directory is removed on success: {:?}", env.leftovers());
}

// @spec NC-MUSEUM-HS-058
#[test]
fn nc_build_dir_names_the_build_directory_and_is_never_deleted() {
    let mut env = Env::new("hs058-named");
    let cargo_log = env.use_stub_cargo();
    let build = env.root.join("my-build");
    env.set_var("NC_BUILD_DIR", build.to_str().unwrap());
    env.run().assert_code(0);
    for l in fs::read_to_string(cargo_log).unwrap().lines() {
        assert!(l.ends_with(&format!("--target-dir {}", build.display())), "{l}");
    }
    assert!(build.join("release/nc-rust").is_file() && build.join("release/nc-datagen").is_file());
}

// @spec NC-MUSEUM-HS-058
#[test]
fn a_relative_nc_build_dir_is_resolved_against_the_current_directory() {
    let mut env = Env::new("hs058-relative");
    let cargo_log = env.use_stub_cargo();
    env.set_var("NC_BUILD_DIR", "relative-build");
    env.run().assert_code(0);
    for l in fs::read_to_string(cargo_log).unwrap().lines() {
        assert!(l.ends_with(&format!("--target-dir {}", env.root.join("relative-build").display())), "{l}");
    }
}

// @spec NC-MUSEUM-HS-058
#[test]
fn a_build_directory_inside_the_repository_is_refused_with_exit_2() {
    let mut env = Env::new("hs058-inside");
    env.use_stub_cargo();
    let inside = env.repo.join("libraries/runtimes/nc-rust/target");
    env.set_var("NC_BUILD_DIR", inside.to_str().unwrap());
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has(&format!("handshake: FAIL build: build directory {} is inside the repository", inside.display()));
    assert!(env.calls().is_empty());
    assert!(!inside.exists(), "nothing is written inside the source tree");
}

// @spec NC-MUSEUM-HS-059
#[test]
fn a_failure_keeps_every_scratch_directory_and_prints_its_path() {
    let env = Env::new("hs059");
    env.flip("g1", "leg3", "egress", 0);
    let o = env.run();
    o.assert_code(1);
    let kept: BTreeSet<PathBuf> = o.kept_dirs().into_iter().collect();
    assert!(kept.iter().all(|d| d.is_dir()), "{kept:?}");
    let in_tmp: BTreeSet<PathBuf> = env.leftovers().into_iter().collect();
    assert_eq!(kept, in_tmp, "every directory the script created is reported, and only those");
    for c in env.runs() {
        assert!(kept.contains(&scratch_of(&c)), "{}/{} ran in a kept directory", c.fx, c.dir);
    }
    assert_eq!(kept.len(), 5, "the fixture stream, three reference runs and the relay of G1");
    assert!(kept.iter().all(|d| d.file_name().unwrap().to_str().unwrap().starts_with("nc-handshake.g1.")), "{kept:?}");
}

// @spec NC-MUSEUM-HS-059
#[test]
fn every_non_zero_exit_keeps_the_scratch_directories_created_so_far() {
    for (name, dirs) in [("hs059-ref", 2), ("hs059-timeout", 4)] {
        let mut env = Env::new(name);
        if name == "hs059-ref" {
            env.set_exit("g1", "ref-e1", 70);
        } else {
            env.set_var("NC_HANDSHAKE_TIMEOUT_S", "3");
            env.flag("g1", "ref-full", "hang");
        }
        let o = env.run();
        assert_ne!(o.code, 0);
        assert_eq!(o.kept_dirs().len(), dirs, "{name}\n{}", o.all());
        assert_eq!(env.leftovers().len(), dirs);
    }
}

// @spec NC-MUSEUM-HS-060
#[test]
fn exit_0_deletes_every_scratch_directory() {
    let env = Env::new("hs060");
    let o = env.run();
    o.assert_code(0);
    assert!(env.leftovers().is_empty(), "left behind: {:?}", env.leftovers());
    assert!(!o.stderr.contains("scratch directory kept"));
    for c in env.runs() {
        assert!(!scratch_of(&c).exists(), "{} still exists", scratch_of(&c).display());
    }
}

// Not an HS requirement of its own: an interrupt is a non-zero exit, so NC-MUSEUM-HS-059 applies to it too.
// @spec NC-MUSEUM-HS-059
#[test]
fn an_interrupt_ends_the_run_in_flight_at_once_and_keeps_the_scratch_directories() {
    let env = Env::new("hs059-signal");
    env.flag("g1", "ref-e1", "hang");
    let child = env
        .command()
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let t = Instant::now();
    while env.runs().is_empty() {
        assert!(t.elapsed() < Duration::from_secs(20), "the first run never started");
        std::thread::sleep(Duration::from_millis(50));
    }
    let signalled = Instant::now();
    assert!(std::process::Command::new("sh").args(["-c", &format!("kill -TERM {}", child.id())]).status().unwrap().success());
    let out = child.wait_with_output().unwrap();
    assert!(signalled.elapsed() < Duration::from_secs(15), "the script must not wait for the 120 s run");
    assert_eq!(out.status.code(), Some(143), "{}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.matches("scratch directory kept: ").count(), 2, "the G1 stream and the ref-e1 run\n{stderr}");
    assert_eq!(env.leftovers().len(), 2);
}

// @spec NC-MUSEUM-HS-058
#[test]
fn a_build_directory_inside_the_repository_is_refused_even_when_nothing_has_to_be_built() {
    let mut env = Env::new("hs058-inside-prebuilt");
    let inside = env.repo.join("build");
    env.set_var("NC_BUILD_DIR", inside.to_str().unwrap());
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has(&format!("handshake: FAIL build: build directory {} is inside the repository", inside.display()));
    assert!(env.calls().is_empty());
}

// @spec NC-MUSEUM-HS-058
#[test]
fn a_build_directory_that_reaches_into_the_repository_through_dot_dot_is_refused_with_exit_2() {
    let mut env = Env::new("hs058-dotdot");
    env.use_stub_cargo();
    let before = tree_listing(&env.repo);
    // tmp/x does not exist, so only a full resolution sees that tmp/x/../../repo/y is repo/y.
    let sneaky = format!("{}/x/../../repo/y", env.tmp.display());
    env.set_var("NC_BUILD_DIR", &sneaky);
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has(&format!("handshake: FAIL build: build directory {} is inside the repository", env.repo.join("y").display()));
    assert!(env.calls().is_empty());
    assert_eq!(tree_listing(&env.repo), before, "nothing is written inside the source tree");
    assert!(!env.tmp.join("x").exists());
}

// @spec NC-MUSEUM-HS-058
#[test]
fn a_default_build_directory_is_refused_before_it_is_created_when_tmpdir_is_inside_the_repository() {
    let mut env = Env::new("hs058-tmpdir-inside");
    env.use_stub_cargo();
    let inside = env.repo.join("scratch");
    fs::create_dir_all(&inside).unwrap();
    env.set_var("TMPDIR", inside.to_str().unwrap());
    let before = tree_listing(&env.repo);
    let o = env.run();
    o.assert_code(2);
    o.assert_stderr_has(&format!(
        "handshake: FAIL build: default build directory under TMPDIR={} would be inside the repository ({})",
        inside.display(),
        inside.display()
    ));
    assert!(env.calls().is_empty());
    assert_eq!(tree_listing(&env.repo), before, "nothing is created inside the repository");
    assert!(!o.stderr.contains("scratch directory kept"), "{}", o.all());
}

// No EARS line of its own yet: the lock keeps the build directory of NC-MUSEUM-HS-058 to one run at a time.
// @spec NC-MUSEUM-HS-058
#[test]
fn a_second_run_against_a_build_directory_in_use_exits_2_and_the_lock_ends_with_the_first_run() {
    let mut env = Env::new("hs058-lock");
    let cargo_log = env.use_stub_cargo();
    let build = env.root.join("shared-build");
    env.set_var("NC_BUILD_DIR", build.to_str().unwrap());
    env.flag("g1", "ref-e1", "hang");
    let first = env
        .command()
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let t = Instant::now();
    while env.runs().is_empty() && t.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(50));
    }
    let started = !env.runs().is_empty();
    let second = if started { Some(env.run()) } else { None };
    let _ = std::process::Command::new("sh").args(["-c", &format!("kill -TERM {}", first.id())]).status();
    let first_out = first.wait_with_output().unwrap();
    assert!(started, "the first run never started\n{}", String::from_utf8_lossy(&first_out.stderr));
    let second = second.unwrap();
    second.assert_code(2);
    second.assert_stderr_has(&format!(
        "handshake: FAIL build: build directory {} is in use by another handshake run (lock {}/nc-handshake.lock)\n",
        build.display(),
        build.display()
    ));
    assert_eq!(env.runs().len(), 1, "the second run starts no run");
    assert_eq!(fs::read_to_string(&cargo_log).unwrap().lines().count(), 2, "the second run builds nothing");
    // The lock ends with the first run: a third run against the same directory passes.
    fs::remove_file(env.scenario_file("g1", "ref-e1", "hang")).unwrap();
    env.run().assert_code(0);
}
