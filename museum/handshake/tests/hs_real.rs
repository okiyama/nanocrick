//! The two tests that run the real `nc-rust` and `nc-datagen` (built by the script itself) instead of stubs.
//! They report themselves skipped when `nc-rust` does not build on the host.
mod common;
use common::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Mutex;

/// The two tests share one build directory, so they run one at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// `NC_BUILD_DIR` when the caller sets it (to reuse an existing target directory), else a persistent directory
/// outside the repository.
fn build_dir() -> String {
    std::env::var("NC_BUILD_DIR").unwrap_or_else(|_| std::env::temp_dir().join("nc-handshake-tests-build").display().to_string())
}

fn sandbox(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("hs-real-{name}"));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("tmp")).unwrap();
    fs::create_dir_all(d.join("bin")).unwrap();
    d
}

fn skipped(o: &Outcome) -> bool {
    let build_failed = o.stderr.contains("build failed: nc-rust") || o.stderr.contains("build failed: nc-datagen");
    if build_failed {
        eprintln!("SKIPPED: nc-rust does not build on this host\n{}", o.all());
    }
    build_failed
}

// @spec NC-MUSEUM-HS-015, NC-MUSEUM-HS-052
#[test]
fn the_real_reference_half_on_g1_matches_the_committed_goldens_then_unavailable_relay_runtimes_end_the_run_with_exit_2() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let sb = sandbox("reference");
    let o = run_real_script(
        &sb.join("tmp"),
        &[("NC_BUILD_DIR", &build_dir()), ("NC_GO_BIN", "/nonexistent/nc-go"), ("NC_ELIXIR_BIN", "/nonexistent/nc-elixir")],
        &["NC_RUST_BIN", "NC_DATAGEN_BIN", "NC_HANDSHAKE_TIMEOUT_S", "CARGO_TARGET_DIR"],
    );
    if skipped(&o) {
        return;
    }
    println!("{}", o.all());
    o.assert_code(2);
    for step in ["G1 ref-e1 ok", "G1 ref-e2 ok", "G1 ref-full ok", "G1 golden ok"] {
        o.assert_stdout_has(&format!("handshake: {step}"));
    }
    assert!(!o.stdout.contains("leg1"), "no relay leg starts\n{}", o.all());
    o.assert_stderr_has(
        "handshake: FAIL build: runtime missing: nc-elixir (NC_ELIXIR_BIN=/nonexistent/nc-elixir is not an executable file); runtime missing: nc-go (NC_GO_BIN=/nonexistent/nc-go is not an executable file)\n",
    );
    for d in o.kept_dirs() {
        let _ = fs::remove_dir_all(d);
    }
}

// @spec NC-MUSEUM-HS-050, NC-MUSEUM-HS-034
#[test]
fn the_relay_logic_passes_over_g1_g2_g3_with_real_nc_rust_standing_in_for_nc_go_and_nc_elixir() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let sb = sandbox("relay");
    let build = build_dir();
    // Like the real nc-go and nc-elixir, a stand-in rejects --operator-impl with exit 64; it runs nc-rust's native operators.
    let standin = r#"#!/usr/bin/env bash
for a in "$@"; do
    if [ "$a" = --operator-impl ]; then
        echo '{"code":"NC-E-USAGE","records_in":0,"records_out":0,"records_dlq":0,"records_dropped":0,"records_control":0,"epochs_committed":0,"last_epoch":0,"stop":"error","elapsed_ns":1}' >&2
        exit 64
    fi
done
exec "$NC_BUILD_DIR/release/nc-rust" "$@"
"#;
    let mut vars: Vec<(&str, String)> = vec![("NC_BUILD_DIR", build)];
    for (var, name) in [("NC_GO_BIN", "nc-go"), ("NC_ELIXIR_BIN", "nc-elixir")] {
        let p = sb.join("bin").join(name);
        fs::write(&p, standin).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        vars.push((var, p.display().to_string()));
    }
    let pairs: Vec<(&str, &str)> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let o = run_real_script(&sb.join("tmp"), &pairs, &["NC_RUST_BIN", "NC_DATAGEN_BIN", "NC_HANDSHAKE_TIMEOUT_S", "CARGO_TARGET_DIR"]);
    if skipped(&o) {
        return;
    }
    println!("{}", o.all());
    o.assert_code(0);
    o.assert_stdout_has("handshake: PASS (G1 G2 G3)");
    for fx in ["G1", "G2", "G3"] {
        for step in ["ref-e1 ok", "ref-e2 ok", "ref-full ok", "golden ok", "leg1 ok", "leg2 ok", "leg3 ok"] {
            o.assert_stdout_has(&format!("handshake: {fx} {step}"));
        }
    }
    assert!(fs::read_dir(sb.join("tmp")).unwrap().next().is_none(), "a passing handshake deletes its scratch directories");
}
