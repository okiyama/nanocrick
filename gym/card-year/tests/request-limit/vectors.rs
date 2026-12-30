// lane: limit
//! The streams of `gym/card-year/third-model/mid-year-rule/vectors.json`, which a model written from the rules alone made,
//! with what that model leaves of them.

use crate::host::{the_engine_agrees, Fate, Host};
use crate::invariants::Watched;
use nanocrick::WireRecord;
use nc_gym_card::wire::record::{from_bytes, to_bytes};
use nc_gym_card::wire::{RunConstants, RunParams};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// The JSON of the file: objects, arrays, strings without escapes, and whole numbers.
#[derive(Clone, Debug)]
enum Json {
    Number(i128),
    Text(String),
    List(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    fn parse(text: &str) -> Json {
        let mut rest = text;
        let value = Json::value(&mut rest);
        assert!(rest.trim().is_empty(), "text behind the value");
        value
    }
    fn take(rest: &mut &str, c: char) -> bool {
        *rest = rest.trim_start();
        let found = rest.starts_with(c);
        if found {
            *rest = &rest[1..];
        }
        found
    }
    fn text(rest: &mut &str) -> String {
        assert!(Json::take(rest, '"'), "a string at {:.40}", rest);
        let (text, behind) = rest.split_once('"').expect("the end of a string");
        assert!(!text.contains('\\'), "an escape in {text:?}");
        *rest = behind;
        text.to_string()
    }
    fn value(rest: &mut &str) -> Json {
        *rest = rest.trim_start();
        if rest.starts_with('"') {
            return Json::Text(Json::text(rest));
        }
        if Json::take(rest, '[') {
            let mut list = Vec::new();
            while !Json::take(rest, ']') {
                assert!(list.is_empty() || Json::take(rest, ','), "a comma at {:.40}", rest);
                list.push(Json::value(rest));
            }
            return Json::List(list);
        }
        if Json::take(rest, '{') {
            let mut object = BTreeMap::new();
            while !Json::take(rest, '}') {
                assert!(object.is_empty() || Json::take(rest, ','), "a comma at {:.40}", rest);
                let key = Json::text(rest);
                assert!(Json::take(rest, ':'), "a colon at {:.40}", rest);
                let value = Json::value(rest);
                assert!(object.insert(key, value).is_none(), "a key twice");
            }
            return Json::Object(object);
        }
        let end = rest.find(|c: char| c != '-' && !c.is_ascii_digit()).unwrap_or(rest.len());
        let (digits, behind) = rest.split_at(end);
        *rest = behind;
        Json::Number(digits.parse().unwrap_or_else(|_| panic!("a number at {digits:?}{:.40}", behind)))
    }

    fn get(&self, key: &str) -> Option<&Json> {
        let Json::Object(o) = self else { panic!("no object") };
        o.get(key)
    }
    fn number(&self) -> i128 {
        let Json::Number(n) = self else { panic!("no number: {self:?}") };
        *n
    }
    fn str(&self) -> &str {
        let Json::Text(t) = self else { panic!("no text: {self:?}") };
        t
    }
    fn list(&self) -> &[Json] {
        let Json::List(l) = self else { panic!("no list") };
        l
    }
}

/// `N` bytes of a hex text whose zeros at the end are left out.
fn bytes<const N: usize>(hex: &str) -> [u8; N] {
    let mut out = [0; N];
    assert!(hex.len() % 2 == 0 && hex.len() <= 2 * N);
    for (i, b) in out.iter_mut().take(hex.len() / 2).enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("hex digits");
    }
    out
}

fn sha256<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> String {
    let mut hash = Sha256::new();
    for p in parts {
        hash.update(p);
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub struct Vector {
    pub name: String,
    pub records: Vec<WireRecord>,
    params: RunParams,
    slots: BTreeMap<u32, [u8; 64]>,
    egress: Vec<WireRecord>,
    dead: Vec<(u8, u16)>,
    /// Of the table, of egress and of the dead letters.
    digests: [String; 3],
    /// The last epoch before the first limit, and the digest of the table there.
    change: Option<(u64, String)>,
}

impl Vector {
    fn read(v: &Json) -> Vector {
        let get = |key: &str| v.get(key).unwrap_or_else(|| panic!("no {key}"));
        let p = |key: &str| get("params").get(key).unwrap_or_else(|| panic!("no {key}")).number();
        let records = |key: &str| get(key).list().iter().map(|r| from_bytes(&bytes(r.str()))).collect();
        let Json::Object(slots) = get("slots") else { panic!("no slots") };
        Vector {
            name: get("name").str().to_string(),
            records: records("records"),
            params: RunParams {
                accounts: p("A") as u32,
                start_day: p("START_DAY") as u32,
                days: p("DAYS") as u32,
                approvals: p("N") as u32,
                issuers: p("I") as u32,
                rules_version: p("R") as u32,
                late_fee_first: p("LATE_FEE_FIRST") as u32,
                late_fee_repeat: p("LATE_FEE_REPEAT") as u32,
                hold_days: p("HOLD_DAYS") as u32,
                run_tag: p("RUN_TAG") as u64,
            },
            slots: slots.iter().map(|(id, hex)| (id.parse().unwrap(), bytes(hex.str()))).collect(),
            egress: records("egress"),
            dead: get("dead_letters").list().iter().map(|d| (d.list()[0].number() as u8, d.list()[1].number() as u16)).collect(),
            digests: ["table_sha256", "egress_sha256", "dead_letters_sha256"].map(|key| get(key).str().to_string()),
            change: v.get("change_at").map(|e| (e.number() as u64, get("change_table_sha256").str().to_string())),
        }
    }

    pub fn constants(&self) -> RunConstants {
        RunConstants::new(&self.params).unwrap_or_else(|e| panic!("{}: {e}", self.name))
    }
    /// The same parameters at another version.
    pub fn at(&self, rules_version: u32) -> RunConstants {
        RunConstants::new(&RunParams { rules_version, ..self.params }).unwrap_or_else(|e| panic!("{} at version {rules_version}: {e}", self.name))
    }

    /// Every slot, both outputs and the three digests.
    fn is_left_by(&self, host: &Host) {
        let name = &self.name;
        for (i, slot) in host.slots().as_chunks::<64>().0.iter().enumerate() {
            let want = self.slots.get(&(i as u32)).copied().unwrap_or([0; 64]);
            assert_eq!(*slot, want, "{name}: slot {i}");
        }
        assert!(host.egress == self.egress, "{name}: egress");
        assert_eq!(host.dead.iter().map(|d| (d.dlq_op_index, d.dlq_reason)).collect::<Vec<_>>(), self.dead, "{name}: dead letters");
        let of = |records: &[WireRecord]| sha256(records.iter().map(|r| &to_bytes(r)[..]));
        assert_eq!([sha256([host.slots()]), of(&host.egress), of(&host.dead)], self.digests, "{name}: digests");
    }
}

/// The streams of the file.
pub fn all() -> Vec<Vector> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("third-model/mid-year-rule/vectors.json");
    let file = Json::parse(&std::fs::read_to_string(path).expect("the file of the vectors"));
    let vectors: Vec<Vector> = file.get("vectors").unwrap().list().iter().map(Vector::read).collect();
    assert_eq!(vectors.len(), 124);
    vectors
}

// @spec NC-GYM-CARD-RULES-LIMIT-001, NC-GYM-CARD-RULES-LIMIT-013, NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-038, NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040, NC-GYM-CARD-RULES-LIMIT-041, NC-GYM-CARD-RULES-LIMIT-042, NC-GYM-CARD-RULES-LIMIT-043, NC-GYM-CARD-RULES-LIMIT-044, NC-GYM-CARD-RULES-LIMIT-045, NC-GYM-CARD-RULES-LIMIT-046, NC-GYM-CARD-RULES-LIMIT-047
#[test]
fn every_stream_leaves_the_slots_the_outputs_and_the_digests_of_the_third_model() {
    let (mut barriers, mut seen, mut at_5) = (0, [0; 3], 0);
    for v in all() {
        let k = v.constants();
        let (mut host, mut watched) = (Host::new(k), Watched::new(k));
        for r in &v.records {
            let fate = host.apply(r);
            watched.after(&host, r, fate);
        }
        v.is_left_by(&host);
        barriers += watched.barriers;
        at_5 += u32::from(k.rules_version() == 5);
        for (sum, n) in seen.iter_mut().zip(watched.seen) {
            *sum += n;
        }
    }
    assert_eq!(at_5, 113);
    assert!(barriers > 1_000 && seen.iter().all(|&n| n > 100), "{barriers} barriers; limited, set back, code 5: {seen:?}");
}

// @spec NC-GYM-CARD-ENGINE-OPS-074, NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-OPS-056
#[test]
fn the_engine_leaves_the_same_after_every_tick_and_in_the_image_of_a_barrier() {
    let four: [&[usize]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];
    let three: [&[usize]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];
    for (i, v) in all().iter().enumerate() {
        let k = v.constants();
        let partition = if k.rules_version() >= 5 { four[i % 8] } else { three[i % 4] };
        the_engine_agrees(&v.name, &k, &v.records, partition);
    }
}

/// Version 4 up to the barrier before the first limit and version 5 on its table leave what version 5 leaves alone.
// @spec NC-GYM-CARD-RULES-LIMIT-002
#[test]
fn version_5_goes_on_from_the_table_version_4_left_before_the_first_limit() {
    let mut changed = 0;
    for v in all() {
        let Some((epoch, digest)) = &v.change else { continue };
        let mut host = Host::new(v.at(4));
        let mut records = v.records.iter();
        for r in records.by_ref() {
            if host.apply(r) == Fate::Barrier && r.sequence_id == *epoch {
                break;
            }
        }
        assert_eq!(sha256([host.slots()]), *digest, "{}: the table at epoch {epoch}", v.name);
        let mut host = host.goes_on_with(v.constants());
        for r in records {
            host.apply(r);
        }
        v.is_left_by(&host);
        changed += 1;
    }
    assert!(changed > 20, "{changed} streams with a change");
}
