// lane: v5-oracle
//! `gym/card-year/third-model/mid-year-rule/vectors.json`: streams for rules version 5 with what two
//! models written apart from the oracle make of them. The head of the file says how it is written.
#![allow(dead_code)]

use super::support::*;

/// The run parameters, under the names of `rules-design.md` §2.1.
#[derive(Clone, Copy, Debug)]
pub struct RunParams {
    pub accounts: u32,
    pub start_day: u32,
    pub days: u32,
    pub approvals: u32,
    pub issuers: u32,
    pub rules_version: u32,
    pub run_tag: u64,
    pub late_fee_first: u32,
    pub late_fee_repeat: u32,
    pub hold_days: u32,
}

pub struct Vector {
    pub name: String,
    pub params: RunParams,
    pub records: Vec<Record>,
    /// The slots that are not zero at the end.
    pub slots: Vec<(u32, [u8; 64])>,
    pub egress: Vec<Record>,
    /// `dlq_op_index` and `dlq_reason`.
    pub dead_letters: Vec<(u8, u16)>,
    pub table_sha256: String,
    pub egress_sha256: String,
    pub dead_letters_sha256: String,
    /// The last epoch before the first record of kind 6 and the digest of its table; in most vectors of
    /// version 5.
    pub change: Option<(u64, String)>,
}

pub fn vectors() -> Vec<Vector> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../third-model/mid-year-rule/vectors.json"
    );
    let text = std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let mut reader = Reader { text: &text, at: 0 };
    let all = reader.value();
    reader.space();
    assert_eq!(reader.at, text.len(), "nothing after the document");
    all.get("vectors").list().iter().map(Vector::read).collect()
}

/// `N` bytes from hexadecimal digits that leave out the zero bytes at the end.
fn bytes<const N: usize>(json: &Json) -> [u8; N] {
    let digits = json.text();
    assert!(digits.len() % 2 == 0 && digits.len() <= 2 * N);
    let mut bytes = [0; N];
    for (k, byte) in bytes.iter_mut().enumerate().take(digits.len() / 2) {
        *byte = u8::from_str_radix(&digits[2 * k..2 * k + 2], 16).expect("hexadecimal");
    }
    bytes
}

impl Vector {
    fn read(json: &Json) -> Vector {
        let params = json.get("params");
        let p = |name| u32::try_from(params.get(name).number()).expect("32 bits");
        let digest = |name| json.get(name).text().to_string();
        let records = |name| json.get(name).list().iter().map(bytes).collect();
        let slot = |(id, slot): &(String, Json)| (id.parse().expect("a slot id"), bytes(slot));
        let letter = |letter: &Json| match letter.list() {
            [op_index, reason] => (op_index.number() as u8, reason.number() as u16),
            _ => panic!("not a dead letter"),
        };
        Vector {
            name: json.get("name").text().to_string(),
            params: RunParams {
                accounts: p("A"),
                start_day: p("START_DAY"),
                days: p("DAYS"),
                approvals: p("N"),
                issuers: p("I"),
                rules_version: p("R"),
                run_tag: params.get("RUN_TAG").number(),
                late_fee_first: p("LATE_FEE_FIRST"),
                late_fee_repeat: p("LATE_FEE_REPEAT"),
                hold_days: p("HOLD_DAYS"),
            },
            records: records("records"),
            slots: json.get("slots").map().iter().map(slot).collect(),
            egress: records("egress"),
            dead_letters: json.get("dead_letters").list().iter().map(letter).collect(),
            table_sha256: digest("table_sha256"),
            egress_sha256: digest("egress_sha256"),
            dead_letters_sha256: digest("dead_letters_sha256"),
            change: json
                .find("change_at")
                .map(|epoch| (epoch.number(), digest("change_table_sha256"))),
        }
    }
}

/// The JSON of the file: no fraction, no sign, no escape, no literal.
enum Json {
    Number(u64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Json {
    fn number(&self) -> u64 {
        match self {
            Json::Number(number) => *number,
            _ => panic!("not a number"),
        }
    }
    fn text(&self) -> &str {
        match self {
            Json::Text(text) => text,
            _ => panic!("not a text"),
        }
    }
    fn list(&self) -> &[Json] {
        match self {
            Json::List(list) => list,
            _ => panic!("not a list"),
        }
    }
    fn map(&self) -> &[(String, Json)] {
        match self {
            Json::Map(map) => map,
            _ => panic!("not a map"),
        }
    }
    fn find(&self, name: &str) -> Option<&Json> {
        let entry = self.map().iter().find(|(key, _)| key == name);
        entry.map(|(_, value)| value)
    }
    fn get(&self, name: &str) -> &Json {
        self.find(name).unwrap_or_else(|| panic!("no {name}"))
    }
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    /// Takes `byte` if it stands next.
    fn taken(&mut self, byte: u8) -> bool {
        self.space();
        let stands = self.text.get(self.at) == Some(&byte);
        self.at += usize::from(stands);
        stands
    }

    fn string(&mut self) -> String {
        assert!(self.taken(b'"'), "a text at byte {}", self.at);
        let rest = &self.text[self.at..];
        let length = rest.iter().position(|&byte| byte == b'"').expect("its end");
        self.at += length + 1;
        let text = std::str::from_utf8(&rest[..length]).expect("UTF-8");
        assert!(!text.contains('\\'), "an escape");
        text.to_string()
    }

    /// Entries up to `end`, with commas between them.
    fn entries<T>(&mut self, end: u8, entry: fn(&mut Self) -> T) -> Vec<T> {
        let mut entries = Vec::new();
        if self.taken(end) {
            return entries;
        }
        loop {
            entries.push(entry(self));
            if self.taken(end) {
                return entries;
            }
            assert!(self.taken(b','), "a comma at byte {}", self.at);
        }
    }

    fn value(&mut self) -> Json {
        if self.taken(b'{') {
            return Json::Map(self.entries(b'}', |reader| {
                let key = reader.string();
                assert!(reader.taken(b':'), "a colon at byte {}", reader.at);
                (key, reader.value())
            }));
        }
        if self.taken(b'[') {
            return Json::List(self.entries(b']', Reader::value));
        }
        if self.text.get(self.at) == Some(&b'"') {
            return Json::Text(self.string());
        }
        let rest = &self.text[self.at..];
        let length = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        self.at += length;
        let digits = std::str::from_utf8(&rest[..length]).expect("digits");
        Json::Number(digits.parse().expect("a number of 64 bits"))
    }
}
