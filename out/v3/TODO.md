# Version 3: carried forward from inspections

Each item names where it came from and which lane takes it.

## For L4a (check, report) — from `L3b/INSPECT.md` and `L3b/NOTES.md`

- `src/proof/check.rs:276` and `:285` treat payments as 0 at version 3, so `check` reports false V2, V3 and V4 breaks (seen in a run).
- `minimum_payment` in the checker ignores the fee.
- V22 needs the owed numbers and the highest number taken; V24 and V25 are missing; the fee in V2/V4.
- Thirteen places in `src/proof` test `== 2` (list in `L3b/NOTES.md`); `arrived_payments` and `check.rs:266` merely compile at version 3.
- The command line: `--world fees`, `--rules-version 3`, the late-fee flags (`L3c` report: `proof/cli.rs`).

## For L4b / L5 (comparison, fixtures, attacks)

- No comparison with the oracle at version 3 has been made anywhere yet, nor a `card-year run` with a non-zero fee.
- `tests/alloc.rs` has no version 3 stream. The L3b inspector added five in a clone and counted 0 allocations; put such streams into the repository's test.
- The fee look-back test stops at cycle 12: a plant that shortens the look back from cycle 13 on passes. The code is right; add a longer case (`L3b/INSPECT.md`, missed plant).
- Stream lists and mutants of version 3.
- README: says the generator lacks version 3 (`L3c` report).

## After the three L3 lanes are merged together

- `card-year run` on `cc/v3-pipe` alone accepts a hand-made version 3 manifest without fee amounts and runs it with both at 0. The world lane refuses such a manifest in the reader (B-104). Recheck on the merged tree.
- `check` at version 3 exits 0 with 0 violations on `fees` on `cc/v3-world` alone while `run` and `compare` exit 1. Recheck on the merged tree.

## For L6 (closing)

- On the line the lines of the suite `errors` (PROOF-935 to 954, 1110 to 1119, 1160, 1161) and PROOF-269, 407, 412 are `[ ]`. Find the gap that keeps each open, or mark it.
- `src/proof/compare/payments.rs:721` says "both rules versions".

## From the world lane's fix round (`L3c/FIXES.md`, head `29448e9f`)

- First run of `fees` end to end on the merged tree, release build: `run` exit 0, no dead letters, 208 late fees; `compare` exit 0 at all 366 epochs; `check` exit 1 with 542 violations (the checker does not follow version 3 yet: L4a). A hand-made version 3 manifest without fee amounts: exit 65.
- No test names ENGINE-RUN-201 (the inspector's closing condition 2 holds by command only).
- The README paragraph on what `check` and `report` do at version 3 waits for L4a.

## From the comparison lane (`L4b`, head `cf200291`)

- README line 179 says no command makes a version 3 stream of a fixture; `generate --fixture fees` does, and `attack oracle` uses such streams. For L6, or the check lane's README paragraph.
- Runs at version 3 go without `--check-invariants` until `CHECKED_UP_TO` is raised: the joining step, after L4a.

## From the inspection of the comparison lane (L4b), 29 Dec

- Joined step: plant "a payment seven or more behind is credited" in both programs and require that V22 of the checker reports it (PROOF-1063). The comparison alone cannot see a defect both programs share where the text states no value; the follow-up on `cc/v3-compare` adds the stated examples.
- PROOF-1072, 1079, 1081, 1182: only the author's plants defend them; the whole-diff inspection (L6) plants against them itself.
- The inspector ran `pkill -f 'python3 last.py'` without listing matches first (about 13:30). No lane reported a lost process; told to Julian.
- The independent model's script `out/v3/L2-inspect/model/.../stated.py` has a fixed list at line 165 (`T3b, T6b`) that lacks T13, so it exits 1 on the text as it now stands; with T13 added it agrees 3,023 of 3,023 (closure check, `L4b/INSPECT-2.md`). The model was left unchanged. Whoever next uses it adds T13 there and says so.
- Completeness of the stated values (PROOF-1070): a new sentence of the text entered in neither list, or a value removed from both, goes unnoticed. Defended for today's text only.
