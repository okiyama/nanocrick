use nc_core::savepoint::*;
use nc_core::state::StateTable;
use std::os::unix::fs::FileExt;
const N: u64 = 1024;
fn life(base: &std::path::Path, k: u64) {
    let t = StateTable::new(N);
    let (mut s, r) = Store::open(base, &Expect { slot_count: N, profile_id: 1 }, &t).unwrap();
    let from = r.map_or(0, |r| r.header.epoch_id);
    for e in from + 1..=from + k {
        t.write_slot(0, &[e as u8; 64]);
        let st = s.commit(&t, &CommitHeader { epoch_id: e, ingress_record_offset: e, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: e, slab_write_offset: 0 }).unwrap();
        println!("epoch {e}: {:?} created {}", st.target, st.created);
    }
}
#[test]
fn reader() {
    let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("zz-reader");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let base = d.join("sp");
    life(&base, 2);
    let f = std::fs::File::open(d.join("sp.a")).unwrap();
    let see = |what: &str| {
        let mut b = vec![0; f.metadata().unwrap().len() as usize];
        f.read_exact_at(&mut b, 0).unwrap();
        println!("{what}: held descriptor epoch {:?}, by path epoch {:?}", validate_bytes(&b).map(|h| h.epoch_id), verify(&d.join("sp.a")).map(|h| h.epoch_id));
    };
    see("before the restart");
    life(&base, 5);
    see("after a restart and 5 commits");
}
