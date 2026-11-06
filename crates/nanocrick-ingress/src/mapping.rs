//! `mapping.yaml`: loading and validity (`ingress-design.md` §2).
use crate::error::nc_err;
use nc_core::NcError;
use serde_yaml::Value;

/// An integer type of the mapping language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntTy {
    /// `u8`
    U8,
    /// `i8`
    I8,
    /// `u16`
    U16,
    /// `i16`
    I16,
    /// `u32`
    U32,
    /// `i32`
    I32,
    /// `u64`
    U64,
    /// `i64`
    I64,
}

impl IntTy {
    fn parse(s: &str) -> Option<IntTy> {
        Some(match s {
            "u8" => IntTy::U8,
            "i8" => IntTy::I8,
            "u16" => IntTy::U16,
            "i16" => IntTy::I16,
            "u32" => IntTy::U32,
            "i32" => IntTy::I32,
            "u64" => IntTy::U64,
            "i64" => IntTy::I64,
            _ => return None,
        })
    }
    /// Width in bytes.
    pub fn width(self) -> usize {
        match self {
            IntTy::U8 | IntTy::I8 => 1,
            IntTy::U16 | IntTy::I16 => 2,
            IntTy::U32 | IntTy::I32 => 4,
            IntTy::U64 | IntTy::I64 => 8,
        }
    }
    /// True for the signed types.
    pub fn signed(self) -> bool {
        matches!(self, IntTy::I8 | IntTy::I16 | IntTy::I32 | IntTy::I64)
    }
    /// The type's range as `i128` bounds.
    pub fn range(self) -> (i128, i128) {
        let bits = 8 * self.width() as u32;
        if self.signed() {
            (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
        } else {
            (0, (1i128 << bits) - 1)
        }
    }
    fn unsigned_of_width(w: usize) -> Option<IntTy> {
        Some(match w {
            1 => IntTy::U8,
            2 => IntTy::U16,
            4 => IntTy::U32,
            8 => IntTy::U64,
            _ => return None,
        })
    }
}

/// A timestamp conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsUnit {
    /// RFC 3339 text.
    Rfc3339,
    /// Seconds since the epoch.
    EpochS,
    /// Milliseconds since the epoch.
    EpochMs,
    /// Nanoseconds since the epoch.
    EpochNs,
}

/// A source expression of an envelope target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    SequenceAuto,
    Int { path: Vec<String>, ty: IntTy },
    Timestamp { path: Vec<String>, unit: TsUnit },
    Hash { path: Vec<String> },
    Intern { path: Vec<String> },
}

/// A payload entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub offset: usize,
    pub width: usize,
    pub path: Vec<String>,
    /// `hash: xxh64` (width 8) instead of integer coercion into `ty`.
    pub hash: bool,
    pub ty: IntTy,
}

/// The six envelope targets, in evaluation order.
pub(crate) const TARGETS: [&str; 6] = ["sequence_id", "timestamp_ns", "domain_id", "category_code", "primary_value", "secondary_value"];
const TARGET_TY: [IntTy; 6] = [IntTy::U64, IntTy::U64, IntTy::U32, IntTy::U16, IntTy::I64, IntTy::U64];

/// A validated `mapping.yaml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub(crate) layout_id: u8,
    pub(crate) slot_count: Option<u64>,
    pub(crate) coat_check: bool,
    /// Indexed like `TARGETS`.
    pub(crate) targets: [Option<Expr>; 6],
    pub(crate) payload: Vec<Entry>,
}

fn rule(n: u32, what: impl std::fmt::Display) -> NcError {
    nc_err("NC-E-MAPPING", format!("rule {n}: {what}"))
}

fn yaml_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Sequence(_) => "sequence",
        Value::Mapping(_) => "mapping",
        Value::Tagged(_) => "tagged value",
    }
}

fn key_str<'a>(k: &'a Value, at: &str) -> Result<&'a str, NcError> {
    k.as_str().ok_or_else(|| rule(1, format!("{at}: a key is a {}, not a string", yaml_type(k))))
}

fn want_str<'a>(v: &'a Value, at: &str) -> Result<&'a str, NcError> {
    v.as_str().ok_or_else(|| rule(1, format!("{at}: expected a string, found a {}", yaml_type(v))))
}

/// Splits a dot path; rule 10 for an empty segment.
fn parse_path(p: &str, at: &str) -> Result<Vec<String>, NcError> {
    let segs: Vec<String> = p.split('.').map(str::to_string).collect();
    if segs.iter().any(String::is_empty) {
        return Err(rule(10, format!("{at}: path {p:?} has an empty segment")));
    }
    Ok(segs)
}

/// The raw text of the top-level `layout` scalar, to check how an integer is written.
fn layout_raw_text(text: &str) -> Option<String> {
    use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};
    struct Raw(Option<String>);
    impl<'de> serde::Deserialize<'de> for Raw {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Raw;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("a scalar")
                }
                fn visit_str<E>(self, s: &str) -> Result<Raw, E> {
                    Ok(Raw(Some(s.to_string())))
                }
            }
            d.deserialize_str(V)
        }
    }
    struct Top(Option<String>);
    impl<'de> serde::Deserialize<'de> for Top {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Top;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("a mapping")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Top, A::Error> {
                    let mut out = None;
                    while let Some(k) = m.next_key::<String>()? {
                        if k == "layout" {
                            out = m.next_value::<Raw>()?.0;
                        } else {
                            m.next_value::<IgnoredAny>()?;
                        }
                    }
                    Ok(Top(out))
                }
            }
            d.deserialize_map(V)
        }
    }
    serde_yaml::from_str::<Top>(text).ok().and_then(|t| t.0)
}

fn parse_layout(v: &Value, text: &str) -> Result<u8, NcError> {
    match v {
        Value::String(s) => match s.as_str() {
            "fraud_auth" => Ok(1),
            "lob_order" => Ok(2),
            "ecs_command" => Ok(3),
            "clearing_auth" => Ok(4),
            "clearing_settle" => Ok(5),
            _ => Err(rule(3, format!("layout: {s:?} is not a catalogue data layout name"))),
        },
        Value::Number(n) => {
            let id = n.as_u64().filter(|&id| (1..=5).contains(&id) || (128..=255).contains(&id));
            let Some(id) = id else {
                return Err(rule(3, format!("layout: {n} is neither an id 1..5 nor an id 128..255")));
            };
            let raw = layout_raw_text(text).unwrap_or_default();
            let decimal = !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit());
            let hex = raw.strip_prefix("0x").is_some_and(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()));
            if !decimal && !hex {
                return Err(rule(3, format!("layout: {raw:?} is not written in decimal or 0x hexadecimal")));
            }
            Ok(id as u8)
        }
        other => Err(rule(1, format!("layout: expected a string or an integer, found a {}", yaml_type(other)))),
    }
}

const EXPR_KEYS: [&str; 6] = ["from", "as", "timestamp", "hash", "intern", "sequence"];
const TRANSFORMS: [&str; 4] = ["as", "timestamp", "hash", "intern"];

/// Parses the expression of target `t` (index into `TARGETS`).
fn parse_expr(t: usize, v: &Value, has_slot_count: bool) -> Result<Expr, NcError> {
    let name = TARGETS[t];
    let at = format!("fields.{name}");
    let Value::Mapping(m) = v else {
        return Err(rule(1, format!("{at}: expected a mapping, found a {}", yaml_type(v))));
    };
    let mut keys: Vec<(&str, &str)> = Vec::new();
    for (k, val) in m {
        let k = key_str(k, &at)?;
        if !EXPR_KEYS.contains(&k) {
            return Err(rule(2, format!("{at}: unknown key {k:?}")));
        }
        keys.push((k, want_str(val, &format!("{at}.{k}"))?));
    }
    let has = |k: &str| keys.iter().any(|(x, _)| *x == k);
    if has("sequence") {
        if keys.len() > 1 {
            return Err(rule(5, format!("{at}: `sequence` with another key")));
        }
    } else {
        if !has("from") {
            return Err(rule(5, format!("{at}: expression without `from`")));
        }
        if keys.iter().filter(|(k, _)| TRANSFORMS.contains(k)).count() > 1 {
            return Err(rule(5, format!("{at}: more than one transform key")));
        }
    }
    let mut path = None;
    let mut expr = None;
    for (k, val) in &keys {
        let bad = || rule(6, format!("{at}: `{k}: {val}` is not allowed for {name}"));
        match *k {
            "from" => path = Some(parse_path(val, &format!("{at}.from"))?),
            "sequence" => {
                if t != 0 || *val != "auto" {
                    return Err(bad());
                }
                expr = Some(Expr::SequenceAuto);
            }
            "as" => {
                if IntTy::parse(val) != Some(TARGET_TY[t]) {
                    return Err(bad());
                }
                expr = Some(Expr::Int { path: Vec::new(), ty: TARGET_TY[t] });
            }
            "timestamp" => {
                let unit = match *val {
                    "rfc3339" => TsUnit::Rfc3339,
                    "epoch_s" => TsUnit::EpochS,
                    "epoch_ms" => TsUnit::EpochMs,
                    "epoch_ns" => TsUnit::EpochNs,
                    _ => return Err(bad()),
                };
                if t != 1 {
                    return Err(bad());
                }
                expr = Some(Expr::Timestamp { path: Vec::new(), unit });
            }
            "hash" => {
                if !(t == 4 || t == 5) || *val != "xxh64" {
                    return Err(bad());
                }
                expr = Some(Expr::Hash { path: Vec::new() });
            }
            "intern" => {
                if t != 2 || *val != "dense" {
                    return Err(bad());
                }
                if !has_slot_count {
                    return Err(rule(7, format!("{at}: `intern` without `slot_count`")));
                }
                expr = Some(Expr::Intern { path: Vec::new() });
            }
            _ => unreachable!("keys were checked against EXPR_KEYS"),
        }
    }
    let expr = expr.unwrap_or(Expr::Int { path: Vec::new(), ty: TARGET_TY[t] });
    Ok(match (expr, path) {
        (Expr::SequenceAuto, _) => Expr::SequenceAuto,
        (Expr::Int { ty, .. }, Some(path)) => Expr::Int { path, ty },
        (Expr::Timestamp { unit, .. }, Some(path)) => Expr::Timestamp { path, unit },
        (Expr::Hash { .. }, Some(path)) => Expr::Hash { path },
        (Expr::Intern { .. }, Some(path)) => Expr::Intern { path },
        (_, None) => unreachable!("rule 5 requires `from`"),
    })
}

const ENTRY_KEYS: [&str; 8] = ["offset", "width", "from", "as", "hash", "timestamp", "intern", "sequence"];

fn want_uint(v: &Value, at: &str) -> Result<u64, NcError> {
    match v {
        Value::Number(n) if n.is_u64() => Ok(n.as_u64().expect("is_u64")),
        Value::Number(n) if n.is_i64() => Ok(u64::MAX), // negative: out of every range below
        other => Err(rule(1, format!("{at}: expected an integer, found a {}", yaml_type(other)))),
    }
}

fn parse_entry(i: usize, v: &Value, coat_check: bool, prev: &[Entry]) -> Result<Entry, NcError> {
    let at = format!("payload[{i}]");
    let Value::Mapping(m) = v else {
        return Err(rule(1, format!("{at}: expected a mapping, found a {}", yaml_type(v))));
    };
    let mut keys: Vec<(&str, &Value)> = Vec::new();
    for (k, val) in m {
        let k = key_str(k, &at)?;
        if !ENTRY_KEYS.contains(&k) {
            return Err(rule(2, format!("{at}: unknown key {k:?}")));
        }
        match k {
            "offset" | "width" => {
                want_uint(val, &format!("{at}.{k}"))?;
            }
            _ => {
                want_str(val, &format!("{at}.{k}"))?;
            }
        }
        keys.push((k, val));
    }
    let get = |k: &str| keys.iter().find(|(x, _)| *x == k).map(|(_, v)| *v);
    if get("sequence").is_some() && keys.len() > 1 {
        return Err(rule(5, format!("{at}: `sequence` with another key")));
    }
    if get("sequence").is_none() {
        if get("from").is_none() {
            return Err(rule(5, format!("{at}: payload entry without `from`")));
        }
        if keys.iter().filter(|(k, _)| TRANSFORMS.contains(k)).count() > 1 {
            return Err(rule(5, format!("{at}: more than one transform key")));
        }
    }
    let width = get("width").map(|w| want_uint(w, &at)).transpose()?;
    let offset = get("offset").map(|o| want_uint(o, &at)).transpose()?;
    let mut path = Vec::new();
    let mut hash = false;
    let mut ty = None;
    for (k, val) in &keys {
        let s = val.as_str().unwrap_or("");
        let bad = || rule(6, format!("{at}: `{k}: {s}` is not allowed for a payload entry of width {}", width.unwrap_or(0)));
        match *k {
            "offset" => {
                if coat_check && offset.is_some_and(|o| o < 16) {
                    return Err(rule(9, format!("{at}: offset {} is below 16 with coat_check", offset.unwrap())));
                }
            }
            "width" => {
                if !matches!(width, Some(1 | 2 | 4 | 8)) {
                    return Err(rule(8, format!("{at}: width {} is not 1, 2, 4 or 8", width.unwrap())));
                }
            }
            "from" => path = parse_path(s, &format!("{at}.from"))?,
            "as" => match IntTy::parse(s) {
                Some(t) if Some(t.width() as u64) == width => ty = Some(t),
                _ => return Err(bad()),
            },
            "hash" => {
                if s != "xxh64" || width != Some(8) {
                    return Err(bad());
                }
                hash = true;
            }
            _ => return Err(bad()),
        }
    }
    let Some(width) = width.filter(|w| matches!(w, 1 | 2 | 4 | 8)) else {
        return Err(rule(8, format!("{at}: no width")));
    };
    let Some(offset) = offset else {
        return Err(rule(8, format!("{at}: no offset")));
    };
    if offset.checked_add(width).is_none_or(|end| end > 64) {
        return Err(rule(8, format!("{at}: offset {offset} width {width} ends past payload byte 63")));
    }
    let (offset, width) = (offset as usize, width as usize);
    if let Some((j, _)) = prev.iter().enumerate().find(|(_, e)| offset < e.offset + e.width && e.offset < offset + width) {
        return Err(rule(8, format!("{at}: overlaps payload[{j}]")));
    }
    let ty = ty.unwrap_or_else(|| IntTy::unsigned_of_width(width).expect("width is 1, 2, 4 or 8"));
    Ok(Entry { offset, width, path, hash, ty })
}

impl Mapping {
    /// Loads and validates a mapping (`ingress-design.md` §2.5); `NC-E-MAPPING` naming the rule
    /// broken by the first offending node in document order.
    // @spec NC-INGRESS-MAP-001, NC-INGRESS-MAP-015
    pub fn from_yaml(text: &str) -> Result<Mapping, NcError> {
        let doc: Value = serde_yaml::from_str(text).map_err(|e| rule(1, format!("invalid YAML: {e}")))?;
        let Value::Mapping(root) = &doc else {
            return Err(rule(1, format!("the document is a {}, not a mapping", yaml_type(&doc))));
        };
        if root.get("layout").is_none() {
            return Err(rule(3, "layout is absent"));
        }
        let has_slot_count = root.get("slot_count").is_some();
        let coat_lookahead = matches!(root.get("coat_check"), Some(Value::Bool(true)));
        let mut m = Mapping { layout_id: 0, slot_count: None, coat_check: false, targets: Default::default(), payload: Vec::new() };
        for (k, v) in root {
            match key_str(k, "top level")? {
                "layout" => m.layout_id = parse_layout(v, text)?,
                "slot_count" => {
                    let n = want_uint(v, "slot_count")?;
                    if n == 0 || n > 1 << 32 {
                        return Err(rule(4, format!("slot_count {v:?} is outside 1..=2^32")));
                    }
                    m.slot_count = Some(n);
                }
                "coat_check" => match v {
                    Value::Bool(b) => m.coat_check = *b,
                    other => return Err(rule(1, format!("coat_check: expected a boolean, found a {}", yaml_type(other)))),
                },
                "fields" => {
                    let Value::Mapping(f) = v else {
                        return Err(rule(1, format!("fields: expected a mapping, found a {}", yaml_type(v))));
                    };
                    for (tk, ev) in f {
                        let tk = key_str(tk, "fields")?;
                        let Some(t) = TARGETS.iter().position(|x| *x == tk) else {
                            return Err(rule(2, format!("fields: unknown target {tk:?}")));
                        };
                        m.targets[t] = Some(parse_expr(t, ev, has_slot_count)?);
                    }
                }
                "payload" => {
                    let Value::Sequence(s) = v else {
                        return Err(rule(1, format!("payload: expected a sequence, found a {}", yaml_type(v))));
                    };
                    for (i, e) in s.iter().enumerate() {
                        let entry = parse_entry(i, e, coat_lookahead, &m.payload)?;
                        m.payload.push(entry);
                    }
                }
                other => return Err(rule(2, format!("unknown top-level key {other:?}"))),
            }
        }
        Ok(m)
    }

    /// The record `layout_id`.
    pub fn layout_id(&self) -> u8 {
        self.layout_id
    }
    /// `slot_count`, when given.
    pub fn slot_count(&self) -> Option<u64> {
        self.slot_count
    }
    /// True when every accepted unit is coat-checked.
    pub fn coat_check(&self) -> bool {
        self.coat_check
    }
    /// True when `domain_id` takes `intern: dense`.
    pub fn interns(&self) -> bool {
        matches!(self.targets[2], Some(Expr::Intern { .. }))
    }
    /// The first segment of every mapping path, in document order.
    pub fn path_roots(&self) -> Vec<&str> {
        let mut out = Vec::new();
        for e in self.targets.iter().flatten() {
            match e {
                Expr::SequenceAuto => {}
                Expr::Int { path, .. } | Expr::Timestamp { path, .. } | Expr::Hash { path } | Expr::Intern { path } => out.push(path[0].as_str()),
            }
        }
        out.extend(self.payload.iter().map(|e| e.path[0].as_str()));
        out
    }
}
