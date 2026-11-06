//! The reference fraud rules name the operators, not their chain indices (conformance-design §3.2):
//! an operator inserted between `fraud.velocity` and `fraud.geo` moves `fraud.geo` to index 3 and
//! changes no egress, DLQ or savepoint byte, in the native and the Tier-1 C operators.
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::{Algebra, FileSink, FileSource, OpInfo, Operator, Pipeline, SlotRef, Verdict, PASS};
use std::path::{Path, PathBuf};

/// A test operator that owns nothing and passes every record.
struct Pad;
impl Operator for Pad {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "test.pad",
            abi_version: NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: 0,
            owned_scratch_bytes: 0,
            algebra: Algebra { associative: true, commutative: true, sticky_only: true },
        }
    }
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, _slot: SlotRef<'_>) -> Verdict {
        PASS
    }
}

/// The run's egress bytes, DLQ bytes and savepoint export bytes.
fn run(dir: &Path, input: &Path, ops: Vec<Box<dyn Operator>>, partition: &[usize]) -> [Vec<u8>; 3] {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let p = |f: &str| dir.join(f);
    Pipeline::builder()
        .source(FileSource::open(input).unwrap())
        .sink(FileSink::open(&p("egress.bin")).unwrap())
        .dlq(FileSink::open(&p("dlq.bin")).unwrap())
        .savepoint(p("sp"))
        .operators(ops)
        .partition(partition)
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(3000)
        .batch_size(7)
        .ring_capacity(2)
        .build()
        .unwrap()
        .run()
        .unwrap();
    nc_core::savepoint::export(&p("sp"), &p("export.bin")).unwrap();
    ["egress.bin", "dlq.bin", "export.bin"].map(|f| std::fs::read(p(f)).unwrap())
}

fn chain(names: &[&str], c_ffi: bool) -> Vec<Box<dyn Operator>> {
    names.iter().map(|n| if *n == "test.pad" { Box::new(Pad) as Box<dyn Operator> } else { nc_cli::operator_by_name(n, c_ffi).unwrap() }).collect()
}

fn scratch(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-conformance-chain-index-{name}"))
}

// @spec NC-DST-CONF-003, NC-DST-CONF-004, NC-DST-CONF-005, NC-DST-CONF-006, NC-DST-CONF-007, NC-DST-CONF-008
#[test]
fn fraud_geo_at_index_3_gives_the_bytes_of_the_three_operator_chain() {
    let root = scratch("root");
    std::fs::create_dir_all(&root).unwrap();
    // G3 holds an index-0 REJECT (i = 7800) and every DLQ reason; G1 holds late records and alerts.
    for (g, recs) in [("g1", nc_datagen::g1()), ("g3", nc_datagen::g3())] {
        let input = root.join(format!("{g}.bin"));
        nc_datagen::write_file(&input, &recs).unwrap();
        for c_ffi in [false, true] {
            let base = run(&scratch(&format!("{g}-{c_ffi}-base")), &input, chain(&["fraud.spend", "fraud.velocity", "fraud.geo"], c_ffi), &[3]);
            assert!(!base[0].is_empty() && !base[1].is_empty(), "{g}: the fixture alerts and dead-letters");
            for partition in [&[4][..], &[3, 1], &[2, 2], &[1, 1, 1, 1]] {
                let padded = chain(&["fraud.spend", "fraud.velocity", "test.pad", "fraud.geo"], c_ffi);
                let got = run(&scratch(&format!("{g}-{c_ffi}-{partition:?}")), &input, padded, partition);
                for (k, what) in ["egress", "dlq", "export"].iter().enumerate() {
                    assert!(got[k] == base[k], "{g} c_ffi={c_ffi} partition {partition:?}: {what} differs with fraud.geo at index 3");
                }
            }
        }
    }
}
