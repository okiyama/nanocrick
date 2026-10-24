//! Compiles the Tier-1 C reference fraud operators (`libraries/conformance/operators/fraud_ops.c`)
//! and links them statically for `nc-rust --operator-impl c-ffi` (NC-LIB-RT-042).
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let src = root.join("conformance/operators/fraud_ops.c");
    let abi = root.join("abi");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-changed={}", abi.join("nanocrick_abi.h").display());
    cc::Build::new().file(&src).include(&abi).std("c11").warnings(true).warnings_into_errors(true).compile("nc_fraud_ops");
}
