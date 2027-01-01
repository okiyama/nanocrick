// lane: proof-core
//! The digest, `epochs.tsv`, images, locks and removals, on files made by hand: what needs no other lane.
use crate::support::*;
use nanocrick::savepoint;
use nc_gym_card::proof::digest::{dead_letter_reasons, digest, PaymentCounts, SinkSummary, StateCounts, Summary, VERSION_LINE};
use nc_gym_card::proof::epochs::{EpochLine, Epochs, EpochsWriter, LifeLine, Mark};
use nc_gym_card::proof::export_cmd::{write_whole, Step};
use nc_gym_card::proof::image::{between_two_readings, check_ingress, export_bytes, newest, Image};
use nc_gym_card::proof::rundir::{self, DirOps};
use nc_gym_card::run::ResumePoint;
use nc_gym_card::world::Derivation;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

// @spec NC-GYM-CARD-PROOF-036
#[test]
fn the_digest_of_three_byte_strings_is_the_known_one() {
    assert_eq!(VERSION_LINE.len(), 29);
    // Computed with another SHA-256 from the formula of proof-design §4.
    for (egress, dlq, export, want) in [
        (&b""[..], &b""[..], &b""[..], "bc5fd316e41d55239dcb46bfaffb414e1d61e8d90f0c52a2b11b6ff15bce4c6b"),
        (b"egress", b"dlq", b"export", "b49a8b320342ca16609de4184197ad5b5c06302d25abe6441e237a4c4d0bd69e"),
        // One byte moved from the second file to the first.
        (b"egressd", b"lq", b"export", "2936910ab8f8e6a8671cb944a12a12b4b76031af60f818384eae6b411f296957"),
        // A length above one byte.
        (&[0; 300], b"", b"\xff", "67f01e8d86aa777a188ae509524017df4e04ff72609ddcf8f7dbf0905467eb46"),
    ] {
        assert_eq!(hex(&digest(egress, dlq, export)), want);
    }
}

fn example() -> Summary {
    Summary {
        identity: [0x1a; 32],
        rules_version: 1,
        records: 1_403,
        barriers: 9,
        ticks: 49,
        resume: ResumePoint { resumed: false, epoch: 0, first_record: 0 },
        counts: StateCounts {
            responses: vec![("NONE", 1), ("APPROVED", 20), ("DECLINED_FUNDS", 3), ("DECLINED_NOT_OPEN", 0), ("DECLINED_NO_ROUTE", 0), ("UNLOGGED", 2)],
            states: vec![("PENDING", 1), ("OPEN", 9), ("CLEARED", 11), ("DECLINED", 5)],
            flags: vec![("NO_APPROVAL", 0), ("OVER_CLEARED", 4)],
            statements: 6,
            posted: -120,
            held: 4_500,
            payments: None,
            fees: None,
            recon_breaks: 7,
            ticks_ignored: 8,
        },
        egress: SinkSummary { records: 20, sha256: [0x2b; 32] },
        dlq: SinkSummary { records: 5, sha256: [0x3c; 32] },
        reasons: (1..=11).map(|r| (r, if r == 4 { 5 } else { 0 })).collect(),
        export_epoch: 12,
        export_bytes: 110_592,
        export_sha256: [0x4d; 32],
        checked: None,
        skipped: Vec::new(),
        kept: None,
        digest: [0x5e; 32],
    }
}

// Every line in full, so a wrong label, order, separator, name or number fails.
// @spec NC-GYM-CARD-PROOF-037, NC-GYM-CARD-PROOF-038, NC-GYM-CARD-PROOF-039, NC-GYM-CARD-PROOF-040, NC-GYM-CARD-PROOF-041
// @spec NC-GYM-CARD-PROOF-042, NC-GYM-CARD-PROOF-427, NC-GYM-CARD-PROOF-428, NC-GYM-CARD-PROOF-581, NC-GYM-CARD-PROOF-702
#[test]
fn the_text_of_a_run_has_the_lines_of_the_design_in_their_order_and_form() {
    let id = |byte: &str| byte.repeat(32);
    let head = format!("identity   {}\nstream     1403 records, 9 epochs, 49 ticks\n", id("1a"));
    let middle = [
        "responses  NONE:1 APPROVED:20 DECLINED_FUNDS:3 DECLINED_NOT_OPEN:0 DECLINED_NO_ROUTE:0 UNLOGGED:2\n",
        "states     PENDING:1 OPEN:9 CLEARED:11 DECLINED:5\n",
        "flags      NO_APPROVAL:0 OVER_CLEARED:4\n",
        "statements 6 cut\n",
        "balances   -120 posted, 4500 held\n",
        "world      recon_breaks:7 ticks_ignored:8\n",
    ]
    .concat();
    let sinks = format!(
        "egress     20 records  {}\ndlq        5 records  {}  1:0 2:0 3:0 4:5 5:0 6:0 7:0 8:0 9:0 10:0 11:0\nexport     epoch 12, 110592 bytes  {}\n",
        id("2b"),
        id("3c"),
        id("4d")
    );
    let last = format!("digest     {}\n", id("5e"));

    let fresh = example();
    assert_eq!(fresh.counts.render(), middle);
    assert_eq!(fresh.render(), format!("{head}start      fresh\n{middle}{sinks}{last}"));

    let resumed = Summary { resume: ResumePoint { resumed: true, epoch: 11, first_record: 812 }, ..example() };
    assert_eq!(resumed.render(), format!("{head}start      resumed from epoch 11 at record 812\n{middle}{sinks}{last}"));

    let asked = Summary { checked: Some(9), kept: Some((2, 3)), ..example() };
    let extra = "checked    9 of 9 epochs\nkept       2 of 3 images\n";
    assert_eq!(asked.render(), format!("{head}start      fresh\n{middle}{sinks}{extra}{last}"));
    let skipped = Summary { skipped: vec![("V14".into(), 3), ("V18".into(), 0)], ..asked };
    let extra = extra.replace("kept ", "skipped    V14 (evaluated at 3), V18 (evaluated at 0)\nkept ");
    assert_eq!(skipped.render(), format!("{head}start      fresh\n{middle}{sinks}{extra}{last}"));
    let incomplete = Summary { checked: Some(4), ..example() };
    assert!(incomplete.render().contains("\nchecked    4 of 9 epochs incomplete, exit 2\ndigest"), "{}", incomplete.render());
}

// The text of version 1 with three lines more, each at its place.
// @spec NC-GYM-CARD-PROOF-582, NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584
#[test]
fn the_text_of_a_run_of_rules_version_2_has_three_lines_more_at_their_places() {
    let payments = PaymentCounts { credited: -700, waiting: 4_294_967_301, due: 8_000_000_000, missed: 3 };
    let two = Summary { rules_version: 2, counts: StateCounts { payments: Some(payments), ..example().counts }, ..example() };
    let one = example().render();
    let mut want: Vec<&str> = one.lines().collect();
    let at = |lines: &[&str], label: &str| lines.iter().position(|l| l.split(' ').next() == Some(label)).unwrap();
    want.insert(at(&want, "identity") + 1, "rules      2");
    let world = at(&want, "world");
    want.splice(world..world, ["payments   -700 credited, 4294967301 waiting", "minimums   8000000000 due, 3 missed"]);
    assert_eq!(two.render(), want.join("\n") + "\n");
}

// @spec NC-GYM-CARD-PROOF-041, NC-GYM-CARD-PROOF-044
#[test]
fn a_sink_is_counted_and_hashed_and_dead_letters_are_counted_by_reason_whatever_their_crc() {
    let mut letters = records(&[0; 128 * 6]);
    for (letter, reason) in letters.iter_mut().zip([4, 11, 4, 1, 14, 4]) {
        letter.dlq_reason = reason;
        letter.record_flags = 1;
        letter.record_crc32 = 0xDEAD_BEEF;
    }
    let bytes = bytes_of(&letters);
    assert_eq!(SinkSummary::of(&bytes), SinkSummary { records: 6, sha256: sha256(&bytes) });
    assert_eq!(SinkSummary::of(&[]), SinkSummary { records: 0, sha256: sha256(&[]) });
    let mut want: Vec<(u16, u64)> = (1..=11).map(|r| (r, 0)).collect();
    (want[0].1, want[3].1, want[10].1) = (1, 3, 1);
    assert_eq!(dead_letter_reasons(&[]), (1..=11).map(|r| (r, 0)).collect::<Vec<_>>());
    want.push((14, 1));
    assert_eq!(dead_letter_reasons(&bytes), want, "a reason the rules do not know is shown, not hidden");
}

// ---- epochs.tsv ----

fn tsv(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("epochs.tsv")).unwrap()
}

// @spec NC-GYM-CARD-PROOF-022, NC-GYM-CARD-PROOF-027
#[test]
fn the_appender_begins_an_empty_file_with_its_format_and_cuts_a_partial_last_line() {
    let whole = format!("format 1\nlife\t0\t0\t0\n{}", epoch_text("closed", 0, 1));
    for (name, before, after) in [
        ("absent", None, "format 1\n".to_owned()),
        ("empty", Some(String::new()), "format 1\n".to_owned()),
        ("only a partial line", Some("format".to_owned()), "format 1\n".to_owned()),
        ("a whole first line without its newline", Some("format 1".to_owned()), "format 1\n".to_owned()),
        ("whole", Some(whole.clone()), whole.clone()),
        ("partial last line", Some(format!("{whole}epoch\tclosed\t0\t2\t2")), whole.clone()),
        ("partial last line that looks whole", Some(format!("{whole}life\t1\t1\t10")), whole.clone()),
    ] {
        let dir = scratch("tsv-open");
        if let Some(text) = before {
            std::fs::write(dir.join("epochs.tsv"), text).unwrap();
        }
        let mut w = EpochsWriter::open(&dir).unwrap();
        assert_eq!(tsv(&dir), after, "{name}");
        w.life(&LifeLine { life: 1, epoch_id: 1, ingress: 10 }, None).unwrap();
        assert_eq!(tsv(&dir), format!("{after}life\t1\t1\t10\n"), "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-025, NC-GYM-CARD-PROOF-026
#[test]
fn life_and_epoch_lines_have_the_form_of_the_design_and_read_back_as_written() {
    let dir = scratch("tsv-form");
    let mut w = EpochsWriter::open(&dir).unwrap();
    let lives = [LifeLine { life: 0, epoch_id: 0, ingress: 0 }, LifeLine { life: 1, epoch_id: 2, ingress: 20 }];
    let epochs = [epoch_line(Mark::Closed, 0, 1), epoch_line(Mark::Restored, 1, 2), epoch_line(Mark::Closed, 1, 11)];
    w.life(&lives[0], None).unwrap();
    w.epoch(&epochs[0]).unwrap();
    w.life(&lives[1], None).unwrap();
    w.epoch(&epochs[1]).unwrap();
    w.epoch(&epochs[2]).unwrap();
    let want = ["format 1\nlife\t0\t0\t0\n", &epoch_text("closed", 0, 1), "life\t1\t2\t20\n", &epoch_text("restored", 1, 2), &epoch_text("closed", 1, 11)];
    assert_eq!(tsv(&dir), want.concat());
    let read = Epochs::read(&dir).unwrap();
    assert_eq!(read, Epochs { lives: lives.to_vec(), applied: Vec::new(), epochs: epochs.to_vec() });
    assert_eq!((read.epoch(11), read.epoch(3)), (Some(&epochs[2]), None));
}

// @spec NC-GYM-CARD-PROOF-025
#[test]
fn an_epoch_line_takes_its_values_and_its_header_bytes_from_the_savepoint_header() {
    let bytes = image_bytes(70, PROFILE, At { epoch: 6, ingress: 61, egress: 13, dlq: 2 }, &[(3, [9; 64])]);
    let header = savepoint::validate_bytes(&bytes).unwrap();
    let line = EpochLine::from_header(Mark::Closed, 4, &header);
    assert_eq!((line.mark, line.life, line.epoch_id, line.ingress, line.egress, line.dlq), (Mark::Closed, 4, 6, 61, 13, 2));
    assert_eq!(line.state_root, header.state_root);
    assert_eq!(line.header[..], bytes[..128]);
}

// @spec NC-GYM-CARD-PROOF-023
#[test]
fn a_file_with_another_first_line_or_a_malformed_line_is_refused_and_a_partial_one_ignored() {
    let dir = scratch("tsv-read");
    assert_eq!(Epochs::read(&dir).unwrap(), Epochs::default(), "no file is no lines");
    let good = epoch_text("closed", 0, 1);
    for (text, epochs) in [
        ("", Some(0)),
        ("format", Some(0)),
        ("format 1\n", Some(0)),
        (&*format!("format 1\n{good}"), Some(1)),
        (&*format!("format 1\n{good}epoch\tclosed\t0"), Some(1)),
        ("format 2\n", None),
        ("format 1 \n", None),
        ("\nformat 1\n", None),
        (&*good, None),
        ("format 1\nlife\t0\t0\n", None),
        ("format 1\nlife\t0\t0\tx\n", None),
        ("format 1\ndeath\t0\t0\t0\n", None),
        (&*format!("format 1\n{}", good.replace("closed", "open")), None),
        (&*format!("format 1\n{}", good.replacen("01", "0g", 1)), None),
        (&*format!("format 1\n{}", good.replace("a1\n", "\n")), None),
    ] {
        std::fs::write(dir.join("epochs.tsv"), text).unwrap();
        match (Epochs::read(&dir), epochs) {
            (Ok(e), Some(n)) => assert_eq!((e.lives.len(), e.epochs.len()), (0, n), "{text:?}"),
            (Err(e), None) => assert_eq!((e.exit, e.code), (65, Some("CARD-E-EVIDENCE")), "{text:?}"),
            (got, _) => panic!("{text:?} reads as {got:?}"),
        }
        assert_eq!(tsv(&dir), text, "reading changes nothing");
    }
}

// Each value stands in the line twice, as a field and in the header bytes.
// @spec NC-GYM-CARD-PROOF-023
#[test]
fn a_line_whose_epoch_id_offsets_or_root_are_not_those_of_its_header_is_malformed() {
    let dir = scratch("tsv-disagrees");
    let good = epoch_text("closed", 0, 3);
    for (field, other) in [(3, "2".to_owned()), (4, "31".into()), (5, "5".into()), (6, "4".into()), (7, "03".repeat(31) + "02")] {
        let mut fields: Vec<&str> = good.split('\t').collect();
        assert_ne!(fields[field], other);
        fields[field] = &other;
        std::fs::write(dir.join("epochs.tsv"), format!("format 1\n{good}{}", fields.join("\t"))).unwrap();
        let e = Epochs::read(&dir).unwrap_err();
        assert_eq!((e.exit, e.code), (65, Some("CARD-E-EVIDENCE")), "field {field}");
        assert!(e.message.contains("line 3"), "field {field}: {e}");
    }
}

// ---- images and export ----

// @spec NC-GYM-CARD-PROOF-009
#[test]
fn an_image_is_read_slot_by_slot_and_exports_to_the_bytes_of_the_engine() {
    let dir = scratch("image");
    let bytes = image_bytes(70, PROFILE, At { epoch: 3, ingress: 30, egress: 5, dlq: 1 }, &[(0, [1; 64]), (69, [2; 64])]);
    let image = Image::from_bytes(&bytes).unwrap();
    assert_eq!((image.header.epoch_id, image.slots.len()), (3, 70 * 64));
    assert_eq!((image.slot(0), image.slot(1), image.slot(69)), (&[1; 64], &[0; 64], &[2; 64]));
    assert!(export_bytes(&image) == bytes);
    let mut torn = bytes.clone();
    torn[4_096] ^= 1;
    assert!(Image::from_bytes(&torn).is_err());

    assert!(Image::read(&dir.join("none")).unwrap().is_none());
    std::fs::write(dir.join("torn"), &torn).unwrap();
    assert!(Image::read(&dir.join("torn")).unwrap().unwrap().is_err());
    std::fs::create_dir(dir.join("directory")).unwrap();
    assert_eq!(Image::read(&dir.join("directory")).err().map(|e| e.exit), Some(74));

    assert!(newest(&dir).unwrap().is_none());
    std::fs::write(dir.join("sp.a"), plain_image(4)).unwrap();
    std::fs::write(dir.join("sp.b"), plain_image(5)).unwrap();
    let (path, image) = newest(&dir).unwrap().unwrap();
    assert_eq!((path, image.header.epoch_id), (dir.join("sp.b"), 5));
}

// @spec NC-GYM-CARD-PROOF-009, NC-GYM-CARD-PROOF-417, NC-GYM-CARD-PROOF-418
#[test]
fn export_writes_the_newest_valid_image_and_tells_a_missing_image_from_an_invalid_one() {
    let mut torn = plain_image(9);
    torn[5_000] ^= 1;
    let (four, five) = (plain_image(4), plain_image(5));
    for (name, a, b, want) in [
        ("the greater epoch in b", Some(&four), Some(&five), Ok(&five)),
        ("the greater epoch in a", Some(&five), Some(&four), Ok(&five)),
        ("only b", None, Some(&four), Ok(&four)),
        ("the newer one is invalid", Some(&torn), Some(&four), Ok(&four)),
        ("no image", None, None, Err(66)),
        ("both invalid", Some(&torn), Some(&torn), Err(65)),
        ("the only one invalid", None, Some(&torn), Err(65)),
    ] {
        for out in [None, Some("elsewhere.img")] {
            let cwd = scratch("export");
            let dir = cwd.join("run");
            std::fs::create_dir(&dir).unwrap();
            for (file, bytes) in [("sp.a", a), ("sp.b", b)] {
                if let Some(bytes) = bytes {
                    std::fs::write(dir.join(file), bytes).unwrap();
                }
            }
            // The run recorded the image it is to export last. An invalid one beside it is what a kill inside a commit leaves.
            if let Ok(last) = want {
                record(&dir, &[last]);
            }
            let before = tree_but_locks(&dir);
            let args: Vec<&str> = ["export", "run"].into_iter().chain(out.iter().flat_map(|o| ["--out", o])).collect();
            let e = card_year(&cwd, &args);
            let target = out.map_or(dir.join("export.bin"), |o| cwd.join(o));
            match want {
                Ok(bytes) => {
                    assert_eq!(e.code, Some(0), "{name}: {e:?}");
                    assert!(std::fs::read(&target).unwrap() == *bytes, "{name}: another image was exported");
                    assert_eq!(dir.join("export.bin").exists(), out.is_none(), "{name}: --out replaces the default");
                }
                Err(exit) => {
                    assert_eq!(e.code, Some(exit), "{name}: {e:?}");
                    assert_eq!(tree_but_locks(&dir), before, "{name}");
                    assert!(!target.exists(), "{name}");
                }
            }
        }
    }
    let cwd = scratch("export-nowhere");
    assert_eq!(card_year(&cwd, &["export", "absent"]).code, Some(66));
    assert!(tree(&cwd).is_empty(), "export creates no run directory");
}

// A file of the run directory named by mistake would be replaced by the export.
// @spec NC-GYM-CARD-PROOF-009, NC-GYM-CARD-PROOF-063, NC-GYM-CARD-PROOF-573
#[test]
fn export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name() {
    let cwd = scratch("export-into-itself");
    let dir = cwd.join("run");
    for d in ["sub", "images", "compare.tmp", "base", "kill-1-2/killed", "kill-at-0123456789abcdef"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    for f in ["egress.bin", "epochs.tsv", "digest.txt", "ingress.bin", "ingress.manifest", "images/epoch-4.img", "base/ingress.bin", "kill-1-2/kills.txt", "kill-1-2/killed/sp.a"] {
        std::fs::write(dir.join(f), f).unwrap();
    }
    std::fs::write(dir.join("sp.a"), plain_image(4)).unwrap();
    record(&dir, &[&plain_image(4)]);
    std::os::unix::fs::symlink("run", cwd.join("link")).unwrap();
    let before = tree_but_locks(&dir);
    let own = [
        "ingress.bin", "ingress.manifest", "sp.a", "sp.b", "sp.a.tmp", "sp.b.tmp", "export.bin.tmp", "egress.bin", "dlq.bin", "epochs.tsv", "digest.txt", "lock", "command.lock", "life.lock",
        "images/epoch-4.img", "images/new.img", "compare.tmp/sp.a", "base/ingress.bin", "kill-1-2/kills.txt", "kill-1-2/killed/sp.a", "kill-at-0123456789abcdef/new", "sub/../egress.bin",
    ];
    for out in own {
        for by in ["run", "link", "./run/../run"] {
            let e = card_year(&cwd, &["export", "run", "--out", &format!("{by}/{out}")]);
            assert_eq!(e.code, Some(64), "{by}/{out}: {e:?}");
            assert_eq!(tree_but_locks(&dir), before, "{by}/{out}");
        }
    }
    // The same from inside the directory, where the target has no directory part.
    assert_eq!(card_year(&dir, &["export", ".", "--out", "egress.bin"]).code, Some(64));
    assert_eq!(tree_but_locks(&dir), before);
    // The default file by its name, another name there, and a file of the same name elsewhere.
    for out in ["run/export.bin", "run/mine.img", "run/kill-list.img", "run/kill-1-2.img", "run/kill-at-01", "run/sub/egress.bin", "egress.bin"] {
        let e = card_year(&cwd, &["export", "run", "--out", out]);
        assert_eq!(e.code, Some(0), "{out}: {e:?}");
        assert!(std::fs::read(cwd.join(out)).unwrap() == plain_image(4), "{out}");
    }
}

// Each name is tried where nothing has it and where a command that was killed left a file there. Every wrong case is named.
// @spec NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009
#[test]
fn export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it() {
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-temporary-names", &[("sp.a", &four), ("ingress.manifest", b"m")]);
    record(&dir, &[&four]);
    // Another run, which the path of the file passes.
    let other = cwd.join("other");
    std::fs::create_dir(&other).unwrap();
    std::fs::write(other.join("ingress.manifest"), b"m").unwrap();
    let mut wrong = Vec::new();
    for name in ["sp.a.tmp", "sp.b.tmp", "export.bin.tmp", "digest.txt.tmp", "ingress.bin.tmp", "ingress.manifest.tmp"] {
        for run in [&dir, &other] {
            for left in [false, true] {
                let file = run.join(name);
                if left {
                    std::fs::write(&file, b"left by a kill").unwrap();
                }
                let before = tree(&cwd);
                let e = card_year(&cwd, &["export", "run", "--out", file.to_str().unwrap()]);
                if e.code != Some(64) || tree(&cwd) != before {
                    wrong.push(format!("{}, left by a kill: {left}: exit {:?}", file.strip_prefix(&cwd).unwrap().display(), e.code));
                }
                for made in [file, dir.join("command.lock")] {
                    let _ = std::fs::remove_file(made);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ---- what `export` takes, and where it writes ----

/// Writes the `epochs.tsv` of a directory, with an `epoch` line for each image.
fn record(dir: &Path, images: &[&Vec<u8>]) {
    let _ = std::fs::remove_file(dir.join("epochs.tsv"));
    let mut evidence = EpochsWriter::open(dir).unwrap();
    for bytes in images {
        evidence.epoch(&line_for(bytes)).unwrap();
    }
}

fn line_for(image: &[u8]) -> EpochLine {
    EpochLine::from_header(Mark::Closed, 0, &savepoint::validate_bytes(image).unwrap())
}

/// The same image with one bit of a slot turned.
fn turned(image: &[u8]) -> Vec<u8> {
    let mut bytes = image.to_vec();
    bytes[5_000] ^= 1;
    bytes
}

/// An image of this epoch over another state.
fn another(epoch: u64) -> Vec<u8> {
    image_bytes(3_000, PROFILE, At { epoch, ingress: 10 * epoch, egress: 2 * epoch, dlq: epoch }, &[(6, [9; 64])])
}

/// `run` below a new directory, with these files.
fn run_with(name: &str, files: &[(&str, &[u8])]) -> (PathBuf, PathBuf) {
    let cwd = scratch(name);
    let dir = cwd.join("run");
    std::fs::create_dir(&dir).unwrap();
    for (file, bytes) in files {
        std::fs::write(dir.join(file), bytes).unwrap();
    }
    (cwd, dir)
}

/// The names in a directory.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

// @spec NC-GYM-CARD-PROOF-1000, NC-GYM-CARD-PROOF-1001, NC-GYM-CARD-PROOF-1002, NC-GYM-CARD-PROOF-1021
#[test]
fn export_refuses_an_image_that_is_not_the_last_recorded_state_and_leaves_the_earlier_export() {
    let (four, five) = (plain_image(4), plain_image(5));
    let torn = turned(&five);
    let other = another(5);
    let (go_on, by_name) = (["card-year run", ""], ["--epoch", "card-year run --fresh"]);
    // (what, sp.a, lines, an unfinished end, parts of the message)
    type Row<'a> = (&'a str, &'a Vec<u8>, Option<Vec<&'a Vec<u8>>>, &'a str, [&'a str; 3], [&'a str; 2]);
    let rows: [Row; 9] = [
        ("one bit of the newest image turned", &torn, Some(vec![&four, &five]), "", ["epoch 4", "epoch 5", "sp.a"], go_on),
        ("the greatest epoch is not on the last line", &torn, Some(vec![&five, &four]), "", ["epoch 4", "epoch 5", "sp.a"], go_on),
        ("no epochs.tsv", &five, None, "", ["epoch 5", "records none", ""], go_on),
        ("no epoch line", &five, Some(vec![]), "", ["epoch 5", "records none", ""], go_on),
        ("an image later than every line", &five, Some(vec![&four]), "", ["epoch 5", "epoch 4", ""], go_on),
        ("the line of another run", &five, Some(vec![&four, &other]), "", ["epoch 5", "header", ""], by_name),
        ("the first of two lines of another run", &five, Some(vec![&other, &five]), "", ["epoch 5", "header", ""], by_name),
        ("an unfinished epoch line", &five, Some(vec![&four, &five]), "epoch\tclosed\t0\t6", ["epoch 5", "unfinished", ""], go_on),
        ("one letter of an epoch line", &five, Some(vec![&four, &five]), "e", ["epoch 5", "unfinished", ""], go_on),
    ];
    for (what, a, lines, end, parts, ways) in rows {
        for out in [None, Some("mine.img")] {
            let (cwd, dir) = run_with("export-not-last", &[("sp.a", a), ("sp.b", &four), ("export.bin", b"precious")]);
            std::fs::write(cwd.join("mine.img"), b"precious").unwrap();
            if let Some(lines) = &lines {
                record(&dir, lines);
                let text = std::fs::read_to_string(dir.join("epochs.tsv")).unwrap() + end;
                std::fs::write(dir.join("epochs.tsv"), text).unwrap();
            }
            let before = tree_but_locks(&cwd);
            let args: Vec<&str> = ["export", "run"].into_iter().chain(out.iter().flat_map(|o| ["--out", o])).collect();
            let e = card_year(&cwd, &args);
            assert_eq!(e.code, Some(65), "{what}: {e:?}");
            assert!(e.last_error_line().contains("CARD-E-NOT-LAST"), "{what}: {e:?}");
            for part in parts.iter().chain(&ways) {
                assert!(e.last_error_line().contains(part), "{what}: {part} is missing: {e:?}");
            }
            let mut after = tree_but_locks(&cwd);
            after.remove(Path::new("run/command.lock"));
            assert_eq!(after, before, "{what}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-009, NC-GYM-CARD-PROOF-1000
#[test]
fn export_takes_the_image_of_the_greatest_line_wherever_it_stands_and_beside_an_unfinished_life_line() {
    let (four, five) = (plain_image(4), plain_image(5));
    for (lines, end) in [(vec![&five, &four], ""), (vec![&four, &five, &five], "life\t1"), (vec![&five], "l")] {
        let (cwd, dir) = run_with("export-last", &[("sp.a", &five), ("sp.b", &four)]);
        record(&dir, &lines);
        let text = std::fs::read_to_string(dir.join("epochs.tsv")).unwrap() + end;
        std::fs::write(dir.join("epochs.tsv"), text).unwrap();
        let e = card_year(&cwd, &["export", "run"]);
        assert_eq!(e.code, Some(0), "{end}: {e:?}");
        assert!(std::fs::read(dir.join("export.bin")).unwrap() == five);
    }
}

// @spec NC-GYM-CARD-PROOF-1000, NC-GYM-CARD-PROOF-1002
#[test]
fn a_line_that_differs_from_the_image_in_any_one_header_byte_is_not_its_line() {
    let five = plain_image(5);
    // The bytes that no other field of the line repeats: the layout, the barrier's timestamp, the slab offset, the CRC.
    for at in [8, 24, 96, 104, 127] {
        let (cwd, dir) = run_with("export-header-byte", &[("sp.a", &five)]);
        let mut line = line_for(&five);
        line.header[at] ^= 1;
        EpochsWriter::open(&dir).unwrap().epoch(&line).unwrap();
        let e = card_year(&cwd, &["export", "run"]);
        assert_eq!(e.code, Some(65), "byte {at}: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-NOT-LAST") && !dir.join("export.bin").exists(), "byte {at}: {e:?}");
    }
}

// The line of epoch 5 is the last, and the image it names is damaged: a reader that skips the line, or believes the
// changed epoch id in it, would export epoch 4.
// @spec NC-GYM-CARD-PROOF-1022
#[test]
fn export_refuses_a_malformed_line_and_passes_over_none() {
    let (four, five) = (plain_image(4), plain_image(5));
    for (from, to) in [("\t5\t", "\tx\t"), ("\t5\t50\t", "\t1\t50\t"), ("\t5\t50\t", "\t5\t51\t")] {
        let (cwd, dir) = run_with("export-malformed", &[("sp.a", &turned(&five)), ("sp.b", &four), ("export.bin", b"precious")]);
        record(&dir, &[&four, &five]);
        let whole = tsv(&dir);
        let text = whole.replace(from, to);
        assert_ne!(text, whole);
        std::fs::write(dir.join("epochs.tsv"), text).unwrap();
        let ends = |code, name: &str| {
            let e = card_year(&cwd, &["export", "run"]);
            assert_eq!(e.code, Some(code), "{to:?}: {e:?}");
            assert!(e.last_error_line().contains(name), "{to:?}: {e:?}");
            assert_eq!(std::fs::read(dir.join("export.bin")).unwrap(), b"precious", "{to:?}");
        };
        ends(65, "CARD-E-EVIDENCE");
        // Without a valid image that is what the command says.
        std::fs::remove_file(dir.join("sp.b")).unwrap();
        ends(65, "NC-E-SAVEPOINT-INVALID");
        std::fs::remove_file(dir.join("sp.a")).unwrap();
        ends(66, "NC-E-INPUT-MISSING");
    }
}

// A run that found its files changed says so in `epochs.tsv`. Without a valid image that is said first.
// @spec NC-GYM-CARD-PROOF-994, NC-GYM-CARD-PROOF-417, NC-GYM-CARD-PROOF-418, NC-GYM-CARD-PROOF-1003
#[test]
fn export_refuses_a_directory_marked_as_changed_once_it_has_found_an_image() {
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-changed", &[("sp.a", &four), ("export.bin", b"earlier")]);
    record(&dir, &[&four]);
    std::fs::write(dir.join("epochs.tsv"), tsv(&dir) + "changed\n").unwrap();
    let refused = |exit: i32, code: &str, names: &str| {
        let before = tree_but_locks(&dir);
        let e = card_year(&cwd, &["export", "run"]);
        assert_eq!(e.code, Some(exit), "{e:?}");
        assert!(e.last_error_line().contains(code) && e.last_error_line().contains(names), "{e:?}");
        assert_eq!(tree_but_locks(&dir), before, "{code}");
    };
    refused(65, "CARD-E-CHANGED", "card-year run --fresh");
    // By its epoch the image is taken as it is.
    let e = card_year(&cwd, &["export", "run", "--epoch", "4", "--out", "four.img"]);
    assert_eq!(e.code, Some(0), "{e:?}");
    std::fs::write(dir.join("sp.a"), turned(&four)).unwrap();
    refused(65, "NC-E-SAVEPOINT-INVALID", "sp.a");
    std::fs::remove_file(dir.join("sp.a")).unwrap();
    refused(66, "NC-E-INPUT-MISSING", "run");
}

// @spec NC-GYM-CARD-PROOF-1003, NC-GYM-CARD-PROOF-1004, NC-GYM-CARD-PROOF-1005, NC-GYM-CARD-PROOF-1016
#[test]
fn export_of_an_epoch_by_name_takes_that_image_whatever_is_recorded() {
    let [two, four, five] = [2, 4, 5].map(plain_image);
    let torn = turned(&five);
    let (cwd, dir) = run_with("export-epoch", &[("sp.a", &torn), ("sp.b", &four), ("epochs.tsv", b"nonsense\n")]);
    std::fs::create_dir(dir.join("images")).unwrap();
    for (name, bytes) in [("epoch-2.img", &two), ("epoch-3.img", &four), ("epoch-4.img", &torn), ("epoch-6.img", &torn)] {
        std::fs::write(dir.join("images").join(name), bytes).unwrap();
    }
    // The kept file of epoch 4 is damaged and not needed.
    for (epoch, bytes) in [("4", &four), ("2", &two)] {
        let e = card_year(&cwd, &["export", "run", "--epoch", epoch]);
        assert_eq!(e.code, Some(0), "{e:?}");
        assert!(e.out.contains(&format!("epoch {epoch}")), "{e:?}");
        assert!(std::fs::read(dir.join("export.bin")).unwrap() == *bytes, "{epoch}");
    }
    for (epoch, code, name, part) in [("5", 66, "NC-E-INPUT-MISSING", "sp.a"), ("3", 65, "NC-E-SAVEPOINT-INVALID", "epoch-3.img"), ("6", 65, "NC-E-SAVEPOINT-INVALID", "epoch-6.img")] {
        let e = card_year(&cwd, &["export", "run", "--epoch", epoch]);
        assert_eq!(e.code, Some(code), "{epoch}: {e:?}");
        assert!(e.last_error_line().contains(name) && e.last_error_line().contains(part), "{epoch}: {e:?}");
        assert!(std::fs::read(dir.join("export.bin")).unwrap() == two, "{epoch}");
    }
    std::fs::write(dir.join("sp.a"), another(4)).unwrap();
    for args in [&["export", "run"][..], &["export", "run", "--epoch", "4"], &["export", "run", "--epoch", "2"]] {
        let e = card_year(&cwd, args);
        assert_eq!(e.code, Some(70), "{args:?}: {e:?}");
        assert!(e.last_error_line().contains("NC-E-INVARIANT"), "{args:?}: {e:?}");
    }
}

// The shortest form of the two losses: a file `OUT.tmp` of the user's, and one left by a refusal.
// @spec NC-GYM-CARD-PROOF-1006, NC-GYM-CARD-PROOF-1008
#[test]
fn export_touches_no_file_but_its_target_and_leaves_nothing_after_a_refused_one() {
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-targets", &[("sp.a", &four)]);
    record(&dir, &[&four]);
    std::fs::write(cwd.join("notes.tmp"), b"precious").unwrap();
    let e = card_year(&cwd, &["export", "run", "--out", "notes"]);
    assert_eq!(e.code, Some(0), "{e:?}");
    assert_eq!(std::fs::read(cwd.join("notes.tmp")).unwrap(), b"precious");
    assert!(std::fs::read(cwd.join("notes")).unwrap() == four);

    std::fs::create_dir(cwd.join("y")).unwrap();
    mkfifo(&cwd.join("pipe"));
    std::fs::remove_file(dir.join("command.lock")).unwrap();
    let before = (names(&cwd), names(&dir));
    for out in ["y", "y/", "new/", ".", "..", "run/..", "y/.", "pipe"] {
        let e = card_year(&cwd, &["export", "run", "--out", out]);
        assert_eq!(e.code, Some(64), "{out}: {e:?}");
        assert_eq!((names(&cwd), names(&dir)), before, "{out}");
        assert!(names(&cwd.join("y")).is_empty(), "{out}");
    }
    std::fs::create_dir(dir.join("export.bin")).unwrap();
    let before = names(&dir);
    assert_eq!(card_year(&cwd, &["export", "run"]).code, Some(64), "the default target is a directory");
    assert_eq!(names(&dir), before);
}

// @spec NC-GYM-CARD-PROOF-1006, NC-GYM-CARD-PROOF-1008
#[test]
fn a_link_under_the_name_to_write_is_replaced_and_what_it_leads_to_is_left_alone() {
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-links", &[("sp.a", &four)]);
    record(&dir, &[&four]);
    std::fs::create_dir(cwd.join("y")).unwrap();
    std::fs::write(cwd.join("outside"), b"precious").unwrap();
    for (link, to) in [("l1", "outside"), ("l2", "y"), ("l3", "nowhere")] {
        std::os::unix::fs::symlink(to, cwd.join(link)).unwrap();
        let e = card_year(&cwd, &["export", "run", "--out", link]);
        assert_eq!(e.code, Some(0), "{link}: {e:?}");
        assert!(!cwd.join(link).is_symlink() && std::fs::read(cwd.join(link)).unwrap() == four, "{link}");
    }
    assert_eq!(std::fs::read(cwd.join("outside")).unwrap(), b"precious");
    assert!(names(&cwd.join("y")).is_empty() && !cwd.join("nowhere").exists());
}

// @spec NC-GYM-CARD-PROOF-1009, NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1141
#[test]
fn export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one() {
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-other-run", &[("sp.a", &four), ("ingress.manifest", b"m")]);
    record(&dir, &[&four]);
    let other = cwd.join("other");
    for d in ["images", "kill-7-1/killed"] {
        std::fs::create_dir_all(other.join(d)).unwrap();
    }
    // The kept run has a manifest of its own, and it is still a file of the run around it.
    for f in ["ingress.manifest", "egress.bin", "export.bin", "images/epoch-3.img", "kill-7-1/killed/ingress.manifest"] {
        std::fs::write(other.join(f), b"precious").unwrap();
    }
    std::os::unix::fs::symlink("other/images", cwd.join("l")).unwrap();
    std::fs::remove_file(dir.join("command.lock")).unwrap_or(());
    let all = || (tree(&dir), tree(&other), names(&cwd));
    let before = all();
    for out in [
        "other/egress.bin", "other/dlq.bin", "other/ingress.bin", "other/ingress.manifest", "other/sp.a", "other/sp.b.tmp", "other/epochs.tsv", "other/digest.txt", "other/lock",
        "other/export.bin", "other/export.bin.tmp", "other/images/epoch-3.img", "other/images/new", "other/kill-7-1/killed/x", "l/epoch-3.img", "other/images/../egress.bin",
    ] {
        let e = card_year(&cwd, &["export", "run", "--out", out]);
        assert_eq!(e.code, Some(64), "{out}: {e:?}");
        assert_eq!(all(), before, "{out}");
    }
    let e = card_year(&cwd, &["export", "run", "--out", "other/mine.img"]);
    assert_eq!(e.code, Some(0), "any other name is written: {e:?}");

    // A run that a kill run kept, exported into itself.
    let killed = other.join("kill-7-1/killed");
    std::fs::write(killed.join("sp.a"), &four).unwrap();
    record(&killed, &[&four]);
    for args in [&["export", "other/kill-7-1/killed"][..], &["export", "other/kill-7-1/killed", "--out", "other/kill-7-1/killed/export.bin"], &["export", "other/kill-7-1/killed", "--out", "other/kill-7-1/killed/x"]] {
        let e = card_year(&cwd, args);
        assert_eq!(e.code, Some(0), "{args:?}: {e:?}");
    }
    assert_eq!(card_year(&cwd, &["export", "other/kill-7-1/killed", "--out", "other/kill-7-1/killed/egress.bin"]).code, Some(64));
}

// @spec NC-GYM-CARD-PROOF-1009
#[test]
fn export_replaces_no_file_of_a_run_that_lies_inside_the_exported_directory() {
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-inner-run", &[("sp.a", &four), ("ingress.manifest", b"m")]);
    record(&dir, &[&four]);
    std::fs::create_dir_all(dir.join("sub/inner/images")).unwrap();
    for f in ["ingress.manifest", "egress.bin", "export.bin", "images/epoch-3.img"] {
        std::fs::write(dir.join("sub/inner").join(f), b"precious").unwrap();
    }
    let before = tree_but_locks(&dir);
    for out in ["egress.bin", "dlq.bin", "export.bin", "images/epoch-3.img", "images/new"] {
        let e = card_year(&cwd, &["export", "run", "--out", &format!("run/sub/inner/{out}")]);
        assert_eq!(e.code, Some(64), "{out}: {e:?}");
        assert_eq!(tree_but_locks(&dir), before, "{out}");
    }
    let e = card_year(&cwd, &["export", "run", "--out", "run/sub/inner/mine.img"]);
    assert_eq!(e.code, Some(0), "any other name is written: {e:?}");
}

// @spec NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009
#[test]
fn a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to() {
    use std::os::unix::fs::symlink;
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-linked-names", &[("sp.a", &four)]);
    record(&dir, &[&four]);
    let (store, other) = (cwd.join("store"), cwd.join("other"));
    for d in ["images", "base", "killed-elsewhere", "deep", "others-images"] {
        std::fs::create_dir_all(store.join(d)).unwrap();
        std::fs::write(store.join(d).join("epoch-1.img"), b"precious").unwrap();
    }
    std::fs::write(store.join("egress.bin"), b"precious").unwrap();
    std::fs::create_dir(&other).unwrap();
    std::fs::write(other.join("ingress.manifest"), b"m").unwrap();
    for (to, link) in [
        ("../store/images", "run/images"),
        ("../store/base", "run/base"),
        ("../store/killed-elsewhere", "run/kill-7-1"),
        ("../deep", "store/images/deeper"),
        ("../hop", "run/egress.bin"),
        ("store/egress.bin", "hop"),
        ("../store/dlq.bin", "run/dlq.bin"),
        ("../store/others-images", "other/images"),
        ("run/images", "l"),
        ("run", "d"),
    ] {
        symlink(to, cwd.join(link)).unwrap();
    }
    let before = (tree(&store.join("base")), names(&store), names(&store.join("images")), names(&cwd), names(&dir));
    for out in [
        "run/images/epoch-1.img", "run/images/new", "run/base/epoch-1.img", "run/kill-7-1/epoch-1.img", "run/images/deeper/epoch-1.img", "d/images/epoch-1.img", "l/epoch-1.img",
        "store/images/epoch-1.img", "store/base/new", "store/killed-elsewhere/epoch-1.img", "store/egress.bin", "store/dlq.bin", "hop", "other/images/epoch-1.img",
        // `store/images/deeper` leads there.
        "store/deep/epoch-1.img", "store/deep/new",
    ] {
        for by in ["run", "d"] {
            let e = card_year(&cwd, &["export", by, "--out", out]);
            assert_eq!(e.code, Some(64), "{by}, {out}: {e:?}");
            let mut after = (tree(&store.join("base")), names(&store), names(&store.join("images")), names(&cwd), names(&dir));
            after.4.retain(|name| name != "command.lock");
            assert_eq!(after, before, "{by}, {out}");
        }
    }
    for kept in ["images", "base", "killed-elsewhere", "deep", "others-images"] {
        assert_eq!(std::fs::read(store.join(kept).join("epoch-1.img")).unwrap(), b"precious", "{kept}");
    }
    assert_eq!(std::fs::read(store.join("egress.bin")).unwrap(), b"precious");
    for out in ["store/mine.img", "d/mine.img"] {
        let e = card_year(&cwd, &["export", "run", "--out", out]);
        assert_eq!(e.code, Some(0), "{out}: {e:?}");
    }
}

// A kept image can be a link into an archive, and so can a file of the base stream or of a run that a kill run kept.
// @spec NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009
#[test]
fn a_link_inside_a_directory_of_a_run_directory_protects_what_it_leads_to() {
    use std::os::unix::fs::symlink;
    let four = plain_image(4);
    let (cwd, dir) = run_with("export-links-inside", &[("sp.a", &four)]);
    record(&dir, &[&four]);
    for d in ["run/images", "run/base", "run/kill-7-1/killed/images", "run/sub", "run/inner/images", "archive/whole"] {
        std::fs::create_dir_all(cwd.join(d)).unwrap();
    }
    std::fs::write(dir.join("inner/ingress.manifest"), b"m").unwrap();
    let kept = ["archive/epoch-1.img", "archive/ingress.bin", "archive/epoch-2.img", "archive/whole/epoch-3.img", "archive/epoch-5.img", "archive/free.img"];
    for f in kept {
        std::fs::write(cwd.join(f), b"precious").unwrap();
    }
    for (to, link) in [
        ("../../archive/epoch-1.img", "run/images/epoch-1.img"),
        ("../../archive/ingress.bin", "run/base/ingress.bin"),
        ("../../../../archive/epoch-2.img", "run/kill-7-1/killed/images/epoch-2.img"),
        ("../../archive/whole", "run/images/more"),
        ("../../../archive/epoch-5.img", "run/inner/images/epoch-5.img"),
        // `sub/` is no directory of a run, so a link in it protects nothing.
        ("../../archive/free.img", "run/sub/epoch-1.img"),
    ] {
        symlink(to, cwd.join(link)).unwrap();
    }
    let refused = |out: &str| {
        let e = card_year(&cwd, &["export", "run", "--out", out]);
        assert_eq!(e.code, Some(64), "{out}: {e:?}");
    };
    for out in &kept[..4] {
        refused(out);
    }
    refused("archive/whole/new");
    // A run directory that neither is DIR nor lies on the path is not looked for.
    for out in ["archive/epoch-5.img", "archive/free.img", "archive/mine.img"] {
        let e = card_year(&cwd, &["export", "run", "--out", out]);
        assert_eq!(e.code, Some(0), "{out}: {e:?}");
    }
    for f in &kept[..4] {
        assert_eq!(std::fs::read(cwd.join(f)).unwrap(), b"precious", "{f}");
    }
    // `round` leads to the run directory itself, so all of it is reached, and what the links in it lead to.
    symlink("..", cwd.join("run/kill-7-1/round")).unwrap();
    for out in ["run/mine.img", "run/export.bin", "run/sub/new", "archive/epoch-1.img", "archive/epoch-5.img", "archive/free.img"] {
        refused(out);
    }
    for args in [&["export", "run"][..], &["export", "run", "--out", "archive/mine.img"]] {
        let e = card_year(&cwd, args);
        assert_eq!(e.code, Some(0), "{args:?}: {e:?}");
    }
}

/// Every name below a directory with what it is: the text of a link, the bytes of a file, nothing for a directory. Locks are left out.
fn entries(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    let mut directories = vec![dir.to_path_buf()];
    while let Some(at) = directories.pop() {
        for name in names(&at).into_iter().filter(|name| name != "command.lock") {
            let path = at.join(name);
            let kind = path.symlink_metadata().unwrap().file_type();
            let held = if kind.is_symlink() {
                path.read_link().unwrap().into_os_string().into_encoded_bytes()
            } else if kind.is_dir() {
                directories.push(path.clone());
                Vec::new()
            } else {
                std::fs::read(&path).unwrap()
            };
            all.push((path, held));
        }
    }
    all.sort();
    all
}

/// A new directory with the run `dir` in it, the last recorded image of which is `plain_image(4)`, these files, each `precious`, and
/// these links, each as (text, name).
fn linked(name: &str, dir: &str, files: &[&str], links: &[(&str, &str)]) -> PathBuf {
    let cwd = scratch(name);
    std::fs::create_dir_all(cwd.join(dir)).unwrap();
    std::fs::write(cwd.join(dir).join("sp.a"), plain_image(4)).unwrap();
    record(&cwd.join(dir), &[&plain_image(4)]);
    for file in files {
        std::fs::create_dir_all(cwd.join(file).parent().unwrap()).unwrap();
        std::fs::write(cwd.join(file), b"precious").unwrap();
    }
    for (to, link) in links {
        std::fs::create_dir_all(cwd.join(link).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(to, cwd.join(link)).unwrap();
    }
    cwd
}

// Links and directories may take turns on the way to a file that the run is read through.
// @spec NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009
#[test]
fn export_replaces_no_name_that_a_run_reaches_through_links_and_directories_in_any_order() {
    // (what, DIR, files, links, refused, written)
    type Row<'a> = (&'a str, &'a str, &'a [&'a str], &'a [(&'a str, &'a str)], &'a [&'a str], &'a [&'a str]);
    let rows: [Row; 9] = [
        (
            "a link in the linked images",
            "run",
            &["cold/epoch-1.img"],
            &[("../archive/images", "run/images"), ("../../cold/epoch-1.img", "archive/images/epoch-1.img")],
            &["cold/epoch-1.img", "archive/images/epoch-1.img", "archive/images/new"],
            &["cold/mine.img", "archive/mine.img"],
        ),
        (
            "a link in a linked directory inside the images",
            "run",
            &["cold/epoch-1.img"],
            &[("../../archive/more", "run/images/more"), ("../../cold/epoch-1.img", "archive/more/epoch-1.img")],
            &["cold/epoch-1.img", "archive/more/epoch-1.img"],
            &["cold/mine.img"],
        ),
        (
            "directory, link, directory, link, directory, link",
            "run",
            &["cold/epoch-1.img"],
            &[("../../a", "run/kill-7-1/killed"), ("../../b", "a/deep/images"), ("../../cold/epoch-1.img", "b/deep/epoch-1.img")],
            &["cold/epoch-1.img", "b/deep/new"],
            &["cold/mine.img"],
        ),
        (
            "a linked directory on the way of a link",
            "run",
            &["archive/epoch-1.img"],
            &[("../../hop/epoch-1.img", "run/images/epoch-1.img"), ("archive", "hop")],
            &["hop", "archive/epoch-1.img", "hop/epoch-1.img"],
            &["archive/mine.img"],
        ),
        ("the link that DIR is given by", "link", &[], &[], &["link", "store/egress.bin"], &["store/mine.img"]),
        (
            "a run that only a link on the path passes",
            "run",
            &["other/ingress.manifest", "store/epoch-1.img"],
            &[("../store", "other/images"), ("other/images", "l")],
            &["l/epoch-1.img", "l/new"],
            &["other/mine.img"],
        ),
        (
            "a link from the run around DIR into DIR",
            "outer/kill-7-1/killed",
            &["outer/ingress.manifest", "outer/kill-7-1/killed/kept.img"],
            &[("../kill-7-1/killed/kept.img", "outer/images/epoch-1.img")],
            &["outer/kill-7-1/killed/kept.img", "outer/kill-7-1/new"],
            &["outer/kill-7-1/killed/mine.img", "outer/kill-7-1/killed/export.bin"],
        ),
        (
            "a link out of DIR into the run around it",
            "outer/kill-7-1/killed",
            &["outer/ingress.manifest", "outer/images/epoch-1.img"],
            &[("../../images", "outer/kill-7-1/killed/sub")],
            &["outer/kill-7-1/killed/sub/epoch-1.img"],
            &["outer/kill-7-1/killed/mine.img"],
        ),
        (
            "links in a ring",
            "run",
            &["a/epoch-1.img"],
            &[("../../a", "run/images/a"), ("../b", "a/b"), ("../a", "b/a"), ("self", "run/images/self"), ("../../b/nowhere", "run/images/none")],
            &["a/epoch-1.img", "b/nowhere", "b/new"],
            &["mine.img"],
        ),
    ];
    for (what, dir, files, links, refused, written) in rows {
        let cwd = if dir == "link" {
            let cwd = linked("export-reached", "store", files, links);
            std::os::unix::fs::symlink("store", cwd.join("link")).unwrap();
            cwd
        } else {
            linked("export-reached", dir, files, links)
        };
        let before = entries(&cwd);
        for out in refused {
            let e = card_year(&cwd, &["export", dir, "--out", out]);
            assert_eq!(e.code, Some(64), "{what}, {out}: {e:?}");
            assert!(entries(&cwd) == before, "{what}, {out}");
        }
        for out in written {
            let e = card_year(&cwd, &["export", dir, "--out", out]);
            assert_eq!(e.code, Some(0), "{what}, {out}: {e:?}");
        }
    }
}

// A run directory can stand in the place of another run's `images/`, `base/`, `compare.tmp/` or kill directory. What lies there is
// the other run's. A run that a kill run keeps stands deeper, as an entry of a directory that the other run lists.
// @spec NC-GYM-CARD-PROOF-1009, NC-GYM-CARD-PROOF-1141
#[test]
fn export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name() {
    // (DIR, the runs around it, links, whether the names in DIR belong to one of the runs)
    type Row<'a> = (&'a str, &'a [&'a str], &'a [(&'a str, &'a str)], bool);
    let rows: [Row; 11] = [
        ("outer/images", &["outer"], &[], true),
        ("outer/base", &["outer"], &[], true),
        ("outer/compare.tmp", &["outer"], &[], true),
        ("outer/kill-7-1", &["outer"], &[], true),
        ("outer/kill-at-0123456789abcdef", &["outer"], &[], true),
        // An entry of a directory for `outer`, a directory by name for the run in between.
        ("outer/kill-7-1/killed/images", &["outer", "outer/kill-7-1/killed"], &[], true),
        ("outer/kill-7-1/killed", &["outer"], &[], false),
        ("outer/kill-7-1/reference", &["outer"], &[], false),
        ("outer/images/more", &["outer"], &[], false),
        // The kept run again, with a link of `outer` that leads to it.
        ("outer/kill-7-1/killed", &["outer"], &[("../kill-7-1/killed", "outer/images/kept")], true),
        // Without a manifest nothing says that `outer` is a run.
        ("outer/images", &[], &[], false),
    ];
    let mut wrong = Vec::new();
    for (dir, runs, links, is_named) in rows {
        let in_dir = |name: &str| format!("{dir}/{name}");
        let cwd = linked("export-in-place", dir, &[&in_dir("epoch-1.img"), &in_dir("deep/kept")], links);
        for run in runs {
            std::fs::write(cwd.join(run).join("ingress.manifest"), b"m").unwrap();
        }
        let before = entries(&cwd);
        // `sp.a` is a file of DIR itself.
        for name in ["sp.a", "epoch-1.img", "deep/kept", "new", "deep/new", "export.bin", "deep/../epoch-1.img"] {
            let is_refused = is_named || name == "sp.a";
            let e = card_year(&cwd, &["export", dir, "--out", &in_dir(name)]);
            if e.code != Some(if is_refused { 64 } else { 0 }) || is_refused && entries(&cwd) != before {
                wrong.push(format!("{} in {runs:?}, links {links:?}: {e:?}", in_dir(name)));
            }
        }
        let e = card_year(&cwd, &["export", dir]);
        if e.code != Some(0) || std::fs::read(cwd.join(dir).join("export.bin")).ok() != Some(plain_image(4)) {
            wrong.push(format!("{dir} in {runs:?}, without --out: {e:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

// The exception for a run kept in another is for a `FILE` in `DIR` alone. What the outer run reaches elsewhere through `DIR` is its own.
// @spec NC-GYM-CARD-PROOF-1009, NC-GYM-CARD-PROOF-1141
#[test]
fn export_out_of_dir_is_refused_where_the_run_around_it_reaches_the_file_through_dir() {
    let dir = "outer/kill-7-1/killed";
    let cwd = linked("export-through-dir", dir, &["outer/ingress.manifest", "cold/kept"], &[("../../../../cold/kept", "outer/kill-7-1/killed/sub/l")]);
    assert_eq!(std::fs::read(cwd.join(dir).join("sub/l")).unwrap(), b"precious", "the link leads to the file");
    let before = entries(&cwd);
    let e = card_year(&cwd, &["export", dir, "--out", "outer/../cold/kept"]);
    assert_eq!(e.code, Some(64), "{e:?}");
    assert!(entries(&cwd) == before);
    // Another name there; and the link itself, which lies in DIR and is no name that DIR reaches.
    for out in ["outer/../cold/mine.img", "outer/kill-7-1/killed/sub/l"] {
        let e = card_year(&cwd, &["export", dir, "--out", out]);
        assert_eq!(e.code, Some(0), "{out}: {e:?}");
    }
    assert_eq!(std::fs::read(cwd.join("cold/kept")).unwrap(), b"precious");
}

// `DIR` has no exception for its own names: a link to a directory that holds it makes all of it reached.
// @spec NC-GYM-CARD-PROOF-573
#[test]
fn export_into_dir_is_refused_where_a_link_of_dir_leads_to_a_directory_that_holds_it() {
    let cwd = linked("export-link-above", "store/run", &["store/run/sub/kept", "store/beside"], &[("../../../store", "store/run/images/up")]);
    let before = entries(&cwd);
    let mut wrong = Vec::new();
    for out in ["store/run/mine.img", "store/run/sub/kept", "store/run/sub/new", "store/beside"] {
        let e = card_year(&cwd, &["export", "store/run", "--out", out]);
        if e.code != Some(64) || entries(&cwd) != before {
            wrong.push(format!("{out}: {e:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    for args in [&["export", "store/run", "--out", "mine.img"][..], &["export", "store/run"]] {
        let e = card_year(&cwd, args);
        assert_eq!(e.code, Some(0), "{args:?}: {e:?}");
    }
}

/// Which of these paths the system still resolves for a user who is not root.
fn resolved(cwd: &Path, paths: &[PathBuf]) -> Vec<bool> {
    use std::os::unix::{fs::MetadataExt, process::CommandExt};
    let mut command = Command::new("sh");
    command.args(["-c", "for p; do if [ -e \"$p\" ]; then echo y; else echo n; fi; done", "sh"]).args(paths);
    if cwd.metadata().unwrap().uid() == 0 {
        command.uid(65_534).gid(65_534);
    }
    let e = finish(&mut command);
    assert_eq!((e.code, e.out.lines().count()), (Some(0), paths.len()), "{}", e.err);
    e.out.lines().map(|line| line == "y").collect()
}

// A path passes a directory when a part of it is looked up there, and each such lookup needs the search permission. So the system
// says which paths pass the run `other`: those that no longer resolve once that permission is gone. The paths are all those of up to three
// steps down, up, in place and through links that lead to the run, through it and out of it again.
// @spec NC-GYM-CARD-PROOF-1009
#[test]
fn export_judges_a_run_for_exactly_the_paths_that_the_system_looks_a_part_up_in_it_for() {
    use std::os::unix::fs::PermissionsExt;
    let steps = ["other", "sub", "plain", "..", ".", "l", "up", "abs", "deep", "through", "beside"];
    let cwd = linked(
        "export-passed",
        "run",
        &["other/ingress.manifest", "other/sub/x", "plain/x", "cold/epoch-1.img"],
        &[
            ("../../cold/epoch-1.img", "other/images/epoch-1.img"),
            ("other", "l"),
            ("other/..", "up"),
            ("other/sub", "deep"),
            ("plain/../other/sub/../..", "through"),
            ("plain/..", "beside"),
            ("../other/..", "plain/up"),
        ],
    )
    .canonicalize()
    .unwrap();
    std::os::unix::fs::symlink(cwd.join("other"), cwd.join("abs")).unwrap();
    // (the directory that the command starts in, the path from there to the file that `other` keeps an image in)
    let mut cases: Vec<(PathBuf, PathBuf)> = Vec::new();
    for start in ["", "other", "plain"] {
        let start = cwd.join(start);
        let mut ways = vec![PathBuf::new()];
        for length in 0..=3 {
            cases.extend(ways.iter().filter(|way| start.join(way).canonicalize().unwrap() == cwd).map(|way| (start.clone(), way.join("cold/epoch-1.img"))));
            if length < 3 {
                ways = ways.iter().flat_map(|way| steps.map(|step| way.join(step))).filter(|way| start.join(way).canonicalize().is_ok_and(|at| at.starts_with(&cwd))).collect();
            }
        }
    }
    let paths: Vec<PathBuf> = cases.iter().map(|(start, file)| start.join(file)).collect();
    let mode = |mode| std::fs::set_permissions(cwd.join("other"), std::fs::Permissions::from_mode(mode)).unwrap();
    mode(0o755);
    assert!(resolved(&cwd, &paths).iter().all(|resolves| *resolves), "every path resolves as long as `other` can be searched");
    mode(0o600);
    let passed: Vec<bool> = resolved(&cwd, &paths).iter().map(|resolves| !resolves).collect();
    mode(0o755);
    assert!(passed.iter().filter(|p| **p).count() > 50 && passed.iter().filter(|p| !**p).count() > 10, "paths of both kinds: {passed:?}");
    let mut wrong = Vec::new();
    for ((start, file), passed) in cases.iter().zip(passed) {
        let e = card_year(start, &[Path::new("export"), &cwd.join("run"), Path::new("--out"), file]);
        let kept = std::fs::read(cwd.join("cold/epoch-1.img")).unwrap() == b"precious";
        if (e.code, kept) != if passed { (Some(64), true) } else { (Some(0), false) } {
            wrong.push(format!("from {}: {}: passed {passed}, exit {:?}, kept {kept}", start.display(), file.display(), e.code));
        }
        std::fs::write(cwd.join("cold/epoch-1.img"), b"precious").unwrap();
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

// The system says how long a chain of links may be: the run loses the file just when it can read it. Linux begins a lookup anew when a
// mount is made meanwhile, as another test here does, and then goes on counting the links. So a chain that it follows can fail now
// and then; one that is too long fails every time.
// @spec NC-GYM-CARD-PROOF-573
#[test]
fn export_follows_a_chain_of_links_as_far_as_the_system_does() {
    for (links, is_read) in [(1, true), (9, true), (40, true), (41, false)] {
        let cwd = linked("export-chain", "run", &["archive/epoch-1.img"], &[]).canonicalize().unwrap();
        std::fs::create_dir(cwd.join("run/images")).unwrap();
        let mut to = String::from("epoch-1.img");
        for n in 1..links {
            std::os::unix::fs::symlink(&to, cwd.join(format!("archive/l{n}"))).unwrap();
            to = format!("l{n}");
        }
        std::os::unix::fs::symlink(format!("../../archive/{to}"), cwd.join("run/images/epoch-1.img")).unwrap();
        assert_eq!((0..100).any(|_| std::fs::read(cwd.join("run/images/epoch-1.img")).is_ok()), is_read, "{links} links, as the system reads them");
        let e = card_year(&cwd, &["export", "run", "--out", "archive/epoch-1.img"]);
        assert_eq!(e.code, Some(if is_read { 64 } else { 0 }), "{links} links: {e:?}");
        assert_eq!(std::fs::read(cwd.join("archive/epoch-1.img")).unwrap() == b"precious", is_read, "{links} links");
    }
}

// @spec NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009
#[test]
fn export_takes_no_name_of_a_kill_directory_that_does_not_exist_yet() {
    let cwd = linked("export-kill-to-come", "run", &["other/ingress.manifest"], &[]);
    let before = entries(&cwd);
    for run in ["run", "other"] {
        for kill in ["kill-9-1", "kill-at-fedcba9876543210"] {
            let e = card_year(&cwd, &["export", "run", "--out", &format!("{run}/{kill}")]);
            assert_eq!(e.code, Some(64), "{run}/{kill}: {e:?}");
            assert!(entries(&cwd) == before, "{run}/{kill}");
        }
    }
}

/// Runs a script in a user and mount namespace of its own, in which the user may mount.
fn in_a_namespace(cwd: &Path, script: &str, args: &[&str]) -> Command {
    let mut command = Command::new("unshare");
    command.args(["--user", "--map-root-user", "--mount", "sh", "-c", script]).args(args).current_dir(cwd);
    command
}

/// Why this host makes no bind mount of `from` at `at` for a test, or `None` when it does. `card-year` takes no part, so a fault of
/// it is never taken for a host that lacks something.
fn no_mount(cwd: &Path, from: &str, at: &str) -> Option<String> {
    let script = "mount --bind \"$0\" \"$1\" && test \"$0\" -ef \"$1\"";
    match in_a_namespace(cwd, script, &[from, at]).output() {
        Err(e) => Some(format!("unshare cannot be started: {e}")),
        Ok(o) if o.status.success() => None,
        Ok(o) => Some(format!("{}: {}", o.status, String::from_utf8_lossy(&o.stderr).lines().map(str::trim).collect::<Vec<_>>().join(" / "))),
    }
}

// Only a mount gives one directory two paths without a link in them. A host may allow none, and then nothing is checked; the line
// that says so goes past the capture of test output, because Cargo prints `ok` all the same (`proof-design.md` §15).
// @spec NC-GYM-CARD-PROOF-1142
#[test]
fn export_knows_a_directory_again_at_another_path() {
    let cwd = linked("export-mounted", "run", &["archive/epoch-1.img", "run/images/epoch-2.img", "cold/x"], &[("../../archive/epoch-1.img", "run/images/epoch-1.img")]);
    if let Some(why) = no_mount(&cwd, "archive", "cold") {
        let line = format!("mount test unavailable: {why}; export_knows_a_directory_again_at_another_path checked nothing\n");
        return std::io::stderr().write_all(line.as_bytes()).unwrap();
    }
    let mounted = |from: &str, out: &str| {
        let script = "mount --bind \"$1\" cold || exit 99; exec \"$0\" export run --out \"$2\"";
        finish(&mut in_a_namespace(&cwd, script, &[env!("CARGO_BIN_EXE_card-year"), from, out]))
    };
    let e = mounted("archive", "cold/mine.img");
    assert!(e.code == Some(0) && cwd.join("archive/mine.img").exists(), "any other name is written through the mount: {e:?}");
    let before = entries(&cwd);
    for (from, out) in [("archive", "cold/epoch-1.img"), ("run/images", "cold/epoch-2.img"), ("run/images", "cold/new"), ("run", "cold/sp.a"), ("run", "cold/images/epoch-2.img")] {
        let e = mounted(from, out);
        assert_eq!(e.code, Some(64), "{from} at cold, {out}: {e:?}");
        assert!(entries(&cwd) == before, "{from} at cold, {out}");
    }
}

// The user root reads everything, so under root the command runs as another user, who must be able to reach the target directory.
// @spec NC-GYM-CARD-PROOF-1140
#[test]
fn export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches() {
    use std::os::unix::{fs::MetadataExt, fs::PermissionsExt, process::CommandExt};
    let mode = |path: &Path, mode| std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    // (the unreadable directory, its mode: it cannot be listed, or the names in it cannot be looked up)
    for (closed, bits) in [("run/images", 0o311), ("run/images", 0o644), ("run/kill-7-1/killed", 0o311), ("cold", 0o311), ("run", 0o333)] {
        let cwd = linked("export-unreadable", "run", &["archive/epoch-1.img", "cold/x"], &[("../../archive/epoch-1.img", "run/images/epoch-1.img"), ("../../cold", "run/images/more")]);
        std::fs::create_dir_all(cwd.join("run/kill-7-1/killed")).unwrap();
        for open in ["", "run", "archive", "run/images", "run/kill-7-1"] {
            mode(&cwd.join(open), 0o777);
        }
        let before = entries(&cwd);
        mode(&cwd.join(closed), bits);
        let export = |args: &[&str]| {
            let mut command = Command::new(env!("CARGO_BIN_EXE_card-year"));
            command.args(args).current_dir(&cwd);
            if cwd.metadata().unwrap().uid() == 0 {
                command.uid(65_534).gid(65_534);
            }
            finish(&mut command)
        };
        let new = export(&["export", "run", "--out", "archive/mine.img"]);
        let kept = export(&["export", "run", "--out", "archive/epoch-1.img"]);
        let own = export(&["export", "run", "--out", "run/egress.bin"]);
        mode(&cwd.join(closed), 0o777);
        assert!(new.code == Some(74) && new.err.contains("NC-E-IO") && new.err.contains(closed), "{closed} {bits:o}: {new:?}");
        assert!(matches!(kept.code, Some(64 | 74)), "{closed} {bits:o}: {kept:?}");
        assert_eq!(own.code, Some(64), "{closed} {bits:o}: a name that is reached for certain: {own:?}");
        assert!(entries(&cwd) == before && !cwd.join("run/command.lock").exists(), "{closed} {bits:o}");
        // `export` without `--out` makes no search.
        let e = export(&["export", "run"]);
        assert_eq!(e.code, Some(0), "{closed} {bits:o}: {e:?}");
    }
}

fn temporary(n: u32) -> String {
    format!("card-year-export-{}-{n}.tmp", std::process::id())
}

// @spec NC-GYM-CARD-PROOF-1006, NC-GYM-CARD-PROOF-1023
#[test]
fn the_temporary_file_takes_the_first_free_name_and_follows_no_link_there() {
    let dir = scratch("export-temporary");
    std::fs::write(dir.join(temporary(0)), b"precious").unwrap();
    std::os::unix::fs::symlink("made-through-a-link", dir.join(temporary(1))).unwrap();
    let mut steps = Vec::new();
    write_whole(&dir.join("out"), &plain_image(4), &mut |step, path| {
        assert_eq!(path.file_name().unwrap().to_str().unwrap(), temporary(2));
        assert_eq!(path.is_file(), step != Step::SyncDir, "{step:?}: made before the first step, gone after the rename");
        steps.push(step);
        Ok(())
    })
    .unwrap();
    assert_eq!(steps, [Step::Write, Step::Sync, Step::ReadBack, Step::Rename, Step::SyncDir]);
    assert!(std::fs::read(dir.join("out")).unwrap() == plain_image(4));
    assert_eq!(std::fs::read(dir.join(temporary(0))).unwrap(), b"precious");
    assert!(!dir.join("made-through-a-link").exists());
    assert_eq!(names(&dir).len(), 3);
}

// @spec NC-GYM-CARD-PROOF-1007, NC-GYM-CARD-PROOF-1023
#[test]
fn an_export_that_fails_at_any_step_leaves_no_temporary_file_and_the_earlier_target() {
    let failure = |kind: &str| std::io::Error::other(kind.to_owned());
    for at in [Step::Write, Step::Sync, Step::ReadBack, Step::Rename] {
        let dir = scratch("export-fails");
        std::fs::write(dir.join("out"), b"precious").unwrap();
        let e = write_whole(&dir.join("out"), &plain_image(4), &mut |step, _| if step == at { Err(failure("planted")) } else { Ok(()) }).unwrap_err();
        assert!(e.exit == 74 && e.message.contains("planted"), "{at:?}: {e}");
        assert_eq!(names(&dir), ["out"], "{at:?}");
        assert_eq!(std::fs::read(dir.join("out")).unwrap(), b"precious", "{at:?}");
    }
    // A disk that did not keep what was written, and a target that became a directory after it was looked at.
    let dir = scratch("export-fails");
    std::fs::write(dir.join("out"), b"precious").unwrap();
    let damaged = write_whole(&dir.join("out"), &plain_image(4), &mut |step, path| if step == Step::ReadBack { std::fs::write(path, turned(&plain_image(4))) } else { Ok(()) });
    assert_eq!(damaged.unwrap_err().code, Some("NC-E-SAVEPOINT-INVALID"));
    assert_eq!((names(&dir), std::fs::read(dir.join("out")).unwrap()), (vec!["out".to_owned()], b"precious".to_vec()));
    std::fs::create_dir(dir.join("late")).unwrap();
    assert_eq!(write_whole(&dir.join("late"), &plain_image(4), &mut |_, _| Ok(())).unwrap_err().exit, 74);
    assert_eq!(names(&dir), ["late", "out"]);
}

// @spec NC-GYM-CARD-PROOF-1010
#[test]
fn of_two_exports_to_one_file_at_once_the_last_rename_decides_and_the_file_is_whole() {
    let dir = scratch("export-twice");
    let (four, five) = (plain_image(4), plain_image(5));
    for at in [Step::Write, Step::Sync, Step::ReadBack, Step::Rename] {
        let target = dir.join("out");
        write_whole(&target, &four, &mut |step, outer| {
            if step == at {
                write_whole(&target, &five, &mut |inner_step, inner| {
                    if inner_step == Step::Rename {
                        assert!(outer != inner && outer.is_file() && inner.is_file(), "both are alive");
                    }
                    Ok(())
                })
                .unwrap();
                assert!(std::fs::read(&target).unwrap() == five);
            }
            Ok(())
        })
        .unwrap();
        assert!(std::fs::read(&target).unwrap() == four, "{at:?}");
        assert_eq!(names(&dir), ["out"]);
    }
}

/// `card-year` with an address space of 4 GiB.
fn in_little_memory(cwd: &Path, line: &str) -> Ended {
    finish(Command::new("sh").arg("-c").arg(format!("ulimit -v 4194304; exec \"$0\" {line}")).arg(EXE).current_dir(cwd))
}

// @spec NC-GYM-CARD-PROOF-1018
#[test]
fn a_file_of_any_other_length_than_its_header_gives_is_no_image_and_is_not_read() {
    let (four, five) = (plain_image(4), plain_image(5));
    let mut headless = five.clone();
    headless[0] ^= 1;
    for (what, bytes, length) in [("2 TiB behind a sound header", &five, 2 << 40), ("2 TiB behind a damaged header", &headless, 2 << 40), ("a page less", &five, five.len() as u64 - 4_096), ("no whole header page", &five, 100), ("empty", &five, 0)] {
        let (cwd, dir) = run_with("export-length", &[("sp.a", bytes), ("sp.b", &four)]);
        std::fs::File::options().write(true).open(dir.join("sp.a")).unwrap().set_len(length).unwrap();
        // The other image is the last recorded, so the damaged file is passed over.
        record(&dir, &[&four]);
        let e = in_little_memory(&cwd, "export run");
        assert_eq!(e.code, Some(0), "{what}: {e:?}");
        assert!(std::fs::read(dir.join("export.bin")).unwrap() == four, "{what}");
        assert!(Image::read(&dir.join("sp.a")).unwrap().unwrap().is_err(), "{what}");
        record(&dir, &[&four, &five]);
        let e = in_little_memory(&cwd, "export run");
        assert_eq!(e.code, Some(65), "{what}: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-NOT-LAST") && e.last_error_line().contains("sp.a"), "{what}: {e:?}");
        std::fs::remove_file(dir.join("sp.a")).unwrap();
    }
}

/// A file with a sound header of 2^32 slots and the length that belongs to it, sparse.
fn huge(path: &Path) {
    let mut page = plain_image(5)[..4_096].to_vec();
    let mut header: nanocrick::SavepointHeader = nanocrick::abi::bytemuck::pod_read_unaligned(&page[..128]);
    header.slot_count = 1 << 32;
    header.chunk_count = savepoint::chunk_count(1 << 32).try_into().unwrap();
    header.header_crc32 = savepoint::header_crc32(&header);
    page[..128].copy_from_slice(nanocrick::abi::bytemuck::bytes_of(&header));
    std::fs::write(path, page).unwrap();
    std::fs::File::options().write(true).open(path).unwrap().set_len(savepoint::file_size(1 << 32)).unwrap();
}

// @spec NC-GYM-CARD-PROOF-1019, NC-GYM-CARD-PROOF-536
#[test]
fn a_table_that_does_not_fit_in_memory_is_a_named_refusal_and_a_foreign_one_is_foreign_before_that() {
    let (cwd, dir) = run_with("export-huge", &[]);
    huge(&dir.join("sp.a"));
    let e = in_little_memory(&cwd, "export run");
    assert_eq!(e.code, Some(74), "{e:?}");
    assert!(e.last_error_line().contains("NC-E-IO"), "{e:?}");
    let beside = crate::inputs::beside("huge-foreign", |t| t, 25);
    huge(&beside.join("i.img"));
    for command in ["check", "report summary"] {
        let e = in_little_memory(&beside, &format!("{command} i.img --manifest m"));
        assert_eq!(e.code, Some(65), "{command}: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-IMAGE-FOREIGN"), "{command}: {e:?}");
    }
    std::fs::remove_file(dir.join("sp.a")).unwrap();
    std::fs::remove_file(beside.join("i.img")).unwrap();
}

// @spec NC-GYM-CARD-PROOF-1024
#[test]
fn images_are_read_again_while_the_evidence_changes_and_five_times_at_most() {
    for (changes, want) in [(0u32, Some(1u32)), (1, Some(2)), (4, Some(5)), (5, None), (u32::MAX, None)] {
        let (mut readings, mut reads) = (0u32, 0u32);
        // The first `changes` tries each find another text after the images than before them.
        let evidence = || {
            readings += 1;
            let (attempt, after) = (readings.div_ceil(2), readings % 2 == 0);
            Ok(if attempt <= changes { (attempt, after) } else { (0, false) })
        };
        let found = between_two_readings(evidence, || {
            reads += 1;
            Ok(reads)
        });
        match want {
            Some(reads) => assert_eq!(found.unwrap(), ((0, false), reads), "{changes}"),
            None => {
                let e = found.unwrap_err();
                assert_eq!((e.exit, e.code), (75, Some("CARD-E-LOCKED")), "{changes}");
                assert!(e.message.contains("run is working"), "{e}");
            }
        }
        assert_eq!(reads, want.unwrap_or(5));
    }
}

// ---- locks ----

/// A directory with an image, and the FIFO that `export` reads in place of the other one.
fn export_through_a_fifo(name: &str) -> (PathBuf, PathBuf) {
    let dir = scratch(name);
    std::fs::write(dir.join("sp.a"), plain_image(4)).unwrap();
    let fifo = dir.join("sp.b");
    mkfifo(&fifo);
    (dir, fifo)
}

// @spec NC-GYM-CARD-PROOF-017
#[test]
fn export_holds_the_command_lock_while_it_works() {
    let (dir, fifo) = export_through_a_fifo("export-lock");
    assert!(!is_held(&dir.join("command.lock")));
    let stopped = Stopped::at_fifo(Command::new(EXE).arg("export").arg(&dir), &fifo, true);
    assert!(is_held(&dir.join("command.lock")));
    stopped.kill();
}

// @spec NC-GYM-CARD-PROOF-021
#[test]
fn a_command_killed_with_sigkill_leaves_no_lock_behind() {
    let (dir, fifo) = export_through_a_fifo("export-killed");
    let stopped = Stopped::at_fifo(Command::new(EXE).arg("export").arg(&dir), &fifo, true);
    assert_eq!(card_year(&dir, &["export", "."]).code, Some(75), "held as long as the process lives");
    stopped.kill();
    std::fs::remove_file(&fifo).unwrap();
    record(&dir, &[&plain_image(4)]);
    let e = card_year(&dir, &["export", "."]);
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(dir.join("export.bin").is_file());
}

// @spec NC-GYM-CARD-PROOF-020
#[test]
fn a_held_command_lock_refuses_a_second_holder_at_once_with_75() {
    let dir = scratch("held");
    std::fs::write(dir.join("sp.a"), plain_image(4)).unwrap();
    let mine = rundir::lock_command(&dir).unwrap();
    assert_eq!(std::fs::read(dir.join("command.lock")).unwrap(), b"", "the lock file is empty");
    let before = tree(&dir);
    // The lock stays held throughout, so a command that waited for it would never end.
    let e = card_year(&dir, &["export", "."]);
    assert_eq!(e.code, Some(75), "{e:?}");
    assert!(e.last_error_line().contains("CARD-E-LOCKED"), "{e:?}");
    assert_eq!(tree(&dir), before);
    let second = rundir::lock_command(&dir).err().unwrap();
    assert_eq!((second.exit, second.code), (75, Some("CARD-E-LOCKED")));
    drop(mine);
    assert!(rundir::lock_command(&dir).is_ok(), "dropping the lock releases it");
}

// ---- names, removals, links ----

#[test]
fn the_files_of_a_run_directory_have_the_names_of_the_design() {
    let d = Path::new("d");
    assert_eq!(rundir::image_path(d, 12), d.join("images/epoch-12.img"));
    assert_eq!(rundir::life_path(d, 3), d.join("life-3.tsv"));
    assert_eq!(rundir::seeded_kill_dir(d, 7, 25), d.join("kill-7-25"));
}

/// Results of an earlier run, and what `--fresh` keeps.
fn used_directory(name: &str) -> PathBuf {
    let dir = scratch(name);
    for d in ["images", "compare.tmp/images", "base", "kill-7-25/killed", "kill-at-0123456789abcdef"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    for f in REMOVED.iter().chain(KEPT).filter(|f| !["images", "compare.tmp"].contains(f)) {
        std::fs::write(dir.join(f), f.as_bytes()).unwrap();
    }
    for f in ["images/epoch-1.img", "compare.tmp/sp.a", "compare.tmp/images/epoch-1.img"] {
        std::fs::write(dir.join(f), b"image").unwrap();
    }
    dir
}
/// A tree without the results.
fn without_results(mut t: Tree) -> Tree {
    t.retain(|path, _| !REMOVED.iter().any(|r| path.starts_with(r)));
    t
}
const REMOVED: &[&str] = &["sp.a", "sp.b", "sp.a.tmp", "sp.b.tmp", "egress.bin", "dlq.bin", "images", "export.bin", "export.bin.tmp", "digest.txt",
    "digest.txt.tmp", "compare.tmp", "epochs.tsv"];
const KEPT: &[&str] = &[
    "ingress.bin",
    "ingress.manifest",
    "base/ingress.bin",
    "base/ingress.manifest",
    "kill-7-25/kills.txt",
    "kill-7-25/killed/sp.a",
    "kill-at-0123456789abcdef/digest.txt",
    // Locks are never removed, and what the program does not know is not its own.
    "lock",
    "command.lock",
    "life-0.tsv",
    "notes.txt",
];

// @spec NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-059, NC-GYM-CARD-PROOF-747
#[test]
fn starting_over_removes_every_result_and_keeps_the_stream_its_base_and_past_kill_runs() {
    let dir = used_directory("remove");
    let want = without_results(tree(&dir));
    assert!(KEPT.iter().all(|f| want.contains_key(Path::new(f))));
    rundir::remove_results(&dir).unwrap();
    assert_eq!(tree(&dir), want);
    rundir::remove_results(&dir).unwrap();
    assert_eq!(tree(&dir), want, "a directory without results is left as it is");
}

// @spec NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-059
#[test]
fn a_link_in_the_place_of_the_images_is_removed_and_what_it_names_is_not() {
    let dir = used_directory("remove-link");
    let outside = scratch("remove-link-outside");
    std::fs::write(outside.join("epoch-1.img"), b"of someone else").unwrap();
    std::fs::remove_dir_all(dir.join("images")).unwrap();
    std::os::unix::fs::symlink(&outside, dir.join("images")).unwrap();
    rundir::remove_results(&dir).unwrap();
    assert!(!dir.join("images").is_symlink());
    assert_eq!(std::fs::read(outside.join("epoch-1.img")).unwrap(), b"of someone else");
}

/// Records the operations and carries none out.
#[derive(Default)]
struct Recorder {
    ops: Vec<(&'static str, PathBuf)>,
    fail_at: Option<usize>,
}

impl Recorder {
    fn note(&mut self, op: &'static str, path: &Path) -> std::io::Result<()> {
        self.ops.push((op, path.to_path_buf()));
        match self.fail_at {
            Some(n) if n + 1 == self.ops.len() => Err(std::io::Error::other("planned")),
            _ => Ok(()),
        }
    }
}

impl DirOps for Recorder {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.note("remove", path)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        self.note("sync", dir)
    }
}

// @spec NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-060, NC-GYM-CARD-PROOF-430
#[test]
fn epochs_tsv_is_removed_after_every_other_file_and_the_directory_synced_after_that() {
    let dir = used_directory("remove-order");
    let mut all = Recorder::default();
    rundir::remove_results_with(&dir, &mut all).unwrap();
    let n = all.ops.len();
    assert_eq!(all.ops[n - 1], ("sync", dir.clone()));
    assert_eq!(all.ops[n - 2], ("remove", dir.join("epochs.tsv")));
    let mut removed: Vec<PathBuf> = all.ops.iter().filter(|(op, _)| *op == "remove").map(|(_, p)| p.clone()).collect();
    removed.sort();
    let mut want: Vec<PathBuf> = REMOVED.iter().map(|f| dir.join(f)).collect();
    want.sort();
    assert_eq!(removed, want);
    // The first failure ends it, so `epochs.tsv` outlives any result that could not be removed.
    for at in 0..n {
        let mut failing = Recorder { fail_at: Some(at), ..Recorder::default() };
        assert_eq!(rundir::remove_results_with(&dir, &mut failing).unwrap_err().exit, 74);
        assert_eq!(failing.ops.len(), at + 1);
    }
}

#[test]
fn a_linked_stream_shares_the_ingress_and_copies_the_manifest() {
    use std::os::unix::fs::MetadataExt;
    let dir = scratch("link");
    std::fs::write(dir.join("ingress.bin"), b"stream").unwrap();
    std::fs::write(dir.join("ingress.manifest"), b"manifest").unwrap();
    let to = dir.join("kill-1-1/reference");
    rundir::link_stream(&dir, &to).unwrap();
    let inode = |p: PathBuf| std::fs::metadata(p).unwrap().ino();
    assert_eq!(inode(to.join("ingress.bin")), inode(dir.join("ingress.bin")));
    assert_ne!(inode(to.join("ingress.manifest")), inode(dir.join("ingress.manifest")));
    assert_eq!(std::fs::read(to.join("ingress.manifest")).unwrap(), b"manifest");
}

// No command of proof-design §2 reads an ingress beside a separate manifest, so the check is tested as the function
// such a command has to call.
// @spec NC-GYM-CARD-PROOF-535
#[test]
fn an_ingress_that_is_not_the_one_its_manifest_describes_is_refused() {
    let dir = scratch("ingress-beside");
    let stream = [7u8; 256];
    let m = manifest(small_params(8), 9, Derivation::None, &stream);
    let mut flipped = stream;
    flipped[200] ^= 1;
    for (bytes, ok) in [(&stream[..], true), (&flipped, false), (&stream[..128], false), (&[&stream[..], &[7]].concat(), false), (&[], false)] {
        std::fs::write(dir.join("s.bin"), bytes).unwrap();
        let got = check_ingress(&dir.join("s.bin"), &m).map_err(|e| (e.exit, e.code));
        assert_eq!(got, if ok { Ok(()) } else { Err((65, Some("CARD-E-INGRESS-MISMATCH"))) }, "{} bytes", bytes.len());
    }
}

#[test]
fn cases_of_a_suite_come_back_in_order_and_a_panic_reaches_the_caller() {
    use nc_gym_card::proof::pool::run_cases;
    assert_eq!(run_cases((0..100).collect(), |n: u64| n * n), (0..100).map(|n| n * n).collect::<Vec<_>>());
    let caught = std::panic::catch_unwind(|| run_cases(vec![1, 2, 3], |n: u64| assert_ne!(n, 2, "case two")));
    let message = caught.unwrap_err();
    assert!(message.downcast_ref::<String>().is_some_and(|m| m.contains("case two")));
}

// @spec NC-GYM-CARD-PROOF-821
#[test]
fn a_case_that_panics_is_an_error_with_its_message_and_the_other_cases_keep_their_results() {
    use nc_gym_card::proof::pool::{guarded, run_cases};
    use nc_gym_card::proof::ProofError;
    let run = |n: u64| {
        guarded(|| match n {
            2 => panic!("case {n} fell over"),
            3 => panic!("a plain text"),
            4 => std::panic::panic_any(7u8),
            5 => Err(ProofError::new(65, "an error of its own")),
            _ => Ok(n * n),
        })
        .map_err(|e| (e.exit, e.message))
    };
    let ended = run_cases((1..=6).collect(), run);
    let error = |exit, message: &str| Err((exit, message.to_owned()));
    let want = [
        Ok(1),
        error(70, "panicked: case 2 fell over"),
        error(70, "panicked: a plain text"),
        error(70, "panicked, and gave no message"),
        error(65, "an error of its own"),
        Ok(36),
    ];
    assert_eq!(ended, want);
}

#[test]
fn hexadecimal_text_is_lowercase_and_reads_back() {
    use nc_gym_card::proof::common::{hex, unhex};
    assert_eq!(hex(&[0x00, 0x9f, 0xa0]), "009fa0");
    assert_eq!(unhex("009fa0"), Some(vec![0x00, 0x9f, 0xa0]));
    for bad in ["0", "0g", "9F", " 0", "+1"] {
        assert_eq!(unhex(bad), None, "{bad:?}");
    }
}
