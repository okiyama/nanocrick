# README and RESULTS.md of the card year: claims, plan, open questions

Branch `cc/readme-truth`, cut from `f37b083`. Phase 1 was reading only: no cargo and no test binary ran. The README commit
of phase 1 changes `gym/card-year/README.md` alone.

## 1. The claims

"Cloud" means a report of the session of 25 December (`out/card-year-next/`, `HANDOVER.md`), on two cores. I read it and did not repeat it.

### `gym/card-year/README.md` as it stood at `f37b083`

| Claim | Verdict | Ground | Done |
|---|---|---|---|
| "All nine suites passed in the run made for this README" | Misleading, and stale. That run has no row. `attack all` has ten suites since `errors` (`suite.rs`, `ALL_IN_PROCESS`) | `RESULTS.md` has nine suites at `fast` and `release` and `kills` at `long`, all pass, all at `92e99d8` | Replaced by a paragraph on what was run |
| "the nine suites in `all`" | False at `f37b083`, true at `92e99d8` | as above | Replaced |
| "`external` and `mutants` have no row there" | True; `errors` has none either | `RESULTS.md` | Extended |
| `rerun.sh` "makes the tables of that file again" | Half true: the measurements only, not *Attack runs* | `rerun.sh`, header | Corrected |
| Suite table | Incomplete: `errors` missing. The row of `power` reads as if power cuts were survived | B-072; proof design 13.2 | Row added, `power` qualified |
| Not attacked: "errors from a sink while the process lives on" | False since `errors` landed, for files in memory | proof design 6.6 and 13.2 | Replaced by what is still not attacked |
| `sim`, `power`, `barriers` "let through" B-041 to B-044, B-069 to B-071 | True only of older revisions: all seven are fixed | `BREAKS.md` | Corrected |
| "Damage to output already committed is not noticed at resume" | True for altered bytes (B-003); a file that is too short is refused | `BREAKS.md` | Moved to *Open breaks*, sharpened |
| The engine "claims that its state survives … storage faults" | True as a statement of the claim; the claim is broken by B-072 | `BREAKS.md` | Said in the next sentence |
| January digest `fd486ba3…` | True at `f37b083` (cloud); held by the test of PROOF-757 | `january.txt` | Kept |
| `UNLOGGED` cut off with "…" (cold reader 8) | Omission: 61 requests got no decision | `january.txt`; 20734 + 9336 + 61 = 30131, the count in `RESULTS.md`; HR-7, `burst_size_max = 20` | Full line and two sentences |
| "Each death is a `SIGKILL`" (cold reader 6) | True, but the process sends it to itself | proof design 5 | Said |
| Kill list and "resumed from epoch 23" of step 2 | Not verified at `f37b083` | | Phase 2, step 8 |
| "What a run survives is the death of its process" | True; loss of power was not mentioned | B-072, B-095 | Said |
| Limits on threads, memory, output | True (B-080, B-081, B-082, mitigated) | `BREAKS.md` | Kept; the open parts are listed |
| `check`: 32 clean, 0 violations; `compare`: 32 epochs equal | `check` true at `f37b083` (cloud). `compare` seen only at `71529fc` | `HANDOVER.md` | B-085 named. Phase 2, step 8 |
| The reports of account 7 | Not verified | | Phase 2, step 8 |
| Year: both commands end in the digest of `RESULTS.md` | True at `f37b083` (cloud: 187 s, and 416 s under `--kill-seed 7`) | `year.txt`, `HANDOVER.md` | Kept. Added what the digest does not show (cold reader 7) |
| `payments` digest `9d2750f6…` | True at `f37b083`: PROOF-757 passed in the cloud suite run | `suite.log` | Kept |
| "native Linux … not covered" | True of the recorded rows. This laptop is native Linux, so phase 2 changes it | | Left for phase 2 |
| The oracle is "written from the rules text alone" | Nothing in the repository can show it (cold reader 10); the package has no dependency | | Left: a matter of `AGENTS.md`, not of this file |

Cold reader 4, 5, 6, 7 and 8 were right about this tree and are dealt with. Its "31 commits behind" was measured at `71529fc`;
at `f37b083` it is 94 commits, 79 of them no merges, 35 of those touching `gym/card-year/src`. Nothing under `crates/`,
`conformance/` or `gym/card-year/oracle/` differs from `92e99d8`.

### Root `README.md`, section *Showpiece: the card year*

No false claim found, not edited. "Prints the same digest" is shown over the year at `f37b083`; over January under
`--kill-seed 7` I have no run at this revision (phase 2, step 8).

### Breaks that are not simply fixed, at `f37b083`

- **Open, 14:** B-003, B-013, B-019, B-021, B-033, B-047, B-072, B-075, B-076, B-085, B-088, B-089, B-090, B-095. All are named in the README.
- **Mitigated, part left open, bearing on a claim:** B-074, B-080, B-081, B-082, B-093. Named.
- **Mitigated by the card year, engine unchanged:** B-001, B-002, B-004, B-006 to B-010, B-012. Named as one group.
- **Mitigated, no claim of the README touched:** B-017, B-018, B-037, B-061, B-062, B-063. Not named.
- **Not reproduced:** B-023, B-068. Not named.
- All others: fixed. No status is "accepted"; PROOF-405 does not allow it.

## 2. What constrains the two files

- **PROOF-757** (`a_run_of_slice_and_of_payments_prints_the_digests_the_readme_shows`, `tests/proof-matrix.rs`): the README
  must hold both digests. It does, by `grep`; the test itself was not run. No other test reads the README.
- **Proof design 13.2, last line:** no other document states a claim of that table as holding.
- **PROOF-398 to 402, 521 to 523, 642, 673, 674, 791, 792, 796 to 799, 972 to 974:** form and writing of `RESULTS.md`. PROOF-820: no `--record` with `--case`.
- **Proof design 15:** "The release and long tiers run before a line is recorded in `RESULTS.md`." The file as recorded holds only `kills` at `long`. Question 2.
- **`AGENTS.md` invariant 8 and the HLD's *Reference Hardware Profile*:** measurements are stated against the i5-12600K box, under WSL2 or native Linux, with the platform declared.

I found no requirement line that disagrees with the edited README. No intent text was changed.

## 3. How `RESULTS.md` is made

| Section | Written by | Revision it states | Stale |
|---|---|---|---|
| *Measurements* | `rerun.sh`, which builds and calls `measure --results`. Replaces the whole section | Compiled into the program; `+` when the tree has a change outside `RESULTS.md` | Yes, `92e99d8` |
| *Measurements, year* | `rerun.sh --world year --runs 1`. Replaces the whole section | The same | Yes, `92e99d8` |
| *Attack runs* | `attack … --record`. Appends one row per suite | The working tree's HEAD at that moment, not the program's: the build must be current | Yes, `92e99d8` |

- Nothing in the file is written by hand. Text between the heading *Attack runs* and its table is kept by both writers (`evidence.rs`, read, not tried).
- `measure` holds `target/card-year/measure.lock`, waits up to 600 s for a one-minute load of at most 1.00 before each timed run,
  and ends with exit 2 when that never comes. Writers lock `gym/card-year/` while they write.
- A row of *Attack runs* names no platform. Nor does the tool keep two platforms: a new measurement replaces the old one.

## 4. Durations I can support

- All that the file holds now was made in at most 40 minutes on the reference machine: `92e99d8` was committed at 04:30:39 and
  the results at 05:10:49. Of that, the January measurement took 105 s and the year's 502 s by the raw clock, builds apart.
- Budgets of proof design 15, on the reference machine, not measurements: fast 5 min (debug), release 15 min, long 2 h.
- Two-core cloud machine: the year 187 s, the year under 25 kills 416 s.
- **No time is known for this laptop** (i7-1255U, 12 logical cores, 15 GB, native Linux, rustc 1.101.0), nor for `errors` at `release` or
  anything but `kills` at `long`. `barriers` at `long` has never been run and plans about eight times the cases of `release`.

## 5. Commands for phase 2, in order

The tree must be clean and stay clean: commit the README first, and leave no untracked file. The recorded revision is then the
commit on this branch; it differs from `f37b083` in the README only.

```sh
export PATH="$HOME/.cargo/bin:$PATH"; cd /home/julian/Projects/nanocrick-readme-truth
# 1. build as rerun.sh does, without measuring into RESULTS.md            time unknown (full release build)
export CARD_YEAR_REVISION=$(git rev-parse HEAD | cut -c1-12) CARD_YEAR_COMPILER="$(rustc -V)"
test -z "$(git status --porcelain)" && rm -rf target/release/.fingerprint && cargo build --release -p nc-gym-card
B=target/release/card-year; L=target/readme-truth; mkdir -p $L
# 2. ten rows, scale fast                                                 time unknown here
$B attack all --scale fast --record 2>&1 | tee $L/fast.log
# 3. ten rows, scale release                                              budget 15 min on the reference machine
$B attack all --scale release --record 2>&1 | tee $L/release.log
# 4. one row, kills long: January under 300 kills, the year under 100     within the 40 min above on the reference machine
$B attack kills --scale long --record 2>&1 | tee $L/kills-long.log
# 5. one row, oracle long: the README's claim about the year              time unknown
$B attack oracle --scale long --record 2>&1 | tee $L/oracle-long.log
# 6. one row, external                                                    time unknown
$B attack external --scale long --record 2>&1 | tee $L/external.log
# 7. measurements of this laptop, outside the repository's file           reference: 105 s and 502 s, plus waiting for the load
$B measure --results $L/RESULTS-laptop.md
$B measure --results $L/RESULTS-laptop.md --world year --runs 1
# 8. the README's own commands, compared line by line with its text       year: 187 s and 416 s on the cloud machine
$B run --dir target/card-year/demo;  $B run --kill-seed 7 --dir target/card-year/demo
$B check target/card-year/demo;      $B compare target/card-year/demo --epochs all
$B report statements target/card-year/demo --account 7; $B report decisions target/card-year/demo --account 7
$B run --world payments --dir target/card-year/demo-payments; $B run --world payments --kill-seed 7 --dir target/card-year/demo-payments
$B run --world year --dir target/card-year/year; $B run --world year --kill-seed 7 --dir target/card-year/year
# 9. the test that reads the README (debug build)
cargo test -p nc-gym-card --test proof-matrix a_run_of_slice_and_of_payments_prints_the_digests_the_readme_shows
```

`tee` hides the exit code: read the result line of each block and the new rows. Nothing else may run beside steps 2 to 7. A
lone failure is rerun alone before it counts and gets a `BREAKS.md` entry either way; a failed `--record` still appends a `FAIL` row, which stays.

**What is overwritten:** steps 2 to 6 append 23 rows to `RESULTS.md` and empty `target/tmp/attack-<suite>`. Step 7 leaves
`RESULTS.md` alone. On the reference machine, `gym/card-year/rerun.sh` and `gym/card-year/rerun.sh --world year --runs 1`
replace the two measurement sections and nothing else.

**Then by hand:** two sentences under *Attack runs* that say which revision's rows come from which machine; in the README, the
paragraph *What was run*, and the line *Other machines* together with the row "R9, in part" of proof design 13.2, since native
Linux is then covered by the suites; and any output of step 8 that differs.

## 6. Questions for Julian

1. **Whose machine do the measurements describe?** (a) Keep the reference machine's sections at `92e99d8` until
   `rerun.sh` runs there, and record only the attack rows here, which are verdicts and counts and not speeds. (b) Replace them with this
   laptop's: the revision is right, but the HLD, `AGENTS.md` invariant 8 and the README then name another machine. (c) Both side by side:
   needs a change to the tool and its requirements. **Recommendation: (a)**, with the two `rerun.sh` calls on the desktop, 10 minutes
   of measuring plus builds. The plan above follows (a); it replaces nothing. The cost: until then the measurements stay at `92e99d8`,
   so this half of the instruction is not met from this laptop.
2. **How much of the long tier?** Read literally, proof design 15 asks for all of it before a line is recorded, and the present file does
   not meet that. **Recommendation:** steps 4 to 6 now, the rest and `mutants` in a night run, and a ruling on whether that sentence stays.
3. **The old rows of `92e99d8`: keep or remove?** **Recommendation: keep.** The table is made to be appended to, and each row names its revision.
