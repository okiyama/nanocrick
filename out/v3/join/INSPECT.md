MERGE

Closure inspection of the joined lines of rules version 3 in the card year (`gym/card-year/`): six commits, `365beae2..80e9dedc`, on `cc/v3-check`. I wrote none of it. I read the whole diff and ran everything below myself, on copies of `80e9dedc` in E = `/tmp/claude-1000/s/932045526554/scratchpad/join-inspect-8Qe3`. The lane's worktree was only read. Paths of source files are relative to `gym/card-year/`.

## Blocking findings

None.

## The eight questions

**1. The ten plants that survived last time are caught now.** I planted my own edits again, one at a time, and ran the author's six targets whole (library, `proof-compare`, `proof-check`, `run-assemble`, `proof-core`, `proof-attacks`; 1,403 tests besides one test of the git revision, see 7). Each is caught by exactly one test, the one the author names, and for nine of them I read the message: it is red because of the planted error.

| Plant | The red test says |
|---|---|
| A04 V3 counts a fee only beside the mark | V3 is reported for a statement whose mark alone was cleared |
| A10 five cycles back from cycle 13 on | V25 on a right table: expected 3,000, found 4,100 |
| A15 V25 silent with too many closed cycles | the fee of 4,099 is not reported |
| A19 a large overtaken payment is not taken | 32,001 cents: taken is false |
| A26 no floor for V24, V25 | the suite reports FAILED although its 7 cases pass, so on the missing floors |
| A27 no V24, V25 at an unclean barrier | the fee of 4,099 is not reported |
| C01 year of the day of the cut | the total of S2 is 4,100, not 7,100 |
| C03 the total restarts after twelve statements | the total of S12 is 4,100, not 41,000 |
| D02 version line behind the mutations | (message not read; the test has one assertion, the directory name) |
| D06 `--rules-version 3` beside `--fixture` | `--rules-version 3 --fixture short` was accepted |

**2. The nine lines marked `[x]`.** Each is cited by a test and holds. Eight of the nine have a test that turned red under a plant of mine; PROOF-1179 has not.

| Line | What I saw it do | My plants that were caught |
|---|---|---|
| PROOF-1063 | `attack invariants` judges `fees` at 366 of 366 barriers and `hostile-fees` at 364 of 364, at `fast`, `release` and `long` | N01 (only the first 300 barriers), N02 (`hostile-fees` at `fast` only) |
| PROOF-1064 | both halves, by the author's two tests | N03 (suite forgives one cent), N13 (`attack oracle` deaf after epoch 25), N28 |
| PROOF-1073 | 28 fee cases, 0 violations | N04, N06, N13 |
| PROOF-1074, 1075 | 17 totals in 7 cases, the same as those in rules-design 10.3 and proof-design 9.4 | N08 (account 0 for every account), N10 (one total missing) |
| PROOF-1175 | each of five bits, on an account with owed numbers and on one without: V22 alone | N14, N16, N17 |
| PROOF-1179 | the lines of F0 and of both F22 streams | none: the one I ran, N12, survives. I built two more (only the first line held whole; a line that is not printed is no failure) but did not run them, as the lock queue was hours long. The author reports q21 to q24 caught |
| PROOF-1183 | 17 overtaken cases, 0 violations | N07 (T8 left out) |
| ENGINE-RUN-201 | with the real program: a run stopped at epoch 100, then resumed under another `late_fee_first` (2001, 0) or `late_fee_repeat` (2901): `CARD-E-IMAGE-FOREIGN`, exit 65. Under the same manifest it resumes from epoch 101 and gives the digest of an uninterrupted run | N18, N19 |

The three that "rest on plants":
- **1175** is sound. One detail: a V22 that skips every table whose owed numbers are 0 (N15) is not caught by the test of 1175 but by two others in `tests/proof-check/overtaken.rs`.
- **RUN-201** needed no code, because the run tag is a hash over all manifest lines. The test checks that its two manifests differ in one line and `identity` only.
- **T13**: sound. With the checker made to accept exactly seven behind (N23) the T13 rows of `overtaken.rs` fail with "V22 required, nothing found"; the same with exactly nine (N24). With both programs crediting seven (N20) or nine (N21) they fail as well. Eight, and ten or more, are in no stream: see N22, N25, N26.

**3. `check` over the fee fixtures.** 0 violations over `fees` and `hostile-fees`, also with `check --epoch` for every one of the 366 and 364 epochs, V22, V24 and V25 being named as evaluated each time. My independent Python model replays both streams: all 730 images are equal byte for byte (apart from the run tag), and so are all 576 and 552 lines of `report statements`. So 0 is right. The checker has not stopped looking: I changed a finished run directory, resealed the image and asked `check --epoch`:

| Change, every sum moved to match | `check` |
|---|---|
| fee one cent more (newest epoch and epoch 100; both fixtures) | exit 1, V25 alone, with the right slot and values |
| fee taken away; fee on an account that pays in time | exit 1, V25 alone |
| fee on a statement 100 less | exit 1, V24, and V18 against the epoch before |
| one owed bit turned; owed numbers emptied; an owed bit where none is owed | exit 1, V22 alone |
| the payment seven behind (epoch 185) or six behind (epoch 217) credited | exit 1, V22 alone |
| a whole run by a program whose pipeline and oracle both credit seven behind | V22 alone, at all 182 epochs from 185 on |

Without `--epoch`, `check` refuses a resealed newest image with exit 65, as the design says.

**4. The two forks.** Nothing is lost by removing `CHECKED_UP_TO`. It stood only in `attack oracle`; `check` and `run --check-invariants` never had it. An unknown version cannot reach the checker: the manifest reader and `RunConstants::new` accept 1 to 3 only (`src/wire/consts.rs:6`). With a manifest of version 4, `check` (directory and single image), `run --check-invariants`, `report`, `compare` and `check-stream` all exit 65; all but `check-stream` say "rules_version is 4, this program follows 1 to 3". `export` still copies the image, since it judges nothing. A `fees` table under a manifest that says version 2 is refused as foreign. Whoever adds version 4 must extend the checker with it, because its branches read `>= 3`.
The second fork, a case fails when fewer barriers were judged than the run has, is right and works for every version (N04, N27). Its weak spot is N05 below.

**5. The attack suites** (release build). `invariants`, `fast`: 7 cases passed, 0 failed; V1 to V25 and INV-029 each with a floor equal to its count (366 and 364; V18 and V23 one fewer; V14, V15, V16 and V21 at the 366 and 358 clean barriers). `oracle`, `fast`: 98 cases passed, 0 failed; among them 28 fee cases and 17 overtaken cases, each held to pipeline values, oracle values and invariants. Beyond the request, `release` also passes: 53 and 151 cases.
"Totals in 7 cases, lines in 3" is everything the rules text states: 17 totals and 6 lines or line ends. What it leaves unheld by the suite: the year total in the other 21 fee cases and on the unstated statements of the seven; whole lines in 26 of the 28 (F0 is held by its line ends only); every line in the 17 overtaken cases, whose report only has to exit 0; every line of `fees` and `hostile-fees`. An error of `report` that shows only there passes `attack oracle`. Tests in `proof-core/fees.rs` cover part of it, and my model agreed with all 1,128 lines of the two fixtures.

**6. README line 179** is true at `80e9dedc`. I ran every command it names on a version 3 stream, made streams by both fixtures, by `--world fees` and by `--rules-version 3` with both fee flags beside `slice` and `payments`, and read the stream lists of the suites: only `oracle` and `invariants` have version 3 streams.

**7. The whole leg**, `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`: **2,870 passed, 0 failed, 17 ignored**, 38 targets, 01:59:56 to 02:16:20 on 30 December, no suspend since 18:00 the day before. The tests are the same by name as in the author's log. This ran in a git clone of `80e9dedc`. A first run in a plain `git archive` copy gave 2,866 passed and 4 failed; all four stop at "not a git repository", because they ask git for the revision. That is the copy, not the change.

**8. Versions 1 and 2.** Against the build of `52b06114` over `golden`, `hostile`, `payments`, `hostile-payments`: 108 outputs (standard output, standard error, exit codes of `run`, `report` x3, `check` x3, `compare`), the stream, manifest, egress, dead letters, `epochs.tsv` and every kept image are equal byte for byte.

## Plants of mine

38: the ten above and 28 new ones, N01 to N28. The new ones ran first against the tests nearest to them, and against all six targets when those stayed green. All ten old ones and 21 of the 28 new ones were caught, 7 survived.

| Survivor | What it means |
|---|---|
| N05 `checked` is the number of images, not what the run says | finding 1 |
| N09 a total agrees when it begins with the stated digits; N11 a lower total passes | finding 2 |
| N12 ` PAST_DUE` at the end of a stated line is not held | finding 3 |
| N22 both programs credit exactly eight behind; N25 the checker accepts exactly eight; N26 the checker accepts ten and more | finding 4 |

In all seven places the code itself is right by the runs above or by reading.

## Non-blocking findings

1. **N05**, `src/proof/compare/payments.rs:751` (`checked: epochs_checked(..)`): if `checked` were the number of kept images instead of the number in the run's line `checked`, no test would notice, and the new guard would then never fire. The code is right today. Smallest fix: in `tests/proof-compare.rs`, a program whose `run` prints a smaller number on that line, and require the case to fail.
2. **N11, N09**, `src/proof/compare/payments/worked.rs:179`: the check of the totals is only tried with a total one cent too high, which is all PROOF-1075 asks. A check that lets a lower total pass, or one with further digits, would survive. Smallest fix: one row each, one cent lower and one digit longer.
3. **N12**, `src/proof/compare/payments/worked.rs:194`: no test takes ` PAST_DUE` off the end of a printed line. Smallest fix: one more replacement in `a_line_with_the_lesser_amount_or_without_the_possible_late_fee_fails_the_case`.
4. **N22, N25, N26**, `src/proof/check.rs:731`: the test streams have payments 5, 6, 7 and 9 behind, none 8 or 10 and more. A reach that is simply too long is caught (N20, N21, N23, N24); one that is wrong at those distances alone is not. Smallest fix: rows `[8, 0]`, `[10, 0]` and `[65534, 0]` in `a_number_is_taken_once_and_within_five_of_the_highest` (`tests/proof-check/overtaken.rs:36`).


## Not verified

- That the test of PROOF-1179 turns red: read in its source and in the author's `plants.tsv`, not seen by me.
- The author's 32 plants (q01 to q32): read in `plants.tsv`, not repeated.
- The plants against targets other than the six.
- The 17 ignored tests, `attack oracle --scale long`, the whole of `attack invariants --scale long` (only its two fee cases), and the other suites.
- That every test the author calls red was red before the code (`red-1.log`): read, not repeated.

## What is left on disk

My build output and the planted binaries are removed. Logs, scripts, the source copies and some run directories remain in E (2.8 GB) and in the scratch directory of the earlier inspection (8.6 GB). Nothing was refused.
