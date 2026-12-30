DO NOT MERGE

(IN PROGRESS: the first line is a placeholder until the inspection is finished.)

Scratch: /tmp/claude-1000/s/932045526554/scratchpad/l4a-inspect-VTz7 (clones c = 365beae2, lane = 4efdd490, base = 52b06114).
- Scope diff 52b06114..4efdd490 over fixtures, oracle/src, wire, ops, settle, world, crates, conformance: 0 bytes.
- Case values F0-F22, T1-T12 of tests/version-3/mod.rs compared by eye with §10.3, §10.4: all agree.
- Whole leg at 365beae2 in my clone, 18:47-19:10, no suspend: 2,850 passed, 0 failed, 17 ignored, 38 targets.
- Versions 1, 2: run (plain, and --check-invariants), report x3, check (dir; two images), compare over golden, hostile, payments, hostile-payments: stdout, stderr, exit equal byte for byte between 52b06114, 4efdd490, 365beae2.
- E2E fees, hostile-fees, seeds 1-5 of --world fees: run, check, compare exit 0, 0 violations. Base check over the same fees run: 542 violations.
- Independent model: replaying ingress.bin of fees, hostile-fees gives every image (366, 364) byte for byte and every report line (576, 552) as text. fees: 208 fees on statements, 531,032 + 5,800 open = 536,832.
- Joint plants (runs/joint): seven-both -> check exit 1 V22 over hostile-fees and T13, compare exit 0; three-both -> V22 over hostile-fees, T14; cent-both -> V24/V25 over fees, hostile-fees, all cases. Oracle-only plants: check exit 0, compare exit 1.
- Command line: 60 command lines, exit codes as designed (logs/cli.log).
- Random streams: 400 (320 at v3), 80,647 oracle images, 0 wrong violations; 2,682 out of turn, 2,414 lost.
- 5-target plants running (py/plants.py, logs/prun*.log).
- Differential: 24,200 changed images of fees and hostile-fees (py/diffcheck.py), checker vs the independent invariants, by invariant and account: 0 differ. Versions 1 and 2: 5,000 changed images, 0 differ, and the base checker prints the same bytes.
- All 41 streams of §10.3/§10.4 plus five of my own (24 cycles, late cut over a year end): run --check-invariants, check, compare --epochs all exit 0.
