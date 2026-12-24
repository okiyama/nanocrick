// lane: proof-check
//! What `check` prints and how it ends, on hand-built tables and without a file.

use super::*;
use crate::proof::check::tests::{appr, irregular, worked_example, Hand};

/// An image with its header, of the given epoch, whose CHECKPOINT is record 9.
fn image(t: &Hand, epoch_id: u64) -> (SavepointHeader, Vec<u8>) {
    let mut h = t.header();
    h.epoch_id = epoch_id;
    h.ingress_record_offset = 10;
    (h, t.slots.clone())
}

fn bytes(image: &(SavepointHeader, Vec<u8>)) -> Bytes<'_> {
    (&image.0, &image.1)
}

/// An image outside a run directory.
fn outside<'a>(t: &'a Hand, image: &'a (SavepointHeader, Vec<u8>)) -> Subject<'a> {
    Subject { constants: &t.constants, well_formed: false, image: bytes(image), barriers: None, egress: None, previous: None, others: Vec::new() }
}

fn run(subject: &Subject<'_>) -> (CommandEnd, String) {
    let mut out = Vec::new();
    let end = judge(subject, &mut out).unwrap();
    (end, String::from_utf8(out).unwrap())
}

/// Whether one line of the output says that this invariant was skipped.
fn says_skipped(out: &str, name: &str) -> bool {
    out.lines().any(|l| l.contains("skipped") && l.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_').any(|w| w == name))
}

// @spec NC-GYM-CARD-PROOF-182, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-466, NC-GYM-CARD-PROOF-558
#[test]
fn an_image_outside_a_run_directory_passes_with_v14_to_v17_named_as_skipped() {
    let t = irregular();
    let (end, out) = run(&outside(&t, &image(&t, 34)));
    // Neither a failure nor "unavailable", which would be exit 2.
    assert_eq!(end, CommandEnd::default());
    for name in ["V14", "V15", "V16", "V17", "V18", "recon_breaks", "ticks_ignored", "approval_flags"] {
        assert!(says_skipped(&out, name), "{name}\n{out}");
    }
    for name in ["V1", "V13", "INV-029"] {
        assert!(!says_skipped(&out, name), "{name}\n{out}");
    }
}

// @spec NC-GYM-CARD-PROOF-187, NC-GYM-CARD-PROOF-189
#[test]
fn a_violation_is_a_failed_check_that_names_everything_needed_to_find_it() {
    let t = irregular();
    // Slot 12 is the open approval; no other number of the line is 12.
    let slot = t.approval(0, 3);
    assert_eq!(slot, 12);
    let bad = t.with(slot, appr::HOLD, 3_999);
    let (end, _) = run(&outside(&bad, &image(&bad, 34)));
    let line = end.failed.iter().find(|f| f.contains("V8")).unwrap_or_else(|| panic!("{:?}", end.failed));
    let words: Vec<&str> = line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').collect();
    for word in ["V8", "34", "12", "hold", "4000", "3999"] {
        assert!(words.contains(&word), "{word} in {line}");
    }
}

/// An earlier table and the checked one, which breaks no invariant alone and V18 against the earlier.
fn reopened() -> (Hand, Hand) {
    let now = irregular();
    let slot = now.approval(0, 5);
    // Declined at the earlier barrier, pending now.
    let mut earlier = now.with(slot, appr::STATE, 3);
    earlier.put(slot, appr::LEGS, 1);
    (earlier, now)
}

// @spec NC-GYM-CARD-PROOF-183, NC-GYM-CARD-PROOF-189
#[test]
fn the_previous_image_makes_v18_part_of_the_check() {
    let (earlier, now) = reopened();
    let (checked, good, bad) = (image(&now, 34), image(&now, 33), image(&earlier, 33));
    let (end, out) = run(&Subject { previous: Some(bytes(&good)), ..outside(&now, &checked) });
    assert_eq!(end, CommandEnd::default());
    assert!(!says_skipped(&out, "V18"), "{out}");
    let (end, _) = run(&Subject { previous: Some(bytes(&bad)), ..outside(&now, &checked) });
    assert_eq!(end.failed.len(), 1, "{:?}", end.failed);
    assert!(end.failed[0].contains("V18"));
}

// @spec NC-GYM-CARD-PROOF-465
#[test]
fn a_previous_image_that_is_not_of_an_earlier_epoch_is_a_usage_error() {
    let t = irregular();
    let checked = image(&t, 34);
    for epoch in [34, 35] {
        let previous = image(&t, epoch);
        let e = judge(&Subject { previous: Some(bytes(&previous)), ..outside(&t, &checked) }, &mut Vec::new()).unwrap_err();
        assert_eq!(e.exit, 64, "epoch {epoch}");
    }
}

/// PROOF-183 names the image of `--previous`, PROOF-185 the latest of all earlier ones: each is compared.
// @spec NC-GYM-CARD-PROOF-183, NC-GYM-CARD-PROOF-185
#[test]
fn v18_uses_the_latest_earlier_image_of_the_directory_and_the_one_the_user_names() {
    let (earlier, now) = reopened();
    let checked = image(&now, 34);
    let verdict = |previous: Option<(&Hand, u64)>, others: &[(&Hand, u64)]| {
        let previous = previous.map(|(t, e)| image(t, e));
        let others: Vec<_> = others.iter().map(|(t, e)| image(t, *e)).collect();
        let subject = Subject { previous: previous.as_ref().map(bytes), others: others.iter().map(bytes).collect(), ..outside(&now, &checked) };
        let (end, out) = run(&subject);
        (end.failed.iter().any(|f| f.contains("V18")), says_skipped(&out, "V18"))
    };
    // The latest earlier image decides, wherever it stands in the list.
    assert_eq!(verdict(None, &[(&now, 1), (&earlier, 33), (&now, 32)]), (true, false));
    assert_eq!(verdict(None, &[(&earlier, 1), (&now, 33)]), (false, false));
    // An image of the same or a later epoch is no earlier barrier.
    assert_eq!(verdict(None, &[(&earlier, 34), (&earlier, 35)]), (false, true));
    // The named image is compared although the directory holds a later one, and the other way round.
    assert_eq!(verdict(Some((&earlier, 1)), &[(&now, 33)]), (true, false));
    assert_eq!(verdict(Some((&now, 1)), &[(&earlier, 33)]), (true, false));
}

/// A run directory: the egress and the barriers of the ingress are known.
fn in_directory(t: &Hand, well_formed: bool, barriers: &[(u64, bool)]) -> (CommandEnd, String) {
    let (checked, egress) = (image(t, 34), t.egress_bytes());
    // The image's own barrier is record 9, epoch 34.
    let barrier = |&(position, clean): &(u64, bool)| (position, Barrier { epoch_id: if position == 9 { 34 } else { position }, clean });
    let barriers = barriers.iter().map(barrier).collect();
    run(&Subject { well_formed, barriers: Some(&barriers), egress: Some(&egress), ..outside(t, &checked) })
}

// @spec NC-GYM-CARD-PROOF-180
#[test]
fn the_output_counts_the_clean_barriers_and_the_others() {
    let (end, out) = in_directory(&irregular(), false, &[(3, true), (5, false), (6, false), (9, true), (12, true)]);
    assert_eq!(end, CommandEnd::default());
    let line = out.lines().find(|l| l.contains("clean")).unwrap_or_else(|| panic!("{out}"));
    let numbers: Vec<&str> = line.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).collect();
    assert_eq!(numbers, ["3", "2"], "{line}");
}

// @spec NC-GYM-CARD-PROOF-175, NC-GYM-CARD-PROOF-176, NC-GYM-CARD-PROOF-184
#[test]
fn in_a_run_directory_v17_is_evaluated_and_v14_to_v16_as_the_images_own_barrier_allows() {
    let mut t = irregular();
    let (_, out) = in_directory(&t, false, &[(3, false), (9, true)]);
    assert!(["V14", "V15", "V16", "V17"].iter().all(|n| !says_skipped(&out, n)), "{out}");
    let (_, out) = in_directory(&t, false, &[(3, true), (9, false)]);
    assert!(["V14", "V15", "V16"].iter().all(|n| says_skipped(&out, n)), "{out}");
    assert!(!says_skipped(&out, "V17"));
    t.egress.pop();
    let (end, _) = in_directory(&t, false, &[(9, true)]);
    assert!(end.failed.iter().any(|f| f.contains("V17")), "{:?}", end.failed);
}

/// V14 to V16 are not evaluated for such an image, so without the failed check its exit code would be 0.
// @spec NC-GYM-CARD-PROOF-723
#[test]
fn an_image_that_names_no_barrier_of_the_ingress_fails_in_a_run_directory_and_not_outside_one() {
    let t = irregular();
    let egress = t.egress_bytes();
    let checked = image(&t, 34);
    let barrier = |epoch_id| Barrier { epoch_id, clean: true };
    // The right barrier; no barrier at record 9; one of another epoch there, though 34 stands elsewhere.
    for (barriers, fails) in [
        (BTreeMap::from([(9, barrier(34))]), false),
        (BTreeMap::from([(8, barrier(34))]), true),
        (BTreeMap::from([(8, barrier(34)), (9, barrier(35))]), true),
        (BTreeMap::new(), true),
    ] {
        let (end, out) = run(&Subject { barriers: Some(&barriers), egress: Some(&egress), ..outside(&t, &checked) });
        assert_eq!(end.failed.len(), usize::from(fails), "{barriers:?}: {:?}", end.failed);
        assert!(!fails || end.failed[0].contains("offset 10") && end.failed[0].contains("epoch 34"), "{:?}", end.failed);
        assert!(out.contains("violations 0"), "{out}");
    }
    assert_eq!(run(&outside(&t, &checked)).0, CommandEnd::default());
}

/// Both comparisons of V18 may find the same violation.
// @spec NC-GYM-CARD-PROOF-183, NC-GYM-CARD-PROOF-185
#[test]
fn a_violation_against_both_earlier_images_is_reported_once_and_one_against_either_is_not_lost() {
    let (earlier, now) = reopened();
    // Against this one, slot 9 went back as well.
    let worse = earlier.with(now.approval(0, 0), appr::STATE, 3);
    let (checked, named, latest) = (image(&now, 34), image(&earlier, 1), image(&worse, 33));
    for (named, latest) in [(&named, &latest), (&latest, &named)] {
        let mut named = named.clone();
        let mut latest = latest.clone();
        (named.0.epoch_id, latest.0.epoch_id) = (1, 33);
        let (end, _) = run(&Subject { previous: Some(bytes(&named)), others: vec![bytes(&latest)], ..outside(&now, &checked) });
        assert_eq!(end.failed.len(), 2, "{:?}", end.failed);
    }
}

// @spec NC-GYM-CARD-PROOF-181
#[test]
fn an_unclean_barrier_anywhere_in_a_well_formed_stream_is_a_failure() {
    let t = worked_example();
    assert_eq!(in_directory(&t, true, &[(3, true), (9, true)]).0, CommandEnd::default());
    for unclean in [[(3, false), (9, true)], [(3, true), (9, false)]] {
        let (end, _) = in_directory(&t, true, &unclean);
        assert!(end.failed.iter().any(|f| f.contains("clean")), "{:?}", end.failed);
        assert_eq!(in_directory(&t, false, &unclean).0, CommandEnd::default());
    }
}
