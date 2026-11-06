//! Evaluation of one source unit against a mapping (`ingress-design.md` §2.3, §2.6, §4).
use crate::json::{is_int_literal, J};
use crate::mapping::{Expr, IntTy, Mapping, TsUnit, TARGETS};
use std::collections::HashMap;

/// A unit's reject reason and failing target (`None` for a unit-level reason).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reject {
    /// The reason (`ingress-design.md` §3.6).
    pub reason: &'static str,
    /// The failing target, `payload[i]`, or `None`.
    pub target: Option<String>,
}

impl Reject {
    pub(crate) fn unit(reason: &'static str) -> Reject {
        Reject { reason, target: None }
    }
}

/// How the unit's `domain_id` was obtained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Domain {
    /// A plain value, or an id the interner already holds.
    Value(u32),
    /// An input the interner has not seen: it gets the next id once the unit is accepted.
    New(Vec<u8>),
}

/// The mapped values of an accepted unit.
#[derive(Clone, Debug)]
pub(crate) struct Eval {
    /// `sequence_id` when mapped from a field; `None` for `sequence: auto`.
    pub sequence_id: Option<u64>,
    pub timestamp_ns: u64,
    pub domain: Domain,
    pub category_code: u16,
    pub primary_value: i64,
    pub secondary_value: u64,
    /// Payload bytes the entries write (zero elsewhere).
    pub payload: [u8; 64],
}

/// The interner's lookup table and capacity.
pub(crate) struct InternView<'a> {
    pub table: &'a HashMap<Vec<u8>, u32>,
    pub assigned: u64,
    pub capacity: u64,
}

/// Follows a dot path from the top-level object (`NC-INGRESS-MAP-002`, `NC-INGRESS-MAP-013`).
fn lookup<'a>(obj: &'a J, path: &[String]) -> Result<&'a J, &'static str> {
    let mut v = obj;
    for seg in path {
        v = v.get(seg).ok_or("missing_field")?;
    }
    match v {
        J::Null => Err("missing_field"),
        v => Ok(v),
    }
}

/// Integer coercion into `ty` (`NC-INGRESS-MAP-003`–`005`, `NC-INGRESS-MAP-014`).
pub(crate) fn coerce_int(v: &J, ty: IntTy) -> Result<i128, &'static str> {
    let digits = match v {
        J::Num(t) if is_int_literal(t) => t.as_str(),
        J::Str(s) => {
            let d = if ty.signed() { s.strip_prefix('-').unwrap_or(s) } else { s.as_str() };
            if d.is_empty() || !d.bytes().all(|b| b.is_ascii_digit()) {
                return Err("not_an_integer");
            }
            s.as_str()
        }
        _ => return Err("not_an_integer"),
    };
    let (neg, mag) = match digits.strip_prefix('-') {
        Some(m) => (true, m),
        None => (false, digits),
    };
    let mag = mag.trim_start_matches('0');
    if mag.len() > 30 {
        return Err("out_of_range");
    }
    let m: i128 = if mag.is_empty() { 0 } else { mag.parse().map_err(|_| "out_of_range")? };
    let val = if neg { -m } else { m };
    let (lo, hi) = ty.range();
    if val < lo || val > hi {
        return Err("out_of_range");
    }
    Ok(val)
}

/// The bytes `hash: xxh64` and `intern: dense` read (`NC-INGRESS-HASH-001`, `NC-INGRESS-HASH-002`).
pub(crate) fn hash_input(v: &J) -> Result<&[u8], &'static str> {
    match v {
        J::Str(s) => Ok(s.as_bytes()),
        J::Num(t) if is_int_literal(t) => Ok(if t == "-0" { b"0" } else { t.as_bytes() }),
        _ => Err("not_a_string"),
    }
}

/// XXH64 with seed 0 (`NC-INGRESS-HASH-003`).
// @spec NC-INGRESS-HASH-003
pub fn xxh64(bytes: &[u8]) -> u64 {
    xxhash_rust::xxh64::xxh64(bytes, 0)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn is_leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

/// RFC 3339 text to nanoseconds since the epoch (`NC-INGRESS-MAP-006`–`008`).
pub fn rfc3339_ns(s: &str) -> Result<u64, &'static str> {
    const BAD: &str = "bad_timestamp";
    let b = s.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Result<i64, &'static str> {
        let part = b.get(r).ok_or(BAD)?;
        if !part.iter().all(u8::is_ascii_digit) {
            return Err(BAD);
        }
        Ok(part.iter().fold(0i64, |a, &c| a * 10 + (c - b'0') as i64))
    };
    let lit = |i: usize, c: &[u8]| -> Result<(), &'static str> {
        if b.get(i).is_some_and(|x| c.contains(x)) {
            Ok(())
        } else {
            Err(BAD)
        }
    };
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    lit(4, b"-")?;
    lit(7, b"-")?;
    lit(10, b"Tt")?;
    let (h, mi, se) = (num(11..13)?, num(14..16)?, num(17..19)?);
    lit(13, b":")?;
    lit(16, b":")?;
    let mut i = 19;
    let mut frac: i64 = 0;
    if b.get(i) == Some(&b'.') {
        let start = i + 1;
        let mut end = start;
        while b.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        let n = end - start;
        if n == 0 || n > 9 {
            return Err(BAD);
        }
        frac = num(start..end)? * 10i64.pow((9 - n) as u32);
        i = end;
    }
    let offset_s: i64 = match b.get(i) {
        Some(b'Z' | b'z') if b.len() == i + 1 => 0,
        Some(&sign @ (b'+' | b'-')) if b.len() == i + 6 => {
            lit(i + 3, b":")?;
            let (oh, om) = (num(i + 1..i + 3)?, num(i + 4..i + 6)?);
            if oh > 23 || om > 59 {
                return Err(BAD);
            }
            let o = oh * 3600 + om * 60;
            if sign == b'+' {
                o
            } else {
                -o
            }
        }
        _ => return Err(BAD),
    };
    let mdays = [31, if is_leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&mo) || d < 1 || d > mdays[(mo - 1) as usize] || h > 23 || mi > 59 || se > 59 {
        return Err(BAD);
    }
    let secs = days_from_civil(y, mo, d) as i128 * 86_400 + (h * 3600 + mi * 60 + se) as i128 - offset_s as i128;
    let ns = secs * 1_000_000_000 + frac as i128;
    if ns < 0 || ns > u64::MAX as i128 {
        return Err("out_of_range");
    }
    Ok(ns as u64)
}

fn timestamp(v: &J, unit: TsUnit) -> Result<u64, &'static str> {
    match unit {
        TsUnit::Rfc3339 => match v {
            J::Str(s) => rfc3339_ns(s),
            _ => Err("bad_timestamp"),
        },
        _ => {
            let n = coerce_int(v, IntTy::U64)? as u64;
            let k: u64 = match unit {
                TsUnit::EpochS => 1_000_000_000,
                TsUnit::EpochMs => 1_000_000,
                _ => 1,
            };
            n.checked_mul(k).ok_or("out_of_range")
        }
    }
}

/// Evaluates the targets, then the payload entries, then the blob length (`NC-INGRESS-MAP-011`).
pub(crate) fn evaluate(m: &Mapping, obj: &J, interner: &InternView<'_>, blob_len: u64) -> Result<Eval, Reject> {
    let mut ev = Eval {
        sequence_id: None,
        timestamp_ns: 0,
        domain: Domain::Value(0),
        category_code: 0,
        primary_value: 0,
        secondary_value: 0,
        payload: [0; 64],
    };
    for (t, expr) in m.targets.iter().enumerate() {
        let Some(expr) = expr else { continue };
        let fail = |reason: &'static str| Reject { reason, target: Some(TARGETS[t].to_string()) };
        // Each target's value as raw 64 bits (or the domain form).
        let bits: u64 = match expr {
            Expr::SequenceAuto => continue,
            Expr::Int { path, ty } => coerce_int(lookup(obj, path).map_err(fail)?, *ty).map_err(fail)? as i64 as u64,
            Expr::Timestamp { path, unit } => timestamp(lookup(obj, path).map_err(fail)?, *unit).map_err(fail)?,
            Expr::Hash { path } => xxh64(hash_input(lookup(obj, path).map_err(fail)?).map_err(fail)?),
            Expr::Intern { path } => {
                let input = hash_input(lookup(obj, path).map_err(fail)?).map_err(fail)?;
                ev.domain = match interner.table.get(input) {
                    Some(&id) => Domain::Value(id),
                    None if interner.assigned >= interner.capacity => return Err(fail("interner_full")),
                    None => Domain::New(input.to_vec()),
                };
                continue;
            }
        };
        match t {
            0 => ev.sequence_id = Some(bits),
            1 => ev.timestamp_ns = bits,
            2 => ev.domain = Domain::Value(bits as u32),
            3 => ev.category_code = bits as u16,
            4 => ev.primary_value = bits as i64,
            _ => ev.secondary_value = bits,
        }
    }
    for (i, e) in m.payload.iter().enumerate() {
        let fail = |reason: &'static str| Reject { reason, target: Some(format!("payload[{i}]")) };
        let v = lookup(obj, &e.path).map_err(fail)?;
        let bits: u64 = if e.hash { xxh64(hash_input(v).map_err(fail)?) } else { coerce_int(v, e.ty).map_err(fail)? as i64 as u64 };
        ev.payload[e.offset..e.offset + e.width].copy_from_slice(&bits.to_le_bytes()[..e.width]);
    }
    if m.coat_check && blob_len > u32::MAX as u64 {
        return Err(Reject::unit("blob_too_long"));
    }
    Ok(ev)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(t: &str) -> J {
        J::Num(t.to_string())
    }
    fn s(t: &str) -> J {
        J::Str(t.to_string())
    }

    // @spec NC-INGRESS-MAP-003
    #[test]
    fn integer_coercion_accepts_literals_and_digit_strings() {
        assert_eq!(coerce_int(&n("0"), IntTy::U8), Ok(0));
        assert_eq!(coerce_int(&n("255"), IntTy::U8), Ok(255));
        assert_eq!(coerce_int(&n("-128"), IntTy::I8), Ok(-128));
        assert_eq!(coerce_int(&n("-0"), IntTy::U16), Ok(0));
        assert_eq!(coerce_int(&s("007"), IntTy::U16), Ok(7));
        assert_eq!(coerce_int(&s("-12"), IntTy::I32), Ok(-12));
        assert_eq!(coerce_int(&n("18446744073709551615"), IntTy::U64), Ok(u64::MAX as i128));
        assert_eq!(coerce_int(&n("-9223372036854775808"), IntTy::I64), Ok(i64::MIN as i128));
        assert_eq!(coerce_int(&s("18446744073709551615"), IntTy::U64), Ok(u64::MAX as i128));
    }

    // @spec NC-INGRESS-MAP-004
    #[test]
    fn integer_coercion_not_an_integer() {
        for v in [n("1.5"), n("1.0"), n("1e3"), n("1E3"), n("-0.0"), J::Bool(true), J::Arr(vec![]), J::Obj(vec![]), s("12a"), s(""), s("-"), s("+1"), s(" 1"), s("1.0")] {
            assert_eq!(coerce_int(&v, IntTy::I64), Err("not_an_integer"), "{v:?}");
        }
        // A minus sign is the digit form only for a signed type.
        assert_eq!(coerce_int(&s("-1"), IntTy::U64), Err("not_an_integer"));
    }

    // @spec NC-INGRESS-MAP-005, NC-INGRESS-MAP-014
    #[test]
    fn integer_coercion_out_of_range() {
        assert_eq!(coerce_int(&n("-1"), IntTy::U16), Err("out_of_range"));
        assert_eq!(coerce_int(&s("70000"), IntTy::U16), Err("out_of_range"));
        assert_eq!(coerce_int(&n("18446744073709551616"), IntTy::U64), Err("out_of_range"));
        assert_eq!(coerce_int(&n("9223372036854775808"), IntTy::I64), Err("out_of_range"));
        assert_eq!(coerce_int(&s(&"9".repeat(400)), IntTy::U64), Err("out_of_range"));
        assert_eq!(coerce_int(&n(&format!("1{}", "0".repeat(400))), IntTy::U8), Err("out_of_range"));
        assert_eq!(coerce_int(&s(&format!("{}5", "0".repeat(400))), IntTy::U8), Ok(5));
        assert_eq!(coerce_int(&n("128"), IntTy::I8), Err("out_of_range"));
    }

    // @spec NC-INGRESS-MAP-006
    #[test]
    fn rfc3339_valid_forms() {
        assert_eq!(rfc3339_ns("1970-01-01T00:00:00Z"), Ok(0));
        assert_eq!(rfc3339_ns("2026-11-06T09:15:02.250Z"), Ok(1_793_956_502_250_000_000));
        assert_eq!(rfc3339_ns("2026-11-06t09:15:02.25z"), Ok(1_793_956_502_250_000_000));
        assert_eq!(rfc3339_ns("2026-11-06T10:15:02.250+01:00"), Ok(1_793_956_502_250_000_000));
        assert_eq!(rfc3339_ns("2026-11-06T08:45:02.250-00:30"), Ok(1_793_956_502_250_000_000));
        assert_eq!(rfc3339_ns("1970-01-01T00:00:00.000000001Z"), Ok(1));
        assert_eq!(rfc3339_ns("2024-02-29T00:00:00Z"), Ok(1_709_164_800_000_000_000));
        assert_eq!(rfc3339_ns("2000-02-29T23:59:59.5Z"), Ok(951_868_799_500_000_000));
    }

    // @spec NC-INGRESS-MAP-007
    #[test]
    fn rfc3339_bad_forms() {
        for t in [
            "", "2026-11-06", "2026-11-06 09:15:02Z", "2026-11-06T09:15:02", "2026-13-01T00:00:00Z", "2026-00-01T00:00:00Z",
            "2023-02-29T00:00:00Z", "1900-02-29T00:00:00Z", "2026-04-31T00:00:00Z", "2026-01-01T24:00:00Z", "2026-01-01T00:60:00Z",
            "2026-01-01T00:00:60Z", "2026-01-01T00:00:00.Z", "2026-01-01T00:00:00.1234567890Z", "2026-01-01T00:00:00+24:00",
            "2026-01-01T00:00:00+00:60", "2026-01-01T00:00:00+0000", "2026-01-01T00:00:00ZZ", "+2026-01-01T00:00:00Z", "2026-1-01T00:00:00Z",
            "2026-01-01T00:00:00Z ", "２026-01-01T00:00:00Z",
        ] {
            assert_eq!(rfc3339_ns(t), Err("bad_timestamp"), "{t:?}");
        }
    }

    // @spec NC-INGRESS-MAP-008
    #[test]
    fn timestamps_out_of_range() {
        assert_eq!(rfc3339_ns("1969-12-31T23:59:59.999999999Z"), Err("out_of_range"));
        assert_eq!(rfc3339_ns("1970-01-01T00:30:00+01:00"), Err("out_of_range"));
        assert_eq!(rfc3339_ns("2554-07-21T23:34:33.709551615Z"), Ok(u64::MAX));
        assert_eq!(rfc3339_ns("2554-07-21T23:34:33.709551616Z"), Err("out_of_range"));
        assert_eq!(timestamp(&n("18446744074"), TsUnit::EpochS), Err("out_of_range"));
        assert_eq!(timestamp(&n("18446744073709552"), TsUnit::EpochMs), Err("out_of_range"));
    }

    // @spec NC-INGRESS-MAP-009
    #[test]
    fn epoch_units() {
        assert_eq!(timestamp(&n("3"), TsUnit::EpochS), Ok(3_000_000_000));
        assert_eq!(timestamp(&s("3"), TsUnit::EpochMs), Ok(3_000_000));
        assert_eq!(timestamp(&n("3"), TsUnit::EpochNs), Ok(3));
        assert_eq!(timestamp(&n("18446744073709551615"), TsUnit::EpochNs), Ok(u64::MAX));
        assert_eq!(timestamp(&n("3.0"), TsUnit::EpochS), Err("not_an_integer"));
        assert_eq!(timestamp(&n("-3"), TsUnit::EpochS), Err("out_of_range"));
    }

    // @spec NC-INGRESS-HASH-003
    #[test]
    fn xxh64_known_answers() {
        assert_eq!(xxh64(b""), 0xEF46_DB37_51D8_E999);
        assert_eq!(xxh64(b"a"), 0xD24E_C4F1_A98C_6E5B);
    }

    // @spec NC-INGRESS-HASH-001, NC-INGRESS-HASH-002
    #[test]
    fn hash_inputs() {
        assert_eq!(hash_input(&s("12")), Ok(&b"12"[..]));
        assert_eq!(hash_input(&n("12")), Ok(&b"12"[..]));
        assert_eq!(hash_input(&n("-0")), Ok(&b"0"[..]));
        assert_eq!(hash_input(&n("-7")), Ok(&b"-7"[..]));
        assert_eq!(hash_input(&s("é")), Ok("é".as_bytes()));
        for v in [n("1.5"), n("1e2"), J::Bool(false), J::Arr(vec![]), J::Obj(vec![])] {
            assert_eq!(hash_input(&v), Err("not_a_string"), "{v:?}");
        }
    }

    // @spec NC-INGRESS-COAT-004
    #[test]
    fn blob_longer_than_u32_is_rejected_last() {
        let m = Mapping::from_yaml("layout: 1\ncoat_check: true\nfields:\n  category_code: { from: c }\n").unwrap();
        let table = HashMap::new();
        let iv = InternView { table: &table, assigned: 0, capacity: 0 };
        let obj = J::Obj(vec![("c".into(), n("7"))]);
        assert!(evaluate(&m, &obj, &iv, u32::MAX as u64).is_ok());
        assert_eq!(evaluate(&m, &obj, &iv, u32::MAX as u64 + 1).unwrap_err(), Reject::unit("blob_too_long"));
        // A target failure comes first.
        let bad = J::Obj(vec![("c".into(), n("70000"))]);
        assert_eq!(evaluate(&m, &bad, &iv, u32::MAX as u64 + 1).unwrap_err().reason, "out_of_range");
        // Without coat check the blob length is not a rule.
        let plain = Mapping::from_yaml("layout: 1\nfields:\n  category_code: { from: c }\n").unwrap();
        assert!(evaluate(&plain, &obj, &iv, u32::MAX as u64 + 1).is_ok());
    }
}
