// lane: proof-core
//! The digest, `epochs.tsv`, images, locks and removals, on files made by hand: what needs no other lane.
use crate::support::*;
use nanocrick::savepoint;
use nc_gym_card::proof::digest::{dead_letter_reasons, digest, PaymentCounts, SinkSummary, StateCounts, Summary, VERSION_LINE};
use nc_gym_card::proof::epochs::{EpochLine, Epochs, EpochsWriter, LifeLine, Mark};
use nc_gym_card::proof::image::{check_ingress, export_bytes, newest, Image};
use nc_gym_card::proof::rundir::{self, DirOps};
use nc_gym_card::run::ResumePoint;
use nc_gym_card::world::Derivation;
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
        w.life(&LifeLine { life: 1, epoch_id: 1, ingress: 10 }).unwrap();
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
    w.life(&lives[0]).unwrap();
    w.epoch(&epochs[0]).unwrap();
    w.life(&lives[1]).unwrap();
    w.epoch(&epochs[1]).unwrap();
    w.epoch(&epochs[2]).unwrap();
    let want = ["format 1\nlife\t0\t0\t0\n", &epoch_text("closed", 0, 1), "life\t1\t2\t20\n", &epoch_text("restored", 1, 2), &epoch_text("closed", 1, 11)];
    assert_eq!(tsv(&dir), want.concat());
    let read = Epochs::read(&dir).unwrap();
    assert_eq!(read, Epochs { lives: lives.to_vec(), epochs: epochs.to_vec() });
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
    for d in ["sub", "images", "compare.tmp", "base", "kill-1-2/killed"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    for f in ["egress.bin", "epochs.tsv", "digest.txt", "ingress.bin", "ingress.manifest", "images/epoch-4.img", "base/ingress.bin", "kill-1-2/kills.txt", "kill-1-2/killed/sp.a"] {
        std::fs::write(dir.join(f), f).unwrap();
    }
    std::fs::write(dir.join("sp.a"), plain_image(4)).unwrap();
    std::os::unix::fs::symlink("run", cwd.join("link")).unwrap();
    let before = tree_but_locks(&dir);
    let own = [
        "ingress.bin", "ingress.manifest", "sp.a", "sp.b", "sp.a.tmp", "sp.b.tmp", "egress.bin", "dlq.bin", "epochs.tsv", "digest.txt", "lock", "command.lock",
        "images/epoch-4.img", "images/new.img", "compare.tmp/sp.a", "base/ingress.bin", "kill-1-2/kills.txt", "kill-1-2/killed/sp.a", "sub/../egress.bin",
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
    for out in ["run/export.bin", "run/mine.img", "run/sub/egress.bin", "egress.bin"] {
        let e = card_year(&cwd, &["export", "run", "--out", out]);
        assert_eq!(e.code, Some(0), "{out}: {e:?}");
        assert!(std::fs::read(cwd.join(out)).unwrap() == plain_image(4), "{out}");
    }
}

// ---- locks ----

/// A directory with an image, and the FIFO that `savepoint export` writes through in place of its temporary file.
fn export_through_a_fifo(name: &str) -> (PathBuf, PathBuf) {
    let dir = scratch(name);
    std::fs::write(dir.join("sp.a"), plain_image(4)).unwrap();
    let fifo = dir.join("export.bin.tmp");
    mkfifo(&fifo);
    (dir, fifo)
}

// @spec NC-GYM-CARD-PROOF-017
#[test]
fn export_holds_the_command_lock_while_it_works() {
    let (dir, fifo) = export_through_a_fifo("export-lock");
    assert!(!is_held(&dir.join("command.lock")));
    let stopped = Stopped::at_fifo(Command::new(EXE).arg("export").arg(&dir), &fifo, false);
    assert!(is_held(&dir.join("command.lock")));
    stopped.kill();
}

// @spec NC-GYM-CARD-PROOF-021
#[test]
fn a_command_killed_with_sigkill_leaves_no_lock_behind() {
    let (dir, fifo) = export_through_a_fifo("export-killed");
    let stopped = Stopped::at_fifo(Command::new(EXE).arg("export").arg(&dir), &fifo, false);
    assert_eq!(card_year(&dir, &["export", "."]).code, Some(75), "held as long as the process lives");
    stopped.kill();
    std::fs::remove_file(&fifo).unwrap();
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
