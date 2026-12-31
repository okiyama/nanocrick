import sys
p=sys.argv[1]+'/gym/card-year/tests/proof-matrix/expiry.rs'; s=open(p).read()
a='''    let stdout = String::from_utf8(output.stdout).unwrap();
    let printed = stdout.lines().rev().find_map(|line| line.strip_prefix("digest")).map(str::trim);
    assert_eq!(printed, Some(hex(digest::sha256(&bytes)).as_str()));
}
'''
assert s.count(a)==1
s=s.replace(a,a+'''
/// A change to the generator, a mutation, the pipeline or the output forms at version 4 shows here, also where the oracle
/// changes with it. The two mutated streams have dead letters.
#[test]
fn the_runs_of_the_three_fixtures_of_version_four_print_the_digests_held_here() {
    for (name, held) in [
        ("expiry", "1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f"),
        ("hostile-expiry", "a83e48a471598377e3c40d68a0b2abbcee05a77274aa7d0c09f254ce0dafd774"),
        ("hostile-expiry-clearing_after_expiry", "4f4c0a5d87d378e924f5cdc5b5b8d775b4f9375eb6184a0c595feb5657adc8a4"),
    ] {
        let dir = scratch(&format!("held-{name}")).join("run");
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_card-year")).args(["run", "--fixture", name, "--dir"]).arg(&dir).output().unwrap();
        assert!(output.status.success(), "{name}: {}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        let printed = stdout.lines().rev().find_map(|line| line.strip_prefix("digest")).map(str::trim);
        assert_eq!(printed, Some(held), "{name}");
    }
}
''')
open(p,'w').write(s)
