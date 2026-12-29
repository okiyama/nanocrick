// Inspector's check on a real file system: commits `k` epochs after whatever `Store::open` restores.
use nc_core::savepoint::*;
use nc_core::state::StateTable;
use std::path::Path;
const N: u64 = 16384;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (base, k): (&Path, u64) = (Path::new(&a[1]), a[2].parse().unwrap());
    let t = StateTable::new(N);
    let (mut s, r) = match Store::open(base, &Expect { slot_count: N, profile_id: 1 }, &t) {
        Ok(x) => x,
        Err(e) => { println!("open: {} {}", e.code, e.detail); std::process::exit(2) }
    };
    let from = r.map(|r| r.header.epoch_id).unwrap_or(0);
    println!("restored epoch {:?}", r.map(|r| (r.which, r.header.epoch_id)));
    for e in from + 1..=from + k {
        for d in 0..64u32 { t.write_slot(d * 200, &[e as u8; 64]); }
        let h = CommitHeader { epoch_id: e, ingress_record_offset: e, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: e, slab_write_offset: 0 };
        match s.commit(&t, &h) {
            Ok(st) => println!("commit {e}: ok {st:?}"),
            Err(er) => { println!("commit {e}: {} {}", er.code, er.detail); std::process::exit(1) }
        }
    }
}
