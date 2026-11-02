//! One source tree for native and wasm32 (NC-ZOO-ABI-006).
use std::process::Command;

const SIM_SOURCES: [&str; 5] = ["consts.rs", "encode.rs", "gen.rs", "rules.rs", "sim.rs"];

// @spec NC-ZOO-ABI-006
#[test]
fn simulation_sources_contain_no_cfg_gated_code() {
    for f in SIM_SOURCES {
        let text = std::fs::read_to_string(format!("{}/src/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            assert!(!code.contains("cfg(") && !code.contains("cfg_attr(") && !code.contains("target_arch"), "src/{f}:{}: {line}", n + 1);
        }
    }
}

// @spec NC-ZOO-ABI-006, NC-LIB-STATE-050
#[test]
fn the_library_builds_for_wasm32_with_nc_core_default_features_off() {
    let target_dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("nc-zoo-wasm-check");
    let o = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["check", "--locked", "--lib", "--no-default-features", "--target", "wasm32-unknown-unknown"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("CARGO_TARGET_DIR", target_dir)
        .output()
        .unwrap();
    assert!(o.status.success(), "wasm32 build (needs `rustup target add wasm32-unknown-unknown`):\n{}", String::from_utf8_lossy(&o.stderr));
}

// The simulation reads and writes no floating-point value (NC-ZOO-SIM-001): no token of the shared sources names a
// floating-point type. Comments are skipped.
// @spec NC-ZOO-SIM-001
#[test]
fn simulation_sources_name_no_floating_point_type() {
    for f in SIM_SOURCES {
        let text = std::fs::read_to_string(format!("{}/src/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            let float = code.split(|c: char| !c.is_alphanumeric() && c != '_').any(|tok| tok == "f32" || tok == "f64");
            assert!(!float, "src/{f}:{}: {line}", n + 1);
        }
    }
}
