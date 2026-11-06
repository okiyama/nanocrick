//! Compiles the Tier-1 C reference operators (`conformance/operators/fraud_ops.c` and
//! `tally_ops.c`) and links them statically for `nc-rust --operator-impl c-ffi` (NC-CORE-RT-042).
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ops = root.join("conformance/operators");
    let srcs = [ops.join("fraud_ops.c"), ops.join("tally_ops.c")];
    let abi = root.join("crates/nanocrick-abi/include");
    for src in &srcs {
        println!("cargo:rerun-if-changed={}", src.display());
    }
    println!("cargo:rerun-if-changed={}", abi.join("nanocrick_abi.h").display());
    cc::Build::new().files(&srcs).include(&abi).std("c11").warnings(true).warnings_into_errors(true).compile("nc_fraud_ops");
}
