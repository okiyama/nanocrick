//! The inspector's own look at the set `standin`: its bytes, its counts, what `check` says, and how many targets the kinds 54 to
//! 64 find in it, to set beside the third model's numbers. Copied to gym/card-year/tests/inspect.rs of a clone.
use nc_gym_card::world::{check, generate, mutate, MutationRequest, WorldParams};
use std::path::Path;

#[test]
fn the_set_standin_as_this_generator_makes_it() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("inspect-standin");
    let _ = std::fs::remove_dir_all(&root);
    let base = root.join("base");
    let manifest = generate(&WorldParams::standin(), &base).unwrap();
    let sha: String = manifest.ingress_sha256.iter().map(|b| format!("{b:02x}")).collect();
    println!("standin: sha256 {sha}");
    println!("standin: records {:?}", manifest.records);
    println!("standin: world {:?}", manifest.world);
    println!("standin: check {:?}", check(&base.join("ingress.bin"), &manifest));
    // The third model's numbers of targets (its lines `kind K ... targets T of 8`).
    for (kind, targets) in [("advice_lost", 199), ("advice_late", 76), ("answer_legs_differ", 1_530), ("late_request_answered", 262), ("answered_request_late", 1_268)] {
        for (count, name) in [(targets, "all"), (targets + 1, "one-more")] {
            let asked = MutationRequest { seed: 1, kinds: vec![(kind.to_string(), count)] };
            let got = mutate(&base, &root.join(format!("{kind}-{name}")), &asked);
            println!("standin: {kind} x {count}: {}", match got { Ok(m) => format!("ok, {} records", m.records.total), Err(e) => format!("exit {}", e.exit) });
        }
    }
}
