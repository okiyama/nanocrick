//! Feeds the streams of a file to `nc-gym-card-oracle` through its public interface alone and writes what
//! it answers: after every record the outcome, the CRC, every slot that changed and every last statement.
//! usage: oracle_runner IN OUT.  Formats: README beside this file.
use nc_gym_card_oracle::{record_crc, Model, Params};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let input = std::fs::read(&args[1]).unwrap();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&args[2]).unwrap());
    let mut at = 0;
    let mut take = |n: usize| {
        at += n;
        &input[at - n..at]
    };
    let total = u32::from_le_bytes(take(4).try_into().unwrap());
    for _ in 0..total {
        let mut u = || u32::from_le_bytes(take(4).try_into().unwrap());
        let (id, accounts, start_day, days, approvals, issuers, rules_version) = (u(), u(), u(), u(), u(), u(), u());
        let (late_fee_first, late_fee_repeat, records, low, high) = (u(), u(), u(), u(), u());
        let hold_days = u();
        let run_tag = u64::from(low) | u64::from(high) << 32;
        let params = Params { accounts, start_day, days, approvals, issuers, rules_version, run_tag, late_fee_first, late_fee_repeat, hold_days };
        out.write_all(&id.to_le_bytes()).unwrap();
        let mut model = match Model::new(&params) {
            Ok(m) => m,
            Err(text) => {
                out.write_all(&[0]).unwrap();
                out.write_all(&(text.len() as u32).to_le_bytes()).unwrap();
                out.write_all(text.as_bytes()).unwrap();
                take(128 * records as usize);
                continue;
            }
        };
        out.write_all(&[1]).unwrap();
        out.write_all(&(model.slot_count() as u32).to_le_bytes()).unwrap();
        let mut before = vec![0u8; model.slot_count() as usize * 64];
        assert_eq!(before, model.slots());
        for _ in 0..records {
            let record: &[u8; 128] = take(128).try_into().unwrap();
            let o = model.push(record);
            let d = o.dead_letter;
            out.write_all(&[u8::from(o.egress) | u8::from(d.is_some()) << 1 | u8::from(o.checkpoint) << 2]).unwrap();
            out.write_all(&[d.map_or(0, |d| d.op_index)]).unwrap();
            out.write_all(&d.map_or(0, |d| d.reason).to_le_bytes()).unwrap();
            out.write_all(&record_crc(record).to_le_bytes()).unwrap();
            let last: Vec<_> = (0..=accounts).map(|a| model.last_statement(a)).collect();
            let after = model.slots();
            let changed: Vec<usize> = (0..after.len() / 64).filter(|s| before[s * 64..s * 64 + 64] != after[s * 64..s * 64 + 64]).collect();
            out.write_all(&(changed.len() as u32).to_le_bytes()).unwrap();
            for s in changed {
                out.write_all(&(s as u32).to_le_bytes()).unwrap();
                out.write_all(&after[s * 64..s * 64 + 64]).unwrap();
            }
            before = after;
            for s in last {
                let s = s.map_or([0; 7], |s| {
                    let b = s.new_balance as u64;
                    [1, s.cycle, s.closing_day, s.due_day, s.minimum_due, b as u32, (b >> 32) as u32]
                });
                for v in s {
                    out.write_all(&v.to_le_bytes()).unwrap();
                }
            }
        }
    }
    out.flush().unwrap();
}
