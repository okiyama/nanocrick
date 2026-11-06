//! `nc-datagen emit g1|g2|g3 --out FILE` writes a golden fixture's ingress stream, the same bytes the
//! conformance matrix feeds the runtimes (museum-design.md, Inputs).
use nc_abi::{bytemuck, WireRecord};
use nc_datagen::{g1, g2, g3};
use std::path::PathBuf;
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_nc-datagen");

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-datagen-emit-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn emit(args: &[&str]) -> Output {
    Command::new(EXE).args(args).output().unwrap()
}

fn bytes(recs: &[WireRecord]) -> Vec<u8> {
    bytemuck::cast_slice::<WireRecord, u8>(recs).to_vec()
}

// @spec NC-DST-CONF-020
#[test]
fn emit_writes_the_bytes_of_each_golden_fixture() {
    let dir = scratch("golden");
    for (name, recs) in [("g1", g1()), ("g2", g2()), ("g3", g3())] {
        let out = dir.join(format!("{name}.bin"));
        let o = emit(&["emit", name, "--out", out.to_str().unwrap()]);
        assert_eq!(o.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&o.stderr));
        let got = std::fs::read(&out).unwrap();
        assert_eq!(got.len(), 10_001 * 128, "{name} is 10,001 records");
        assert!(got == bytes(&recs), "{name}: bytes differ from the generator's stream");
        assert_eq!(got[10_000 * 128 + 22], 0xFE, "{name}: END_OF_STREAM is the last record");
    }
}

// @spec NC-DST-CONF-020
#[test]
fn emit_rejects_an_unknown_fixture_with_the_usage_exit_code() {
    let out = scratch("unknown").join("x.bin");
    let o = emit(&["emit", "g4", "--out", out.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(64), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(!out.exists(), "nothing is written for an unknown fixture");
}

// @spec NC-DST-CONF-020
#[test]
fn emit_requires_the_out_flag_and_a_known_subcommand() {
    for args in [&["emit", "g1"][..], &["emit", "g1", "--out"], &["gen", "g1", "--out", "x.bin"], &[]] {
        let o = emit(args);
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
    }
}

// @spec NC-DST-CONF-020
#[test]
fn emit_into_a_missing_directory_reports_an_io_error() {
    let out = scratch("io").join("no-such-dir/g1.bin");
    let o = emit(&["emit", "g1", "--out", out.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(74), "{}", String::from_utf8_lossy(&o.stderr));
}
