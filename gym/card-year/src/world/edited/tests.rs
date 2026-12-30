// lane: world-mutate
//! Tests of `manifest_for_edited`.

use super::*;
use crate::world::mutate::fixture::*;
use crate::world::{Derivation, Kind, MutationRequest, RecordCounts};
use std::io;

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
        payment: 0,
        limit_set: 0,
        tick: 4,
        checkpoint: 2,
        end_of_stream: 1,
        other: 4,
    };
    assert_eq!(found.records, expected);
    assert_eq!(found.ingress_bytes, 20 * 128 + 127);
    assert_eq!(found.world, base.manifest.world);
}

/// Gives 1 to 100 bytes at a time.
struct ShortReads<'a>(&'a [u8], usize);

impl Read for ShortReads<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.1 = self.1 % 100 + 1;
        let n = self.1.min(buf.len()).min(self.0.len());
        buf[..n].copy_from_slice(&self.0[..n]);
        self.0 = &self.0[n..];
        Ok(n)
    }
}

// @spec NC-GYM-CARD-WORLD-191, NC-GYM-CARD-WORLD-192
#[test]
fn file_counts_do_not_depend_on_how_many_bytes_a_read_returns() {
    let base = small();
    let stream = cut(&base);
    let whole = describe(&base.manifest, "cut", RecordCountChoice::File, &stream);
    let mut reader = ShortReads(&stream, 0);
    let found = describe_edited(&base.manifest, "cut", RecordCountChoice::File, facts_of(&stream), &mut reader);
    assert_eq!(found, whole);
    assert_eq!(found.expect("described").records.total, 20);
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
        let (lines, last) = text.split_at(text.rfind("identity = ").expect("a line identity"));
        assert!(text.contains("\nkind = edited\n") && lines.ends_with(&tail) && last.lines().count() == 1, "{text}");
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

// @spec NC-GYM-CARD-WORLD-234
#[test]
fn a_failure_before_the_rename_keeps_the_older_manifest_and_leaves_no_temporary_file() {
    let base = small();
    let dir = scratch("edited-fails");
    std::fs::write(dir.join("ingress.bin"), cut(&base)).expect("stream");
    std::fs::write(dir.join("ingress.manifest"), "older").expect("an older manifest");
    let before = snapshot(&dir);
    let mut failures = 0;
    for fail_at in 0..100 {
        let mut files = SeamFiles::failing_at(fail_at);
        let result = manifest_for_edited_with(&mut files, &base.manifest, &dir, "cut", RecordCountChoice::File);
        if files.log().iter().any(|step| step.starts_with("rename")) {
            break;
        }
        assert_eq!(result.expect_err("the injected failure").exit, 74);
        assert_eq!(snapshot(&dir), before, "operation {fail_at}");
        failures += 1;
    }
    assert!(failures >= 4, "create, write, sync and rename fail before the new name stands; {failures} did");
}

// @spec NC-GYM-CARD-WORLD-234
#[test]
fn a_missing_or_unreadable_stream_keeps_the_older_manifest() {
    let base = small();
    let dir = scratch("edited-no-stream");
    std::fs::write(dir.join("ingress.manifest"), "older").expect("an older manifest");
    let exit = || manifest_for_edited(&base.manifest, &dir, "cut", RecordCountChoice::Base).expect_err("a refusal").exit;
    let before = snapshot(&dir);
    assert_eq!(exit(), 66);
    assert_eq!(snapshot(&dir), before);
    std::fs::create_dir(dir.join("ingress.bin")).expect("a directory in the stream's place");
    let before = snapshot(&dir);
    assert_eq!(exit(), 74);
    assert_eq!(snapshot(&dir), before);
}

// @spec NC-GYM-CARD-WORLD-191, NC-GYM-CARD-WORLD-192, NC-GYM-CARD-WORLD-194
#[test]
fn file_counts_of_a_version_2_3_or_4_base_take_code_5_for_a_payment_and_6_for_no_kind() {
    for base in [paid(), at_version_3(paid()), at_version_4(paid())] {
        counts_payments(&base);
    }
}

fn counts_payments(base: &Base) {
    // Of the 23 records before the cut: payments 13, 16, 17 and 22. Without resealing, a CLEARING becomes a
    // payment, a payment a record of no kind, and a payment with a bad status stays one.
    let mut records = base.records[..23].to_vec();
    records[10].category_code = 5;
    records[13].category_code = 6;
    records[16].status_flag = 0xEE;
    let found = describe(&base.manifest, "damage", RecordCountChoice::File, &file_bytes(&records)).expect("described");
    let expected = RecordCounts {
        total: 23,
        account_open: 3,
        auth_decide: 3,
        auth_record: 3,
        clearing: 1,
        payment: 4,
        limit_set: 0,
        tick: 5,
        checkpoint: 3,
        end_of_stream: 0,
        other: 1,
    };
    assert_eq!(found.records, expected);
}

// @spec NC-GYM-CARD-WORLD-440, NC-GYM-CARD-WORLD-435
#[test]
fn file_counts_of_a_version_5_base_take_code_6_for_a_limit_whatever_its_crc_and_7_for_no_kind() {
    let base = limited();
    // Of the 24 records before the cut: limits 7 and 10, the payment 17, clearings 12 and 21. Without resealing, a CLEARING
    // becomes a limit, a limit a record of no kind, another limit a TICK by its status, and a payment a limit with a bad status.
    let mut records = base.records[..24].to_vec();
    records[12].category_code = 6;
    records[7].category_code = 7;
    records[10].status_flag = 0xFC;
    (records[17].category_code, records[17].status_flag) = (6, 0xEE);
    let found = describe(&base.manifest, "damage", RecordCountChoice::File, &file_bytes(&records)).expect("described");
    let expected = RecordCounts {
        total: 24,
        account_open: 3,
        auth_decide: 4,
        auth_record: 4,
        clearing: 1,
        payment: 0,
        limit_set: 2,
        tick: 6,
        checkpoint: 3,
        end_of_stream: 0,
        other: 1,
    };
    assert_eq!(found.records, expected);
    // The same bytes beside a manifest of version 4: a limit is of no kind there.
    let mut four = at_version_4(paid()).manifest;
    four.params.accounts = base.manifest.params.accounts;
    let found = describe(&four, "damage", RecordCountChoice::File, &file_bytes(&records)).expect("described");
    assert_eq!(found.records, RecordCounts { limit_set: 0, other: 3, ..expected });
}

// @spec NC-GYM-CARD-WORLD-190, NC-GYM-CARD-WORLD-194, NC-GYM-CARD-WORLD-364, NC-GYM-CARD-WORLD-394, NC-GYM-CARD-WORLD-447
#[test]
fn an_edited_manifest_of_a_version_2_to_5_base_copies_every_count_of_the_world_and_the_parameters() {
    let base = paid();
    let stream = cut(&base);
    let (three, four, five) = (at_version_3(paid()).manifest, at_version_4(paid()).manifest, at_version_5(paid()).manifest);
    for from in [&base.manifest, &three, &four, &five].into_iter().flat_map(|of| [of.clone(), mutated(of)]) {
        let found = describe(&from, "cut-20", RecordCountChoice::Base, &stream).expect("described");
        assert_eq!((found.world.payments, found.world.payments_beyond_range), (9, 2));
        assert_eq!((found.world, found.records, found.params), (from.world, from.records, from.params));
    }
}

// @spec NC-GYM-CARD-WORLD-236
#[test]
fn a_directory_sync_that_fails_after_the_rename_removes_the_manifest_that_was_written() {
    let base = small();
    for older in [None, Some("older")] {
        let dir = scratch("edited-sync-fails");
        std::fs::write(dir.join("ingress.bin"), cut(&base)).expect("stream");
        let before = snapshot(&dir);
        if let Some(text) = older {
            std::fs::write(dir.join("ingress.manifest"), text).expect("an older manifest");
        }
        // The directory sync is the first operation after the rename: count the operations up to it.
        let run = |fail_at| {
            let mut files = SeamFiles::failing_at(fail_at);
            let result = manifest_for_edited_with(&mut files, &base.manifest, &dir, "cut", RecordCountChoice::File);
            (result, files.log())
        };
        let renamed = |log: &[String]| log.last().is_some_and(|step| step.starts_with("rename"));
        let result = (0..100).map(run).find(|(_, log)| renamed(log)).expect("a failure right after the rename").0;
        assert_eq!(result.expect_err("the injected failure").exit, 74);
        assert_eq!(snapshot(&dir), before, "neither the new manifest nor {older:?} stays, and the stream is untouched");
    }
}

// @spec NC-GYM-CARD-WORLD-186, NC-GYM-CARD-WORLD-191, NC-GYM-CARD-WORLD-194, NC-GYM-CARD-WORLD-364, NC-GYM-CARD-WORLD-394, NC-GYM-CARD-WORLD-447
#[test]
fn an_edited_manifest_of_a_version_2_to_5_base_is_written_beside_the_stream_and_read_again() {
    for base in [paid(), at_version_3(paid()), at_version_4(paid()), at_version_5(paid())] {
        is_written_and_read_again(&base);
    }
    let text = std::fs::read_to_string(scratch_path("edited-version-3").join("ingress.manifest")).expect("the manifest");
    assert!(text.contains("\nlate_fee_first = 2345\nlate_fee_repeat = 1234\n"), "{text}");
    let text = std::fs::read_to_string(scratch_path("edited-version-4").join("ingress.manifest")).expect("the manifest");
    assert!(text.contains("\nhold_days = 2\nuncleared_permille = 333\n") && text.contains("\napprovals_never_cleared = 5\n"), "{text}");
    let text = std::fs::read_to_string(scratch_path("edited-version-5").join("ingress.manifest")).expect("the manifest");
    assert!(text.contains("\nrequest_limit_permille = 321\nrequest_limit_min = 9\nrequest_limit_max = 41\n") && text.contains("\nlimits_beyond_range = 4\n"), "{text}");
}

fn is_written_and_read_again(base: &Base) {
    let dir = scratch(&format!("edited-version-{}", base.manifest.rules_version()));
    std::fs::write(dir.join("ingress.bin"), cut(base)).expect("stream");
    let written = manifest_for_edited(&base.manifest, &dir, "cut-20", RecordCountChoice::File).expect("described");
    // Of the 20 records before the cut: payments 13, 16 and 17.
    assert_eq!((written.records.total, written.records.payment, written.records.other), (20, 3, 0));
    assert_eq!((written.world.payments, written.world.payments_beyond_range), (9, 2));
    assert_eq!(Manifest::read(&dir.join("ingress.manifest")), Ok(written));
}
