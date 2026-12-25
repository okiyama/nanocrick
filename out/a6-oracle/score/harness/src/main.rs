//! score INGRESS OUT A START_DAY DAYS N I R RUN_TAG FIRST REPEAT
//! Drives the Rust oracle over INGRESS. OUT gets, per record, 4 bytes (egress, checkpoint, dead-letter
//! reason, operator index + 1 or 0), and after every accepted CHECKPOINT and at the end the whole table.
use nc_gym_card_oracle::{Model, Params};
use std::io::Write;
fn main() {
    let v: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| v[i].parse::<u32>().unwrap();
    let p = Params {
        accounts: n(2), start_day: n(3), days: n(4), approvals: n(5), issuers: n(6), rules_version: n(7),
        run_tag: v[8].parse().unwrap(), late_fee_first: n(9), late_fee_repeat: n(10),
    };
    let mut m = match Model::new(&p) {
        Ok(m) => m,
        Err(e) => { eprintln!("refused: {e}"); std::process::exit(64) }
    };
    let data = std::fs::read(&v[0]).unwrap();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&v[1]).unwrap());
    for r in data.chunks_exact(128) {
        let o = m.push(r.try_into().unwrap());
        let (reason, op) = o.dead_letter.map_or((0, 0), |d| (d.reason as u8, d.op_index.wrapping_add(1).wrapping_add((d.op_index == 0xFF) as u8 * 0xFF)));
        out.write_all(&[o.egress as u8, o.checkpoint as u8, reason, op]).unwrap();
        if o.checkpoint { out.write_all(&m.slots()).unwrap(); }
    }
    out.write_all(&m.slots()).unwrap();
}
