//! Checks that compile `nanocrick_abi.h` with the system C/C++ compilers.
use std::path::{Path, PathBuf};
use std::process::Command;

fn abi_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("include").canonicalize().unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-abi-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs `compiler args.. file`, returning (success, stderr).
fn compile(compiler: &str, args: &[&str], src_name: &str, src: &str) -> (bool, String) {
    let d = scratch(src_name);
    let f = d.join(src_name);
    std::fs::write(&f, src).unwrap();
    let out = Command::new(compiler)
        .args(args)
        .arg(format!("-I{}", abi_dir().display()))
        .arg(&f)
        .arg("-o")
        .arg(d.join("a.out"))
        .output()
        .unwrap_or_else(|e| panic!("{compiler}: {e}"));
    (out.status.success(), String::from_utf8_lossy(&out.stderr).into_owned())
}

// @spec NC-CORE-ABI-007
#[test]
fn header_fails_to_compile_for_big_endian_targets() {
    let src = "#include \"nanocrick_abi.h\"\nint main(void){return 0;}\n";
    let (ok, _) = compile("cc", &["-fsyntax-only", "-U__BYTE_ORDER__", "-D__BYTE_ORDER__=__ORDER_BIG_ENDIAN__"], "be.c", src);
    assert!(!ok, "a big-endian target must not compile the header");
}

// @spec NC-CORE-ABI-008
#[test]
fn header_compiles_without_diagnostics_as_c11_and_cxx17() {
    let src = "#include \"nanocrick_abi.h\"\nint main(void){return 0;}\n";
    let (ok, err) = compile("cc", &["-std=c11", "-Wall", "-Wextra", "-Wpadded", "-fsyntax-only"], "c11.c", src);
    assert!(ok && err.is_empty(), "C11 diagnostics:\n{err}");
    let (ok, err) = compile("c++", &["-std=c++17", "-Wall", "-Wextra", "-Wpadded", "-fsyntax-only"], "cxx17.cpp", src);
    assert!(ok && err.is_empty(), "C++17 diagnostics:\n{err}");
}

// @spec NC-CORE-ABI-050
#[test]
fn tier1_exports_match_header_signatures_in_plain_and_prefixed_form() {
    let src = r#"#include "nanocrick_abi.h"
static const nc_op_info_t INFO = { NC_ABI_VERSION, NC_LAYOUT_FRAUD_AUTH, 0, NC_PROFILE_ACCOUNT, 0xFFull, 0, 1u, "fraud.spend", {0} };
uint32_t nc_op_abi_version(void) { return NC_ABI_VERSION; }
const nc_op_info_t* nc_op_info(void) { return &INFO; }
uint8_t nc_op_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot) { (void)ctx; (void)rec; (void)slot; return NC_VERDICT_PASS; }
uint32_t nc_op_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs, nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) { (void)ctx; (void)recs; (void)slots; (void)verdicts; return n; }
uint32_t nc_op_fraud_spend_abi_version(void) { return NC_ABI_VERSION; }
const nc_op_info_t* nc_op_fraud_spend_info(void) { return &INFO; }
uint8_t nc_op_fraud_spend_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot) { return nc_op_apply(ctx, rec, slot); }
uint32_t nc_op_fraud_spend_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs, nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n) { return nc_op_apply_batch(ctx, recs, slots, verdicts, n); }
int main(void) { return (int)nc_op_abi_version() - 1; }
"#;
    let (ok, err) = compile("cc", &["-std=c11", "-Wall", "-Wextra", "-Werror"], "op.c", src);
    assert!(ok, "Tier-1 export signatures must match nanocrick_abi.h:\n{err}");
}

/// Builds a C program printing `<record> <field> <offset> <size>` for every `fields.txt` row,
/// following the grammar of conformance-design §2.
fn c_dumper_source(fields: &str) -> String {
    let mut body = String::new();
    for line in fields.lines().filter(|l| !l.trim().is_empty()) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        let (rec, field, ty, expr) = (cols[0], cols[1], cols[2], cols[3]);
        let (off, size) = if expr == "@SIZE" {
            ("0".to_string(), format!("sizeof({ty})"))
        } else if let Some((member, rest)) = expr.split_once("+offsetof(") {
            let (inner_ty, inner_f) = rest.trim_end_matches(')').split_once(',').unwrap();
            (
                format!("offsetof({ty},{member})+offsetof({inner_ty},{inner_f})"),
                format!("sizeof((({inner_ty}*)0)->{inner_f})"),
            )
        } else if let Some((member, range)) = expr.split_once('+') {
            let (n, w) = range.split_once(':').unwrap();
            (format!("offsetof({ty},{member})+{n}"), w.to_string())
        } else {
            (format!("offsetof({ty},{expr})"), format!("sizeof((({ty}*)0)->{expr})"))
        };
        body.push_str(&format!("printf(\"{rec} {field} %zu %zu\\n\",(size_t)({off}),(size_t)({size}));\n"));
    }
    format!("#include <stdio.h>\n#include <stddef.h>\n#include \"nanocrick_abi.h\"\nint main(void){{\n{body}return 0;}}\n")
}

// @spec NC-CORE-ABI-009, NC-CORE-ABI-010
#[test]
fn rust_layout_listing_matches_c_header_for_every_fields_txt_row() {
    let fields = std::fs::read_to_string(abi_dir().join("../../../conformance/layout/fields.txt")).unwrap();
    let d = scratch("dumper");
    let src = d.join("dump.c");
    std::fs::write(&src, c_dumper_source(&fields)).unwrap();
    let exe = d.join("dump");
    let st = Command::new("cc")
        .args(["-std=c11", "-o"])
        .arg(&exe)
        .arg(format!("-I{}", abi_dir().display()))
        .arg(&src)
        .status()
        .unwrap();
    assert!(st.success(), "C layout dumper must compile");
    let out = Command::new(&exe).output().unwrap();
    let mut c_rows: Vec<String> = String::from_utf8(out.stdout).unwrap().lines().map(str::to_owned).collect();
    let mut rust_rows: Vec<String> =
        nc_abi::layout_listing().iter().map(|(r, f, o, s)| format!("{r} {f} {o} {s}")).collect();
    assert_eq!(c_rows.len(), fields.lines().filter(|l| !l.trim().is_empty()).count());
    c_rows.sort();
    rust_rows.sort();
    assert_eq!(rust_rows, c_rows);
}
