//! The JSON value the mapping evaluates (`ingress-design.md` §2.2–§2.3, §3.3): numbers keep their
//! raw text (never a floating-point value), objects keep every member in source order (a path
//! takes a repeated key's last occurrence), and the compact serialization is `serde_json`'s.
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;
use std::fmt;

/// A JSON value with raw number text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum J {
    /// `null`.
    Null,
    /// `true` / `false`.
    Bool(bool),
    /// A number, as written.
    Num(String),
    /// A string, decoded.
    Str(String),
    /// An array.
    Arr(Vec<J>),
    /// An object, members in source order (repeated keys kept).
    Obj(Vec<(String, J)>),
}

/// Why a JSONL unit is not a JSON object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseFail {
    /// Not valid UTF-8 JSON.
    InvalidJson,
    /// Valid JSON, not an object.
    NotAnObject,
}

impl J {
    /// The value of key `k` of an object: its last occurrence.
    pub fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(m) => m.iter().rev().find(|(key, _)| key == k).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Appends the compact serialization (`serde_json::to_writer` of the equivalent value, keys
    /// in this object's order) to `out`.
    pub fn write_compact(&self, out: &mut Vec<u8>) {
        match self {
            J::Null => out.extend_from_slice(b"null"),
            J::Bool(true) => out.extend_from_slice(b"true"),
            J::Bool(false) => out.extend_from_slice(b"false"),
            J::Num(t) => out.extend_from_slice(t.as_bytes()),
            J::Str(s) => serde_json::to_writer(&mut *out, s).expect("writing to a Vec cannot fail"),
            J::Arr(a) => {
                out.push(b'[');
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        out.push(b',');
                    }
                    v.write_compact(out);
                }
                out.push(b']');
            }
            J::Obj(m) => {
                out.push(b'{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push(b',');
                    }
                    serde_json::to_writer(&mut *out, k).expect("writing to a Vec cannot fail");
                    out.push(b':');
                    v.write_compact(out);
                }
                out.push(b'}');
            }
        }
    }

    /// The compact serialization as bytes.
    pub fn to_compact(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write_compact(&mut out);
        out
    }
}

/// Parses one JSONL unit: valid UTF-8 JSON (`invalid_json` otherwise) whose value is an object
/// (`not_an_object` otherwise).
pub fn parse_unit(bytes: &[u8]) -> Result<J, ParseFail> {
    let text = std::str::from_utf8(bytes).map_err(|_| ParseFail::InvalidJson)?;
    let raw: Box<RawValue> = serde_json::from_str(text).map_err(|_| ParseFail::InvalidJson)?;
    if !raw.get().trim_start_matches(is_ws).starts_with('{') {
        return Err(ParseFail::NotAnObject);
    }
    from_raw(&raw).ok_or(ParseFail::InvalidJson)
}

/// Converts a validated raw JSON value; `None` only if `serde_json` rejects a part it accepted
/// as a whole (it does not).
fn from_raw(raw: &RawValue) -> Option<J> {
    let t = raw.get().trim_matches(is_ws);
    Some(match t.as_bytes().first()? {
        b'{' => J::Obj(serde_json::from_str::<ObjMembers>(t).ok()?.0),
        b'[' => J::Arr(serde_json::from_str::<Vec<Box<RawValue>>>(t).ok()?.iter().map(|r| from_raw(r)).collect::<Option<Vec<J>>>()?),
        b'"' => J::Str(serde_json::from_str::<String>(t).ok()?),
        b't' => J::Bool(true),
        b'f' => J::Bool(false),
        b'n' => J::Null,
        _ => J::Num(t.to_string()),
    })
}

/// Every member of an object, in order, repeated keys kept.
struct ObjMembers(Vec<(String, J)>);

impl<'de> Deserialize<'de> for ObjMembers {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = ObjMembers;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<ObjMembers, A::Error> {
                let mut out = Vec::new();
                while let Some((k, v)) = m.next_entry::<String, Box<RawValue>>()? {
                    let v = from_raw(&v).ok_or_else(|| serde::de::Error::custom("unconvertible member"))?;
                    out.push((k, v));
                }
                Ok(ObjMembers(out))
            }
        }
        d.deserialize_map(V)
    }
}

/// The top-level keys of a JSON object text, decoded; `None` when the text is not a JSON object.
pub fn top_level_keys(text: &[u8]) -> Option<Vec<String>> {
    struct Keys(Vec<String>);
    impl<'de> Deserialize<'de> for Keys {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Keys;
                fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                    f.write_str("a JSON object")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Keys, A::Error> {
                    let mut out = Vec::new();
                    while let Some((k, _)) = m.next_entry::<String, serde::de::IgnoredAny>()? {
                        out.push(k);
                    }
                    Ok(Keys(out))
                }
                fn visit_seq<A: SeqAccess<'de>>(self, _: A) -> Result<Keys, A::Error> {
                    Err(serde::de::Error::custom("not an object"))
                }
            }
            d.deserialize_map(V)
        }
    }
    serde_json::from_slice::<Keys>(text).ok().map(|k| k.0)
}

/// The JSON whitespace characters SP, HT, CR and LF.
pub fn is_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

/// True when `t` is a JSON integer literal `-?(0|[1-9][0-9]*)`.
pub fn is_int_literal(t: &str) -> bool {
    let d = t.strip_prefix('-').unwrap_or(t);
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) && (d == "0" || !d.starts_with('0'))
}
