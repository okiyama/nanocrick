// lane: world-mutate
//! Tests of `manifest_for_edited`.

use super::*;
use crate::world::files::{OsFiles, OutFile};
use crate::world::mutate::fixture::*;
use crate::world::{Derivation, Kind, MutationRequest, RecordCounts};
use std::cell::Cell;
use std::io;
use std::rc::Rc;

fn facts_of(bytes: &[u8]) -> FileFacts {
    FileFacts { bytes: bytes.len() as u64, sha256: sha256(bytes) }
}

fn describe(base: &Manifest, label: &str, counts: RecordCountChoice, stream: &[u8]) -> Result<Manifest, WorldError> {
    describe_edited(base, label, counts, facts_of(stream), &mut &stream[..])
}

fn mutated(base: &Manifest) -> Manifest {
    let mut m = base.clone();
    m.derivation = Derivation::Mutated {
        base_ingress_sha256: [9; 32],
        request: MutationRequest { seed: 1, kinds: vec![("drop_leg".to_string(), 1)] },
        applied: vec![crate::world::Applied { kind: "drop_leg".to_string(), application: 0, position: 5 }],
    };
    m
}

fn edited(base: &Manifest) -> Manifest {
    let mut m = base.clone();
    m.derivation =
        Derivation::Edited { base_ingress_sha256: [9; 32], base_kind: Kind::WellFormed, label: "cut".to_string() };
    m
}

/// The small stream cut in the middle of a record, after 20 complete ones.
fn cut(base: &Base) -> Vec<u8> {
    file_bytes(&base.records)[..20 * 128 + 57].to_vec()
}

// @spec NC-GYM-CARD-WORLD-186, NC-GYM-CARD-WORLD-187, NC-GYM-CARD-WORLD-190, NC-GYM-CARD-WORLD-193, NC-GYM-CARD-WORLD-194
#[test]
fn an_edited_manifest_is_the_bases_with_the_files_length_and_hash_and_three_further_lines() {
    let base = small();
    let stream = cut(&base);
    for (from, base_kind) in [(base.manifest.clone(), Kind::WellFormed), (mutated(&base.manifest), Kind::Mutated)] {
        let found = describe(&from, "cut-20", RecordCountChoice::Base, &stream).expect("described");
        let expected = Manifest {
            ingress_bytes: 2_617,
            ingress_sha256: sha256(&stream),
            derivation: Derivation::Edited {
                base_ingress_sha256: from.ingress_sha256,
                base_kind,
                label: "cut-20".to_string(),
            },
            ..from
        };
        assert_eq!(found, expected);
    }
}

// @spec NC-GYM-CARD-WORLD-191, NC-GYM-CARD-WORLD-192, NC-GYM-CARD-WORLD-193, NC-GYM-CARD-WORLD-194
#[test]
fn file_counts_take_every_complete_record_by_status_then_by_category_whatever_its_crc() {
    let base = small();
    let mut records = base.records[..20].to_vec();
    // Without resealing: an AUTH_DECIDE becomes a TICK by status; a TICK with a damaged status and category 0
    // is no kind; categories 0, 5 and 65,535 are none either; a CLEARING with a bad status stays one.
    records[5].status_flag = 0xFC;
    records[13].status_flag = 0xFB;
    records[6].category_code = 0;
    records[7].category_code = 5;
    records[8].category_code = 65_535;
    records[15].status_flag = 0xEE;
    records[0].status_flag = 0xFE;
    records[1].status_flag = 0xFF;
    let mut stream = file_bytes(&records);
    stream.extend([0xFC; 127]);
    let found = describe(&base.manifest, "damage", RecordCountChoice::File, &stream).expect("described");
    // Of the 20: openings 0 to 2; TICKs 3, 13, 14, 19; CHECKPOINT 4; four requests in w0 and one at 16;
    // clearings 15 and 18.
    let expected = RecordCounts {
        total: 20,
        account_open: 1,
        auth_decide: 3,
        auth_record: 3,
        clearing: 2,
        tick: 4,
        checkpoint: 2,
        end_of_stream: 1,
        other: 4,
    };
    assert_eq!(found.records, expected);
    assert_eq!(found.ingress_bytes, 20 * 128 + 127);
    assert_eq!(found.world, base.manifest.world);
}

// @spec NC-GYM-CARD-WORLD-192
#[test]
fn an_empty_edited_stream_counts_nothing() {
    let base = small();
    let found = describe(&base.manifest, "empty", RecordCountChoice::File, &[]).expect("described");
    assert_eq!((found.records, found.ingress_bytes), (RecordCounts::default(), 0));
}

fn bad_labels() -> Vec<String> {
    let mut bad: Vec<String> =
        ["", "Cut", "cut_20", "cut 20", "cut\n", "cut.", "caf\u{e9}", "a/b"].iter().map(|s| s.to_string()).collect();
    bad.push("a".repeat(65));
    bad
}

// @spec NC-GYM-CARD-WORLD-195, NC-GYM-CARD-WORLD-196, NC-GYM-CARD-WORLD-233
#[test]
fn a_bad_label_is_refused_with_64_before_an_edited_base_is_with_65() {
    let base = small();
    let stream = cut(&base);
    let exit = |base: &Manifest, label: &str| {
        describe(base, label, RecordCountChoice::Base, &stream).expect_err("a refusal").exit
    };
    for label in bad_labels() {
        assert_eq!(exit(&base.manifest, &label), 64, "{label:?}");
        assert_eq!(exit(&edited(&base.manifest), &label), 64, "{label:?} and an edited base");
    }
    assert_eq!(exit(&edited(&base.manifest), "cut"), 65);
    for label in ["a", "-", "0", &"z9-".repeat(21), &"a".repeat(64)] {
        describe(&base.manifest, label, RecordCountChoice::Base, &stream).expect("a good label");
    }
}

// @spec NC-GYM-CARD-WORLD-186, NC-GYM-CARD-WORLD-187, NC-GYM-CARD-WORLD-188, NC-GYM-CARD-WORLD-189
#[test]
#[ignore = "needs lane world-params"]
fn the_manifest_is_written_beside_the_stream_and_replaces_an_older_one() {
    let base = small();
    let dir = scratch("edited-writes");
    let stream = cut(&base);
    std::fs::write(dir.join("ingress.bin"), &stream).expect("stream");
    for older in [None, Some("anything at all")] {
        if let Some(text) = older {
            std::fs::write(dir.join("ingress.manifest"), text).expect("an older manifest");
        }
        let from = mutated(&base.manifest);
        let found = manifest_for_edited(&from, &dir, "cut-20", RecordCountChoice::File).expect("described");
        assert_eq!(Ok(&found), describe(&from, "cut-20", RecordCountChoice::File, &stream).as_ref());
        let text = std::fs::read(dir.join("ingress.manifest")).expect("the manifest");
        assert_eq!(text, found.to_bytes());
        let text = String::from_utf8(text).expect("ASCII");
        let hex = |sha: [u8; 32]| sha.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let tail = format!(
            "\ningress_sha256 = {}\nbase_ingress_sha256 = {}\nbase_kind = mutated\nedit = cut-20\n",
            hex(sha256(&stream)),
            hex(from.ingress_sha256)
        );
        assert!(text.contains("\nkind = edited\n") && text.ends_with(&tail), "{text}");
        assert_eq!(std::fs::read(dir.join("ingress.bin")).expect("the stream"), stream);
        assert_eq!(std::fs::read_dir(&dir).expect("directory").count(), 2, "no temporary file stays");
    }
}

// @spec NC-GYM-CARD-WORLD-197, NC-GYM-CARD-WORLD-233
#[test]
fn a_refused_label_or_base_changes_no_file() {
    let base = small();
    let dir = scratch("edited-refused");
    std::fs::write(dir.join("ingress.bin"), cut(&base)).expect("stream");
    std::fs::write(dir.join("ingress.manifest"), "older").expect("an older manifest");
    let before = snapshot(&dir);
    let refused = |base: &Manifest, dir: &Path, label: &str| {
        manifest_for_edited(base, dir, label, RecordCountChoice::File).expect_err("a refusal").exit
    };
    assert_eq!(refused(&base.manifest, &dir, "No"), 64);
    assert_eq!(refused(&edited(&base.manifest), &dir, "No"), 64);
    assert_eq!(refused(&edited(&base.manifest), &dir, "cut"), 65);
    // The base is judged before the stream is looked for.
    assert_eq!(refused(&edited(&base.manifest), &dir.join("missing"), "cut"), 65);
    assert_eq!(snapshot(&dir), before);
}

/// The file system, whose `fail_at`-th operation (from 0; writes and syncs included) fails.
struct FailingFiles {
    inner: OsFiles,
    left: Rc<Cell<u32>>,
    renamed: bool,
}

struct FailingOut {
    inner: Box<dyn OutFile>,
    left: Rc<Cell<u32>>,
}

fn step(left: &Cell<u32>) -> io::Result<()> {
    if left.get() == 0 {
        // Only this one operation fails, so the clean-up after it can work.
        left.set(u32::MAX);
        return Err(io::Error::other("an injected failure"));
    }
    left.set(left.get() - 1);
    Ok(())
}

impl io::Write for FailingOut {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        step(&self.left)?;
        self.inner.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl OutFile for FailingOut {
    fn sync(&mut self) -> io::Result<()> {
        step(&self.left)?;
        self.inner.sync()
    }
}

impl Files for FailingFiles {
    fn create_dir(&mut self, dir: &Path) -> io::Result<()> {
        step(&self.left)?;
        self.inner.create_dir(dir)
    }
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn OutFile>> {
        step(&self.left)?;
        Ok(Box::new(FailingOut { inner: self.inner.create(path)?, left: self.left.clone() }))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        step(&self.left)?;
        self.inner.rename(from, to)?;
        self.renamed = true;
        Ok(())
    }
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        step(&self.left)?;
        self.inner.sync_dir(dir)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        self.inner.remove(path)
    }
}

// @spec NC-GYM-CARD-WORLD-234
#[test]
#[ignore = "needs lane world-params"]
fn a_failure_before_the_rename_keeps_the_older_manifest_and_leaves_no_temporary_file() {
    let base = small();
    let dir = scratch("edited-fails");
    std::fs::write(dir.join("ingress.bin"), cut(&base)).expect("stream");
    std::fs::write(dir.join("ingress.manifest"), "older").expect("an older manifest");
    let before = snapshot(&dir);
    let mut failures = 0;
    for fail_at in 0..100 {
        let mut files = FailingFiles { inner: OsFiles, left: Rc::new(Cell::new(fail_at)), renamed: false };
        let result = manifest_for_edited_with(&mut files, &base.manifest, &dir, "cut", RecordCountChoice::File);
        if files.renamed {
            break;
        }
        assert_eq!(result.expect_err("the injected failure").exit, 74);
        assert_eq!(snapshot(&dir), before, "operation {fail_at}");
        failures += 1;
    }
    assert!(failures >= 4, "create, write, sync and rename fail before the new name stands; {failures} did");
}
