// lane: proof-matrix
//! The source scan for what the house rules forbid (`proof-design.md` §11.1). This file spells the
//! forbidden identifiers and is exempt from the scan.

use std::collections::BTreeSet;
use std::path::Path;

/// One find.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forbidden {
    /// The line, from 1.
    pub line: usize,
    /// The identifier or literal.
    pub what: String,
}

/// What a file is exempt from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exempt {
    /// The clock identifiers: `measure`.
    pub clocks: bool,
    /// `unsafe`: `probe`, and the tests that stand in for the C library's sync calls and for the global allocator.
    pub unsafe_code: bool,
    /// Everything: the scanner.
    pub all: bool,
}

/// Every identifier the scan rejects somewhere, `unsafe` aside. The first three are the clocks.
pub const IDENTIFIERS: [&str; 8] = ["SystemTime", "Instant", "UNIX_EPOCH", "HashMap", "HashSet", "RandomState", "f32", "f64"];

/// How many of [`IDENTIFIERS`], from the first, are clock identifiers.
pub const CLOCKS: usize = 3;

/// The planted sample of PROOF-246: every forbidden identifier, a floating-point literal and an `unsafe` block, one to a line.
pub const PLANTED: &str = "\
use std::time::SystemTime;
use std::time::Instant;
use std::time::UNIX_EPOCH;
use std::collections::HashMap;
use std::collections::HashSet;
use std::hash::RandomState;
fn a(x: f32) {}
fn b(x: f64) {}
const C: Ratio = 1.5;
fn d() { unsafe { e() } }
";

/// One `.rs` file. The path is relative to `gym/card-year`, with `/` between its parts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceFile {
    /// For example `src/proof/scan.rs` or `oracle/src/lib.rs`.
    pub path: String,
    /// Its text.
    pub text: String,
}

/// What a piece of source text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// An identifier or keyword.
    Word,
    /// `r#name`, which is never the keyword `name`.
    RawWord,
    /// A floating-point literal.
    Float,
    /// Any other number.
    Integer,
    /// The content of a string literal, of any prefix.
    Text,
    /// A word inside a string literal or a block comment.
    Quoted,
    /// Punctuation; a run of dots, with a `=` after it, is one.
    Mark,
}

/// A token and the line it starts on.
#[derive(Clone, Debug)]
struct Token {
    line: usize,
    kind: Kind,
    text: String,
}

fn is_word(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// As much of Rust's lexical grammar as tells code from comments, strings and characters.
struct Lexer {
    chars: Vec<char>,
    at: usize,
    line: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    fn tokens(source: &str) -> Vec<Token> {
        let mut lexer = Lexer { chars: source.chars().collect(), at: 0, line: 1, tokens: Vec::new() };
        while lexer.at < lexer.chars.len() {
            lexer.token();
        }
        lexer.tokens
    }

    /// The character `ahead` of the current one, NUL past the end.
    fn peek(&self, ahead: usize) -> char {
        self.chars.get(self.at + ahead).copied().unwrap_or('\0')
    }

    /// Takes one character. Every character is taken here, so that every line feed is counted.
    fn take(&mut self) -> char {
        let c = self.peek(0);
        if c == '\n' {
            self.line += 1;
        }
        self.at += 1;
        c
    }

    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> String {
        let mut text = String::new();
        while self.at < self.chars.len() && keep(self.peek(0)) {
            text.push(self.take());
        }
        text
    }

    fn push(&mut self, line: usize, kind: Kind, text: String) {
        self.tokens.push(Token { line, kind, text });
    }

    fn token(&mut self) {
        let line = self.line;
        match self.peek(0) {
            '/' if self.peek(1) == '/' => {
                self.take_while(|c| c != '\n');
            }
            '/' if self.peek(1) == '*' => self.block_comment(),
            '"' => self.string(),
            '\'' => self.quote(),
            '.' => {
                let mut dots = self.take_while(|c| c == '.');
                if dots.len() > 1 && self.peek(0) == '=' {
                    dots.push(self.take());
                }
                self.push(line, Kind::Mark, dots);
            }
            c if c.is_ascii_digit() => self.number(),
            c if is_word(c) => self.word(),
            c if c.is_whitespace() => {
                self.take();
            }
            _ => {
                let c = self.take();
                self.push(line, Kind::Mark, c.to_string());
            }
        }
    }

    fn block_comment(&mut self) {
        let mut depth = 0;
        while self.at < self.chars.len() {
            match (self.peek(0), self.peek(1)) {
                ('/', '*') => depth += 1,
                ('*', '/') => depth -= 1,
                (c, _) => {
                    self.quoted(c);
                    continue;
                }
            }
            self.take();
            self.take();
            if depth == 0 {
                return;
            }
        }
    }

    /// Takes a word, or one other character, of a string or a block comment.
    fn quoted(&mut self, next: char) -> String {
        let line = self.line;
        if is_word(next) {
            let word = self.take_while(is_word);
            self.push(line, Kind::Quoted, word.clone());
            word
        } else {
            self.take().to_string()
        }
    }

    /// A string with escapes, from its opening quote.
    fn string(&mut self) {
        let line = self.line;
        let mut text = String::new();
        self.take();
        while self.at < self.chars.len() {
            match self.peek(0) {
                '"' => {
                    self.take();
                    break;
                }
                '\\' => {
                    text.push(self.take());
                    text.push(self.take());
                }
                c => text += &self.quoted(c),
            }
        }
        self.push(line, Kind::Text, text);
    }

    /// A raw string, from its first `#` or its opening quote.
    fn raw_string(&mut self) {
        let line = self.line;
        let hashes = self.take_while(|c| c == '#').len();
        let mut text = String::new();
        self.take();
        while self.at < self.chars.len() {
            let c = self.peek(0);
            if c == '"' && (1..=hashes).all(|i| self.peek(i) == '#') {
                for _ in 0..=hashes {
                    self.take();
                }
                break;
            }
            text += &self.quoted(c);
        }
        self.push(line, Kind::Text, text);
    }

    /// A character literal or a lifetime.
    fn quote(&mut self) {
        self.take();
        if self.peek(0) == '\\' {
            self.take();
            self.take();
            self.take_while(|c| c != '\'');
            self.take();
        } else if self.peek(1) == '\'' {
            self.take();
            self.take();
        } else {
            self.take_while(is_word);
        }
    }

    /// An identifier, or the literal it is the prefix of.
    fn word(&mut self) {
        let line = self.line;
        let word = self.take_while(is_word);
        let raw = matches!(word.as_str(), "r" | "br" | "cr");
        let mut hashes = 0;
        while self.peek(hashes) == '#' {
            hashes += 1;
        }
        if raw && self.peek(hashes) == '"' {
            self.raw_string();
        } else if word == "r" && hashes == 1 && is_word(self.peek(1)) {
            self.take();
            let name = self.take_while(is_word);
            self.push(line, Kind::RawWord, name);
        } else if !(matches!(word.as_str(), "b" | "c") && self.peek(0) == '"' || word == "b" && self.peek(0) == '\'') {
            self.push(line, Kind::Word, word);
        }
    }

    fn number(&mut self) {
        let line = self.line;
        // After a single dot a number is the name of a tuple field, and the next dot is no part of it.
        if self.tokens.last().is_some_and(|t| t.kind == Kind::Mark && t.text == ".") {
            let field = self.take_while(is_word);
            return self.push(line, Kind::Integer, field);
        }
        if self.peek(0) == '0' && matches!(self.peek(1), 'x' | 'o' | 'b') {
            let digits = self.take_while(is_word);
            return self.push(line, Kind::Integer, digits);
        }
        let digit = |c: char| c == '_' || c.is_ascii_digit();
        let mut text = self.take_while(digit);
        let mut float = false;
        if self.peek(0) == '.' && self.peek(1) != '.' && (self.peek(1).is_ascii_digit() || !is_word(self.peek(1))) {
            float = true;
            text.push(self.take());
            text += &self.take_while(digit);
        }
        if matches!(self.peek(0), 'e' | 'E') {
            let mut i = 1 + usize::from(matches!(self.peek(1), '+' | '-'));
            while self.peek(i) == '_' {
                i += 1;
            }
            if self.peek(i).is_ascii_digit() {
                float = true;
                for _ in 0..i {
                    text.push(self.take());
                }
                text += &self.take_while(digit);
            }
        }
        let suffix = self.take_while(is_word);
        float |= suffix.starts_with('f');
        text += &suffix;
        self.push(line, if float { Kind::Float } else { Kind::Integer }, text);
    }
}

/// Scans the text of one source file. Line comments, documentation comments included, are not looked at.
/// Identifiers count wherever else they stand; a floating-point literal and `unsafe` count as tokens, so
/// not inside a string or a block comment.
// @spec NC-GYM-CARD-PROOF-242, NC-GYM-CARD-PROOF-245
pub fn scan(source: &str, exempt: Exempt) -> Vec<Forbidden> {
    if exempt.all {
        return Vec::new();
    }
    let identifiers = if exempt.clocks { &IDENTIFIERS[CLOCKS..] } else { &IDENTIFIERS[..] };
    let forbidden = |t: &Token| match t.kind {
        Kind::Word if t.text == "unsafe" => !exempt.unsafe_code,
        Kind::Word | Kind::RawWord | Kind::Quoted => identifiers.contains(&t.text.as_str()),
        Kind::Float => true,
        Kind::Integer | Kind::Text | Kind::Mark => false,
    };
    Lexer::tokens(source).into_iter().filter(forbidden).map(|t| Forbidden { line: t.line, what: t.text }).collect()
}

/// The list of exemptions, by path; every other path has none (§11.1).
// @spec NC-GYM-CARD-PROOF-243, NC-GYM-CARD-PROOF-244, NC-GYM-CARD-PROOF-245
pub fn exemption(path: &str) -> Exempt {
    let none = Exempt::default();
    match path {
        // It writes the date into `RESULTS.md`.
        "src/proof/measure.rs" => Exempt { clocks: true, ..none },
        // It declares the foreign calls `kill` and `clock_gettime`.
        "src/proof/probe.rs" => Exempt { unsafe_code: true, ..none },
        // One defines two functions of the C library, the other a global allocator.
        "tests/sync-calls.rs" | "tests/alloc.rs" => Exempt { unsafe_code: true, ..none },
        // It spells what it forbids.
        "src/proof/scan.rs" => Exempt { all: true, ..none },
        _ => none,
    }
}

/// Every `.rs` file below `package`, the directory `gym/card-year`, in path order; `target` is not entered.
pub fn read_sources(package: &Path) -> Result<Vec<SourceFile>, String> {
    fn walk(dir: &Path, prefix: &str, files: &mut Vec<SourceFile>) -> Result<(), String> {
        let failed = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
        for entry in std::fs::read_dir(dir).map_err(|e| failed(dir, e))? {
            let entry = entry.map_err(|e| failed(dir, e))?;
            let path = entry.path();
            let name = entry.file_name().into_string().map_err(|n| format!("{}: a name that is not UTF-8: {n:?}", dir.display()))?;
            let relative = format!("{prefix}{name}");
            if path.is_dir() {
                if name != "target" {
                    walk(&path, &format!("{relative}/"), files)?;
                }
            } else if name.ends_with(".rs") {
                files.push(SourceFile { path: relative, text: std::fs::read_to_string(&path).map_err(|e| failed(&path, e))? });
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(package, "", &mut files)?;
    files.sort();
    Ok(files)
}

/// A `mod name;` declaration.
struct Declaration {
    /// The inline modules around it.
    within: Vec<String>,
    name: String,
    /// The value of its `#[path]`.
    path: Option<String>,
}

fn declarations(source: &str) -> Vec<Declaration> {
    let tokens: Vec<Token> = Lexer::tokens(source).into_iter().filter(|t| t.kind != Kind::Quoted).collect();
    let is = |i: usize, kind: Kind, text: &str| tokens.get(i).is_some_and(|t| t.kind == kind && t.text == text);
    let mut found = Vec::new();
    // One entry for each open brace: the name of the inline module it opens, if it opens one.
    let mut braces: Vec<Option<String>> = Vec::new();
    let mut path = None;
    let mut i = 0;
    while let Some(token) = tokens.get(i) {
        let name = tokens.get(i + 1).filter(|t| matches!(t.kind, Kind::Word | Kind::RawWord));
        match (token.kind, token.text.as_str(), name) {
            (Kind::Mark, "[", Some(attribute)) if attribute.text == "path" && is(i + 2, Kind::Mark, "=") => {
                path = tokens.get(i + 3).filter(|t| t.kind == Kind::Text).map(|t| t.text.clone());
                i += 3;
            }
            (Kind::Word, "mod", Some(name)) if is(i + 2, Kind::Mark, ";") => {
                found.push(Declaration { within: braces.iter().flatten().cloned().collect(), name: name.text.clone(), path: path.take() });
                i += 2;
            }
            (Kind::Word, "mod", Some(name)) if is(i + 2, Kind::Mark, "{") => {
                braces.push(Some(path.take().unwrap_or_else(|| name.text.clone())));
                i += 2;
            }
            (Kind::Mark, "{", _) => {
                path = None;
                braces.push(None);
            }
            (Kind::Mark, "}", _) => {
                path = None;
                braces.pop();
            }
            (Kind::Mark, ";", _) => path = None,
            _ => {}
        }
        i += 1;
    }
    found
}

/// `path` below `dir`, both relative to the package, with `.` and `..` resolved.
fn join(dir: &str, path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in dir.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

/// Whether Cargo compiles the file as the root of a crate.
fn is_crate_root(path: &str) -> bool {
    let path = path.strip_prefix("oracle/").unwrap_or(path);
    let single = |dir: &str| path.strip_prefix(dir).is_some_and(|file| !file.contains('/'));
    matches!(path, "src/lib.rs" | "src/main.rs" | "build.rs") || ["tests/", "benches/", "examples/", "src/bin/"].into_iter().any(single)
}

/// The files the scan has to have read and that are not among `files`: the crate roots, the module roots of
/// the pipeline, `world` and `proof`, and every file a `mod` declaration of a file read names, by its
/// `#[path]` if it has one. A plain declaration that finds no file gives both paths it could mean.
// @spec NC-GYM-CARD-PROOF-479
pub fn unread(files: &[SourceFile]) -> Vec<String> {
    let declared: Vec<Declared<'_>> = files.iter().map(|f| (f.path.as_str(), declarations(&f.text))).collect();
    unread_among(&declared.iter().collect::<Vec<_>>())
}

/// A file read and its declarations.
type Declared<'a> = (&'a str, Vec<Declaration>);

/// [`unread`] once the files have been taken apart.
fn unread_among(declared: &[&Declared<'_>]) -> Vec<String> {
    let read: BTreeSet<&str> = declared.iter().map(|(path, _)| *path).collect();
    let mut wanted: BTreeSet<String> = ["src/lib.rs", "src/main.rs", "oracle/src/lib.rs"].map(str::to_owned).into();
    wanted.extend(["wire", "ops", "settle", "run", "world", "proof"].map(|m| format!("src/{m}/mod.rs")));

    let parent = |path: &str| path.rsplit_once('/').map_or(String::new(), |(dir, _)| dir.to_owned());
    // The language looks for the modules of these files beside them, and for those of every other file in
    // the directory named after it. A file that a `#[path]` names is one of the former.
    let mut beside: BTreeSet<String> = read.iter().filter(|p| is_crate_root(p) || p.ends_with("/mod.rs")).map(|p| p.to_string()).collect();
    for (file, list) in declared {
        beside.extend(list.iter().filter(|d| d.within.is_empty()).filter_map(|d| d.path.as_ref()).map(|p| join(&parent(file), p)));
    }
    for (file, list) in declared {
        let own = if beside.contains(*file) { parent(file) } else { file.trim_end_matches(".rs").to_owned() };
        for d in list {
            let nested = join(&own, &d.within.join("/"));
            match &d.path {
                Some(path) => {
                    wanted.insert(join(&if d.within.is_empty() { parent(file) } else { nested }, path));
                }
                None => {
                    let either = [join(&nested, &format!("{}.rs", d.name)), join(&nested, &format!("{}/mod.rs", d.name))];
                    if !either.iter().any(|p| read.contains(p.as_str())) {
                        wanted.extend(either);
                    }
                }
            }
        }
    }
    wanted.into_iter().filter(|p| !read.contains(p.as_str())).collect()
}

/// Requires each thing [`PLANTED`] holds to be found in `sample`; the error names what was missed.
// @spec NC-GYM-CARD-PROOF-246
pub fn self_test(sample: &str) -> Result<(), String> {
    let found = scan(sample, Exempt::default());
    let mut missed: Vec<&str> = IDENTIFIERS.into_iter().chain(["unsafe"]).filter(|w| !found.iter().any(|f| f.what == *w)).collect();
    if !found.iter().any(|f| f.what.starts_with(|c: char| c.is_ascii_digit())) {
        missed.push("a floating-point literal");
    }
    if missed.is_empty() {
        Ok(())
    } else {
        Err(format!("the scanner did not find in its planted sample: {}", missed.join(", ")))
    }
}

/// The source scan: the self-test over `sample`, then the completeness of `files`, then every file under its
/// exemption. The error has one line for each find, `gym/card-year/<path>:<line>: <what>` and the rule.
// @spec NC-GYM-CARD-PROOF-242, NC-GYM-CARD-PROOF-245, NC-GYM-CARD-PROOF-246, NC-GYM-CARD-PROOF-479
pub fn check(sample: &str, files: &[SourceFile]) -> Result<(), String> {
    self_test(sample)?;
    let mut failures: Vec<String> = unread(files).into_iter().map(|p| format!("gym/card-year/{p}: not read by the source scan")).collect();
    for file in files {
        for Forbidden { line, what } in scan(&file.text, exemption(&file.path)) {
            let rule = match what.as_str() {
                "unsafe" => "only src/proof/probe.rs, tests/sync-calls.rs and tests/alloc.rs may hold it",
                w if IDENTIFIERS[..CLOCKS].contains(&w) => "no clock outside src/proof/measure.rs",
                w if IDENTIFIERS[CLOCKS..CLOCKS + 3].contains(&w) => "no hash maps; use BTreeMap or BTreeSet",
                _ => "no floating point",
            };
            failures.push(format!("gym/card-year/{}:{line}: `{what}` is forbidden ({rule})", file.path));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Exempt = Exempt { clocks: false, unsafe_code: false, all: false };

    fn package() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    fn whats(source: &str, exempt: Exempt) -> Vec<String> {
        scan(source, exempt).into_iter().map(|f| f.what).collect()
    }

    fn file(path: &str, text: &str) -> SourceFile {
        SourceFile { path: path.to_owned(), text: text.to_owned() }
    }

    /// The smallest set of files that is complete, with `text` in `path` as well.
    fn package_with(path: &str, text: &str) -> Vec<SourceFile> {
        let mut files: Vec<SourceFile> = ["wire", "ops", "settle", "run", "world", "proof"].iter().map(|m| file(&format!("src/{m}/mod.rs"), "")).collect();
        files.extend(["src/lib.rs", "src/main.rs", "oracle/src/lib.rs"].map(|p| file(p, "")));
        files.retain(|f| f.path != path);
        files.push(file(path, text));
        files
    }

    // The scan that guards every file of both packages.
    // @spec NC-GYM-CARD-PROOF-242, NC-GYM-CARD-PROOF-245
    #[test]
    fn no_source_file_of_either_package_holds_anything_the_house_rules_forbid() {
        let files = read_sources(package()).unwrap();
        if let Err(report) = check(PLANTED, &files) {
            panic!("the source scan failed:\n{report}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-246
    #[test]
    fn the_planted_sample_gives_up_every_identifier_a_float_literal_and_an_unsafe_block_at_their_lines() {
        let found: Vec<(usize, String)> = scan(PLANTED, NONE).into_iter().map(|f| (f.line, f.what)).collect();
        let mut expected: Vec<(usize, String)> = IDENTIFIERS.iter().enumerate().map(|(i, id)| (i + 1, id.to_string())).collect();
        expected.push((9, "1.5".to_owned()));
        expected.push((10, "unsafe".to_owned()));
        assert_eq!(found, expected);
        assert_eq!(self_test(PLANTED), Ok(()));
    }

    // @spec NC-GYM-CARD-PROOF-246
    #[test]
    fn a_sample_that_lacks_one_planted_thing_fails_the_scan_before_any_file_is_judged() {
        let lines: Vec<&str> = PLANTED.lines().collect();
        assert_eq!(lines.len(), IDENTIFIERS.len() + 2);
        for skip in 0..lines.len() {
            let sample: String = lines.iter().enumerate().filter(|(i, _)| *i != skip).map(|(_, l)| format!("{l}\n")).collect();
            // The file is dirty too: the report is about the sample alone, so the self-test came first.
            let error = check(&sample, &package_with("src/ops/edge.rs", "fn dirty(x: f64) {}")).unwrap_err();
            let missed = IDENTIFIERS.get(skip).copied().unwrap_or(if skip == IDENTIFIERS.len() { "floating-point" } else { "unsafe" });
            assert!(error.contains(missed), "{missed}: {error}");
            assert!(!error.contains("src/ops/edge.rs"), "{missed}: {error}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn a_find_is_reported_with_its_file_its_line_and_its_identifier() {
        for id in IDENTIFIERS {
            let error = check(PLANTED, &package_with("src/settle/settlement.rs", &format!("// one\n\nuse x::{id};\n"))).unwrap_err();
            assert!(error.contains("gym/card-year/src/settle/settlement.rs:3:") && error.contains(id), "{id}: {error}");
        }
        let two = check(PLANTED, &package_with("oracle/src/lib.rs", "fn a(x: f32) {}\nconst B: R = 2e3;\n")).unwrap_err();
        assert!(two.contains("gym/card-year/oracle/src/lib.rs:1:") && two.contains("f32"), "{two}");
        assert!(two.contains("gym/card-year/oracle/src/lib.rs:2:") && two.contains("2e3"), "every find is listed, not the first alone: {two}");
        assert_eq!(check(PLANTED, &package_with("src/ops/edge.rs", "fn clean() {}\n")), Ok(()));
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn line_comments_are_skipped_and_text_that_only_looks_like_one_is_not() {
        assert_eq!(whats("/// f64\n//! HashMap 1.5\n// unsafe Instant\nlet x = 1; // SystemTime\n", NONE), Vec::<String>::new());
        assert_eq!(whats("let u = \"https://host\"; let m: HashMap;", NONE), ["HashMap"]);
        assert_eq!(whats("let u = r#\"a \" // b\"#; let m: HashSet;", NONE), ["HashSet"]);
        assert_eq!(whats("let q = '\"'; let m: Instant; // f32", NONE), ["Instant"]);
        assert_eq!(whats("let q = \"\\\"//\"; let m: f64;", NONE), ["f64"]);
        assert_eq!(whats("/* a /* // */ */ let m: f32;", NONE), ["f32"]);
        assert_eq!(whats("fn f<'a>(x: &'a u8) {} // f64\nlet y: f64;", NONE), ["f64"]);
        assert_eq!(scan("let s = \"one\ntwo\";\n/* three\nfour */ let m: f64;", NONE), [Forbidden { line: 4, what: "f64".to_owned() }]);
    }

    // Identifiers in strings and block comments count, since only line comments are excepted.
    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn an_identifier_in_a_string_or_a_block_comment_is_found_but_a_number_or_unsafe_there_is_no_code() {
        assert_eq!(whats("let s = \"HashMap\";", NONE), ["HashMap"]);
        assert_eq!(whats("/* SystemTime */", NONE), ["SystemTime"]);
        assert_eq!(whats("let s = \"section 5.1, unsafe\"; /* 2.5 unsafe */", NONE), Vec::<String>::new());
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn an_identifier_is_matched_whole() {
        assert_eq!(whats("struct Instants; let my_f64 = MyHashMap; fn f32x() {} let unsafe_code = 1;", NONE), Vec::<String>::new());
        assert_eq!(whats("std::collections::HashMap::<u8, u8>::new()", NONE), ["HashMap"]);
        assert_eq!(whats("x as f64", NONE), ["f64"]);
        assert_eq!(whats("r#f32", NONE), ["f32"]);
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn every_form_of_a_floating_point_literal_is_found() {
        for literal in ["1.0", "0.5", "1_000.25", "1e5", "1E5", "2.5e-3", "1e+9", "1f64", "1_f32", "2.0f32", "3."] {
            assert_eq!(whats(&format!("let x = {literal};"), NONE), [literal], "{literal}");
        }
        assert_eq!(whats("f(1.)", NONE), ["1."]);
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn integers_ranges_tuple_fields_and_methods_on_integers_are_no_floating_point_literals() {
        for text in ["1", "1_000u64", "0xE5", "0x1e5", "0xf32", "0xE+1", "0b101", "0o17", "0..5", "0..=5", "1..", "t.0", "t.0.1", "t.0 .1", "1.max(2)", "[0u8; 4]", "\"1.5\"", "'1'", "b'1'"] {
            assert_eq!(whats(&format!("let x = {text};"), NONE), Vec::<String>::new(), "{text}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-243
    #[test]
    fn the_file_of_the_module_measure_may_use_the_clocks_and_nothing_else_that_is_forbidden() {
        assert_eq!(exemption("src/proof/measure.rs"), Exempt { clocks: true, ..NONE });
        let mut expected: Vec<String> = IDENTIFIERS[CLOCKS..].iter().map(|s| s.to_string()).collect();
        expected.extend(["1.5".to_owned(), "unsafe".to_owned()]);
        assert_eq!(whats(PLANTED, exemption("src/proof/measure.rs")), expected);
    }

    // @spec NC-GYM-CARD-PROOF-243, NC-GYM-CARD-PROOF-244, NC-GYM-CARD-PROOF-245
    #[test]
    fn exactly_five_files_have_an_exemption_and_only_the_scanner_has_all_of_them() {
        assert_eq!(exemption("src/proof/scan.rs"), Exempt { all: true, ..NONE });
        assert_eq!(scan(PLANTED, exemption("src/proof/scan.rs")), []);
        assert_eq!(exemption("src/proof/probe.rs"), Exempt { unsafe_code: true, ..NONE });
        assert_eq!(exemption("tests/sync-calls.rs"), Exempt { unsafe_code: true, ..NONE });
        assert_eq!(exemption("tests/alloc.rs"), Exempt { unsafe_code: true, ..NONE });
        let files = read_sources(package()).unwrap();
        let exempt: Vec<&str> = files.iter().map(|f| f.path.as_str()).filter(|p| exemption(p) != NONE).collect();
        assert_eq!(exempt, ["src/proof/measure.rs", "src/proof/probe.rs", "src/proof/scan.rs", "tests/alloc.rs", "tests/sync-calls.rs"]);
        for elsewhere in ["src/world/measure.rs", "oracle/src/probe.rs", "oracle/tests/sync-calls.rs", "src/sync-calls.rs", "oracle/tests/alloc.rs", "src/alloc.rs", "tests/scan.rs", "oracle/src/proof/scan.rs", "src/proof/scan/mod.rs"] {
            assert_eq!(exemption(elsewhere), NONE, "{elsewhere}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-245
    #[test]
    fn unsafe_code_is_accepted_in_the_probe_and_the_tests_of_the_sync_calls_and_of_allocations_and_rejected_in_every_other_file() {
        let code = "fn f() { unsafe { g() } }\n";
        for path in ["src/proof/probe.rs", "tests/sync-calls.rs", "tests/alloc.rs"] {
            assert_eq!(check(PLANTED, &package_with(path, code)), Ok(()), "{path}");
        }
        for path in ["src/proof/life.rs", "src/proof/measure.rs", "src/ops/edge.rs", "tests/ops.rs", "oracle/src/lib.rs"] {
            let error = check(PLANTED, &package_with(path, code)).unwrap_err();
            assert!(error.contains(&format!("gym/card-year/{path}:1:")) && error.contains("unsafe"), "{path}: {error}");
        }
        for form in ["unsafe fn f() {}", "unsafe impl Send for X {}", "unsafe extern \"C\" { fn kill(); }"] {
            assert_eq!(whats(form, NONE), ["unsafe"], "{form}");
        }
        assert_eq!(whats(PLANTED, Exempt { unsafe_code: true, ..NONE }).len(), IDENTIFIERS.len() + 1, "the probe may hold nothing else");
    }

    // @spec NC-GYM-CARD-PROOF-479
    #[test]
    fn the_scan_reads_the_sources_and_the_tests_of_both_packages() {
        let files = read_sources(package()).unwrap();
        let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        for needed in ["src/main.rs", "src/lib.rs", "src/proof/scan.rs", "src/world/purchases.rs", "src/ops/edge.rs", "src/settle/settlement.rs", "src/run/start.rs", "src/wire/layout.rs", "tests/proof-matrix.rs", "oracle/src/lib.rs", "oracle/tests/intake.rs"] {
            assert!(paths.contains(&needed), "{needed} was not read: {paths:?}");
        }
        assert!(files.windows(2).all(|w| w[0].path < w[1].path));
        assert_eq!(unread(&files), Vec::<String>::new());
    }

    // @spec NC-GYM-CARD-PROOF-479
    #[test]
    fn a_source_file_that_was_not_read_fails_the_scan_by_name() {
        let files = read_sources(package()).unwrap();
        let covered = ["src/main.rs", "src/lib.rs", "src/proof/", "src/world/", "src/ops/", "src/settle/", "src/run/", "src/wire/", "oracle/src/lib.rs"];
        // Each file is taken apart once; doing it for every file left out takes a debug build many seconds.
        let declared: Vec<Declared<'_>> = files.iter().map(|f| (f.path.as_str(), declarations(&f.text))).collect();
        let mut tried = 0;
        for missing in files.iter().filter(|f| covered.iter().any(|c| f.path.starts_with(c))) {
            let rest: Vec<&Declared<'_>> = declared.iter().filter(|(path, _)| *path != missing.path).collect();
            assert!(unread_among(&rest).contains(&missing.path), "{}", missing.path);
            tried += 1;
        }
        let rest: Vec<SourceFile> = files.iter().filter(|f| f.path != "src/world/purchases.rs").cloned().collect();
        assert!(check(PLANTED, &rest).unwrap_err().contains("gym/card-year/src/world/purchases.rs"));
        assert!(tried > 60, "{tried} files tried");
    }

    // @spec NC-GYM-CARD-PROOF-479
    #[test]
    fn a_directory_without_sources_fails_the_scan() {
        let error = check(PLANTED, &[]).unwrap_err();
        for needed in ["src/main.rs", "src/proof/mod.rs", "src/world/mod.rs", "src/run/mod.rs", "oracle/src/lib.rs"] {
            assert!(error.contains(needed), "{needed}: {error}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-479, NC-GYM-CARD-PROOF-556, NC-GYM-CARD-PROOF-557
    #[test]
    fn a_module_file_is_looked_for_where_its_declaration_puts_it() {
        // (the declaring file, its text, the file it names)
        let cases = [
            ("src/run/x.rs", "#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;", "src/run/x_tests.rs"),
            ("oracle/src/s.rs", "#[path = \"../tests/support/mod.rs\"]\nmod support;", "oracle/tests/support/mod.rs"),
            ("tests/w.rs", "#[path = \"../src/world/expected.rs\"]\npub(crate) mod expected;", "src/world/expected.rs"),
            ("tests/a.rs", "mod support;", "tests/support/mod.rs"),
            ("tests/a.rs", "mod support;", "tests/support.rs"),
            ("src/run/x.rs", "mod inner;", "src/run/x/inner.rs"),
            ("src/run/x.rs", "mod tests { mod deep; }", "src/run/x/tests/deep.rs"),
        ];
        for (path, text, target) in cases {
            let mut files = package_with(path, text);
            assert!(unread(&files).contains(&target.to_owned()), "{path} names {target}: {:?}", unread(&files));
            assert!(check(PLANTED, &files).unwrap_err().contains(target), "{target}");
            files.push(file(target, ""));
            assert_eq!(unread(&files), Vec::<String>::new(), "{path} finds {target}");
        }
        // A file that a `#[path]` names has its own modules beside it.
        let mut files = package_with("tests/a.rs", "#[path = \"a/one.rs\"]\nmod one;");
        files.extend([file("tests/a/one.rs", "mod two;"), file("tests/a/two.rs", "")]);
        assert_eq!(unread(&files), Vec::<String>::new());
    }

    // @spec NC-GYM-CARD-PROOF-479
    #[test]
    fn a_module_that_is_only_mentioned_or_is_inline_names_no_file() {
        for text in ["const T: [&str; 1] = [\"mod a;\"];", "// mod a;\n/* mod a; */", "let t = r#\"mod a;\"#;", "mod a { fn f() {} }"] {
            assert_eq!(unread(&package_with("oracle/tests/intake.rs", text)), Vec::<String>::new(), "{text}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn every_rust_file_at_any_depth_is_read_and_nothing_else() {
        let root = package().join("../../target/tmp").join(format!("proof-matrix-read-sources-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let rust = ["build.rs", "oracle/tests/s/mod.rs", "src/a/b/c.rs", "tests/x/y.rs"];
        for path in rust.into_iter().chain(["target/z.rs", "notes.txt"]) {
            std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            std::fs::write(root.join(path), path).unwrap();
        }
        let files = read_sources(&root).unwrap();
        assert_eq!(files, rust.map(|p| file(p, p)));
        assert!(read_sources(&root.join("missing")).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn a_float_beside_a_range_or_in_an_odd_form_is_found_and_a_field_is_not() {
        assert_eq!(whats("0..1.5", NONE), ["1.5"]);
        assert_eq!(whats("..2.5", NONE), ["2.5"]);
        assert_eq!(whats("..=2.5", NONE), ["2.5"]);
        assert_eq!(whats("1.0..2.0", NONE), ["1.0", "2.0"]);
        assert_eq!(whats("1e_5", NONE), ["1e_5"]);
        for text in ["x1.0", "a.0..1", "a.0.1..a.1.0"] {
            assert_eq!(whats(text, NONE), Vec::<String>::new(), "{text}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-242, NC-GYM-CARD-PROOF-245
    #[test]
    fn code_after_any_kind_of_string_or_character_is_still_scanned() {
        let strings = ["r\"C:\\\"", "r\"\\\"", "br\"\\\"", "cr\"\\\"", "br#\"x \" y\"#", "cr#\"x \" y\"#", "br#\"a\"b\"#", "r##\"a\"# b\"##", "b\"\\\"\"", "c\"\\\\\"", "\"src/*.rs\"", "\"//\""];
        let characters = ["'\\''", "'\"'", "'\\\\'", "b'\"'", "b'\\''", "'\\u{22}'", "'/'"];
        for literal in strings.into_iter().chain(characters) {
            let source = format!("let a = [{literal}, '\"', \"\"]; unsafe {{ g(1.5) }}; let c = \"//\"; let d: f64;");
            assert_eq!(whats(&source, NONE), ["unsafe", "1.5", "f64"], "{source}");
        }
        assert_eq!(whats("['\\'', '\"', 'x']; unsafe { g() }", NONE), ["unsafe"]);
        assert_eq!(whats("// don't \"\nlet a = 1.5;", NONE), ["1.5"]);
        assert_eq!(whats("// a /* b\nlet a = 1.5;", NONE), ["1.5"]);
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn a_string_continued_on_the_next_line_keeps_the_line_numbers_right() {
        assert_eq!(scan("let a = \"x\\\ny\";\nlet b = 1.5;", NONE), [Forbidden { line: 3, what: "1.5".to_owned() }]);
    }

    // @spec NC-GYM-CARD-PROOF-245
    #[test]
    fn an_unsafe_attribute_counts_as_unsafe_code_and_a_raw_identifier_does_not() {
        for text in ["#[unsafe(no_mangle)] fn f() {}", "unsafe{ g() }", "unsafe\n{ g() }"] {
            assert_eq!(whats(text, NONE), ["unsafe"], "{text}");
        }
        assert_eq!(whats("let r#unsafe = 1;", NONE), Vec::<String>::new());
    }

    // @spec NC-GYM-CARD-PROOF-243
    #[test]
    fn the_whole_scan_accepts_a_clock_in_measure_and_nowhere_else() {
        let clock = "use std::time::SystemTime;";
        assert_eq!(check(PLANTED, &package_with("src/proof/measure.rs", clock)), Ok(()));
        assert!(check(PLANTED, &package_with("src/proof/life.rs", clock)).unwrap_err().contains("gym/card-year/src/proof/life.rs:1:"));
        assert!(check(PLANTED, &package_with("src/proof/measure.rs", "use std::collections::HashMap;")).is_err());
    }
}
