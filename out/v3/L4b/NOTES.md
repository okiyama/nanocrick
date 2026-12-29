# L4b, notes

Branch `cc/v3-compare` from `52b06114`. `cc/v3-check` stood at `52b06114` too when I began (no commit of L4a).

## Where things are

- `src/proof/compare/payments/stated.rs`: the transcription of rules §10.3, §10.4 and proof §9.4 (wide cases). By hand,
  no script. No `use`, no path outside itself.
- `src/proof/compare/payments/worked.rs`: streams from it, check of the values.
- `src/proof/compare/payments/tests/worked.rs`: second list of streams; the tables of both texts are read from the
  documents by the test and compared cell by cell with `stated.rs`; the sentences are entered a second time.
- `tests/proof-matrix/fees.rs`: fixtures and floors.

## Red logs

- `red-1-lib.log`: 21 red against stubs that find nothing and an attack without the new cases. One count in a test of
  mine was wrong (48 rows for the first table of §10.4; the text has 51), corrected from the text.
- `red-2-*.log`: naming (1177), fixtures, floors, program-level tests.

## Decided on the way

- A barrier's epoch is its day of the range plus one also where CHECKPOINTs are left out (F12, F13, F17, F18), so ids
  have gaps there. The rules ask only for rising ids.
- Streams of version 3 run without `--check-invariants` until the checker follows version 3: `CHECKED_UP_TO` in
  `payments.rs`. 1073 and 1183 stay `[ ]`.

## Check of the transcription by hand

After transcribing I read `stated.rs` once more beside the rules text, value by value: all prose and both kinds of table
of §10.3 (F0 to F22, dates, "The end of each run"), the three tables of §10.4 and the table of the wide cases in proof
§9.4. That is over 400 single values, more than the 30 asked for. No difference. `due_day` of the later statements
(F19 S2 21,572 and S3 21,603; F2 S2 to S8) are not written out in the text; I worked them out from "`cut_day` is
`closing_day + 1`, and `due_day` is that of §6.4".

## Two target directories

The red tests were built into `target/debug` and run from there as built; the code was built into `target/impl`, so that
sources could go on while the lock was held by other lanes.

## First comparison of pipeline and oracle at version 3 (`attack2.log`)

`card-year attack oracle --scale fast`: 96 of 96 cases passed.

| Streams | Runs | Barriers compared |
|---|---|---|
| 28 fee streams (F0 to F22, `wide-minimum`, `wide-amount`) | 28 | 2,479 |
| 15 overtaken streams (T1 to T12) | 15, and 15 stopped at epoch 11 and resumed | 915 |
| `calendar-fees` | 1 | 123 |
| `F8-versions-2-3`, `P0-versions-2-3` | 4 | 244 |
| `fees`, `hostile-fees` | 2 | 366 and 365 |

Stated values held of each program by itself, counted at every barrier where they stand: 65,677 and 7,044 related ones
(`previous_balance`, `open_to_buy`) of the fee streams, 13,620 and 1,335 of the overtaken ones. No difference between
the programs and none between either of them and the text. No break entry was needed.

In the first run (`attack1`) all 15 T cases failed by my own driver: the run after the stop asked for the images of all
epochs, and a run ends with 2 when an earlier life committed some of them. It now asks for the epochs behind the stop.

## The floor of PROOF-1186 does not hold under mutation seed 1

`explore.log` (made with a temporary test, not committed):

- Seed 1, every kind once: 5 payments one to five numbers below the highest, **0 further below**. The one draw of
  `payment_number_ahead` moves number 3 to 8. The next payments of that account, 4 to 7, are then 4 to 1 behind.
- A payment is out of reach only when the jump passes over six numbers or more (`below(16)` of 6 or more) and a payment of
  the account follows.
- Seeds 1 to 16: the half fails for 1, 2, 4 and 10, and holds for the other twelve.
- The other floors hold for every seed tried. Seed 1: 662 LEDGER slots with owed numbers over all images, of 5 accounts;
  34 late fees that differ between the exports; `fees` has none owed.

Proposal, smallest first: mutation **seed 3** in PROOF-1085 (4 near, 2 far, 629 slots with owed numbers, 36 fees that
differ). Or seed 1 with `payment_number_ahead` twice (9 near, 2 far, 846, 56). Neither is made: PROOF-1085 names seed 1 and
the count 1. When it is made, take `#[ignore]` off `hostile_fees_has_a_payment_that_comes_more_than_five_numbers_late`.

## Left alone

- `tests/alloc.rs` has no stream of version 3; the look back test of `tests/settle` ends at cycle 12; the README still says
  that the pipeline and the generator lack version 3 (`TODO.md`).

## Plants (`plants.py`, `plants-1.log`, `plants-2.log`, `plants-3.log`, `plant-639.log`)

One defect at a time, built from the committed sources and run under the lock. 57 caught, 1 not a defect: the kinds of version 2 for
`hostile-fees`, because version 3 adds no kind (`mutation_kinds(2)` and `(3)` are the same list). In its place: the last kind
left out, and every kind twice; both caught. PROOF-639: a directory `fixtures/fees` with a text in it, caught.
Ten of them are defects in `src/settle` and `src/ops`, seen by the suite through the program a user runs. None of these
places was committed changed: `git diff 52b06114 HEAD` is empty for them and for `oracle/src`.

## The whole leg

First run at `cd142cf5` (`leg-cd142cf5.log`): 2,803 passed, 1 failed, 18 ignored. The failure was the source scan: a test
of mine used `HashSet`, which the house rules forbid. Corrected; the second run is below.

Second run at the head `87f7077f` (`leg-87f7077f.log`, 11:21 to 11:36, no suspend, clean tree): **2,804 passed, 0 failed,
18 ignored** (before: 2,680, 0, 17). By name (`names.py`) against `leg7-0df5b169.log`: no test changed its outcome; 146 new
names, some of them the world lane's; 21 names gone, none of which was in my base `52b06114` (the world lane renamed
them). The new ignored test is the second half of PROOF-1186.

Test seconds in the targets this lane changed: lib 29 to 51, `proof-compare` 18 to 44, `proof-matrix` 123 to 151; together about
75 s more, part of it the world lane's and the machine's load.

Not run: the scales `release` and `long`; anything with the checker or the report at version 3.

## `hostile-fees` under mutation seed 3 (head `cf200291`)

The coordinator took the proposal: the floor stands, PROOF-1085 and proof §3 name seed 3. `cc/v3` at `29448e9f` is merged.

| | seed 1 (`seed1.log`) | seed 3 (`seed3.log`) |
|---|---|---|
| Accepted or rejected PAYMENTs in the stream | 504 | 503 |
| 1186: one to five behind, further behind | 5, **0** (test red) | 4, 2 |
| 1187: LEDGER slots with owed numbers over all images | 662, 5 accounts | 629, 5 accounts |
| 1188: owed numbers in `fees` | none | none |
| 1098: late fees that differ between the exports | 34 | 36 |
| 1083: barriers compared with the oracle | 365 | 364 (`attack3.log`, 96 of 96 cases) |

The numbers in the sections above were measured under seed 1. No test holds any of these counts; they are floors.

Leg at `cf200291` (`leg-cf200291.log`, 11:52 to 12:11, no suspend, clean tree): 2,806 passed, 0 failed, 17 ignored. By name against
`leg-87f7077f.log`: one test from ignored to ok (the second half of 1186); 5 names gone and 6 new: one is my rename
(`…_under_seed_one` to `…_seed_three`), the others the world lane's in `tests/world-check.rs`.

Found on the way, not changed (README is a shared file): README line 179 says that `generate` has no flag that makes a
version 3 stream and that no attack suite uses one. `generate --fixture fees` makes one (run, exit 0), and `attack oracle`
runs them.
