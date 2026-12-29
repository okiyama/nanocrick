# Rules version 3 on the card-year line: plan

Written 28 December 2026. Line: `cc/card-year` at `0a9ee75c`. Nothing was changed in any branch.
Beside this file: `CONFLICTS.md` (every conflict and its resolution), `LINES.md` (every line, file and example the two fold-ins touch), `glue.patch`, `failed-at-merge.txt`, `five-bits-model.py`.
Requirement ids are written without their prefix `NC-GYM-CARD-`.

## 0. The short of it

- Version 3 has its text, a finished oracle and failing tests for part of the pipeline. **It has no pipeline code at all.** The generator, checker, comparison, report, attack suites, README and RESULTS are also still to do. 342 requirement lines are open.
- Two branches hold everything: `origin/claude/a6-oracle` and `origin/cc/m-a6-pipe`. The other four are contained in them.
- The merge conflicts in six documents (16 places) and in no code. One more file (9 places) conflicts once `cc/rules-cite-port` lands.
- The five bits are free, and the rule works in a model. But the fold-in is not "text plus one operator": the settlement step reads all 48 bits as money, and two existing requirement lines become false.
- The statement phrase is small: two requirement lines and one place in the code.
- Recommended: ten lanes in seven steps on a side branch, `cc/v3`, which the line takes as one merge when the whole gate is green. One tiny lane must come first, because it records texts that only a program without version 3 may make.

## 1. What exists

### 1.1 The branches

All six leave the line's history at `96926b41`; the line is 103 commits further.

| Branch | Head | Commits since | Contains | Adds |
|---|---|---|---|---|
| `origin/cc/m-a6-proof` | `9e41b975` | 3 | rules text | proof text |
| `origin/cc/m-a6-ew` | `1999de92` | 8 | m-a6-proof | engine and world text; corrections after inspection |
| `origin/cc/m-a6` | `cea9fd6d` | 9 | m-a6-ew | corrections of the proof text after inspection |
| `origin/cc/m-a6-oracle` | `0258401a` | 6 | the rules text | oracle, first state, marked unfinished |
| `origin/claude/a6-oracle` | `237f4ec6` | 15 | m-a6, m-a6-oracle | oracle, tidied |
| `origin/cc/m-a6-pipe` | `075b00b5` | 9 | m-a6-ew, **not** `cea9fd6d` | signatures and failing tests of the pipeline |

- **Text** (`cc/m-a6`): 9 documents, +1000/-328. New lines: 78 rules, 18 engine, 27 world (340 to 366), 50 proof (1050 to 1099). Changed lines: 57, 25, 62, 25.
- **Oracle** (`claude/a6-oracle`): `plan.rs`, `settle.rs`, `lib.rs`, and 38 new tests in `src/settle/tests/late_fee.rs` and `tests/late_fee.rs`.
- **Pipeline** (`cc/m-a6-pipe`): 25 files, +1383/-75. New functions are `todo!()`; the amounts are 0 by hand where a run is assembled. Tests cover `wire` and `settle` only. Nothing exists for `ops/`, `world/manifest.rs`, or in `proof/` the checker, comparison, report, digest line, kills, matrix and mutants.

### 1.2 Inspections

Reports are in `reports/` on `origin/notes/card-year-run`.

| What | Report | Verdict | Since then |
|---|---|---|---|
| Rules text at `7b18cc4` | `m-a6-A.md` | 0 blocking, 12 others, 2 forks | answered in `26409af`, `1999de9`; not inspected again |
| Engine and world text at `02a7685` | `m-a6-ew-A.md` | 3 blocking, 11 others, 1 fork | answered in `1999de9`; not inspected again |
| Proof text at `272c1fc` | `m-a6-proof-A.md` | 2 blocking, 15 others, 3 forks | answered in `cea9fd6`; not inspected again |
| Oracle tests at `92e0816` | `m-a6-oracle-B.md` | 0 blocking, 6 others, 2 forks | closed by the author |
| **Oracle code** | none | | |
| **Pipeline tests** | none | | |

"Answered" is my reading of the later commits against the blocking findings, not an inspection.

### 1.3 What was built and run

By others: the oracle's lane reported its tests green on the desktop, and two Python models of version 3 (`pyoracle-a`, `pyoracle-b` on `origin/notes/card-year-run`) reported agreement on F0 to F20.

By me, in a scratch worktree since removed (its last commit was `ab8daab7`, on no branch), on the line plus both branches (documents resolved to the line's side). To make it again: from `0a9ee75c` merge `origin/claude/a6-oracle`, then `origin/cc/m-a6-pipe`, then apply `glue.patch`.

- `cargo test -p nc-gym-card-oracle`, debug and release: 203 passed, 0 failed, each.
- `nc-gym-card` does not compile until ten files get small additions (`glue.patch`). One is a type error of `cc/m-a6-pipe` itself at `tests/settle/fees.rs:104`, so **its settlement tests had never compiled**.
- With the glue, 11 of its test targets ran in debug: 81 tests fail (`failed-at-merge.txt`). Most are tests before code. About 15 are old tests that use 3 as the version nobody knows; they must use 4.
- `world-gen`, `world-mutate` and `world-params` pass. They hold the pinned ingress hashes of versions 1 and 2, so the merge moves no generated stream.
- **Not run by me:** the 26 wrong versions of the oracle (`out/a6-oracle/mutants.py`) and its score against the two Python models. My run waited for the machine lock, never started, and was withdrawn. The inspection of the oracle code covers `mutants.py`; see `INSPECT-ORACLE.md`. The score against the models stays open for L3a unless that inspection makes it.

Not run: `proof-attacks`, `-barriers`, `-check`, `-compare`, `-errors`, `-evidence`, `-kill`, `-matrix`, `-measure`, `-schedule`, `-sim`, `limits`, `alloc`, `sync-calls`; and no digest of a run at the merged tree.

### 1.4 What is missing

| Part | State | Open work |
|---|---|---|
| Rules text | written | fold-ins; a fresh inspection |
| Oracle | works | inspection of the code; five bits |
| Engine operators | the fee needs none | five bits in `card.network` |
| Settlement | tests, unread | all code |
| World generator | text only | parameters, manifest, `check-stream`, mutations, the set `fees` (WORLD-340 to 366) |
| Checker, report, flags | text only | PROOF-1050 to 1064, INV-036 to 038 |
| Comparison, vectors, fixtures | text only | PROOF-1065 to 1085, 1098 |
| Attack suites, mutants | text only | PROOF-1086 to 1096, 1099 |
| Golden texts of version 2 | `fixtures/payments/` does not exist | PROOF-1097, **before** any version 3 code |
| Golden texts and digest of version 3 | none by design (PROOF-639) | pins of the `fees` ingress and identity (WORLD-347) |
| README, RESULTS | say nothing, or that fees do not exist | last lane |

## 2. What the merge conflicts with

Details and resolutions: `CONFLICTS.md`.

- **Against the line:** 16 hunks in `engine-design`, `engine-specs`, `proof-design`, `proof-specs`, `world-design`, `world-specs`. `rules-design.md`, `rules-specs.md` and all code merge clean. `cc/m-a6-pipe` then merges clean.
- **The cause** is nearly always one thing: the line gave the manifest a last line `identity` and derives the run's tag from it, while version 3 widened "1 or 2" to "1, 2 or 3" in the same sentences. Most hunks keep both sides. ENGINE-RUN-147 and PROOF-666 must be written by hand.
- **Silent errors matter more than the conflicts.** Several sentences merge cleanly and are then wrong, WORLD-325 and WORLD-339 among them. `CONFLICTS.md` lists those I found.
- No requirement id is used twice.

The two lanes about to land:

| Lane | Head I measured | Effect |
|---|---|---|
| `cc/land-fix-export` | `a82dd24d` | two more hunks, in `proof-design` and `proof-specs` (PROOF-638). It also changes `args.rs`, `report_cmd.rs`, `check_cmd.rs` and the `proof-core` tests, where version 3 adds flags, the statement text and new checks |
| `cc/rules-cite-port` | `d28d80ba` | nine hunks in `rules-design.md`, which merges clean today. It also adds `decisions/regulation-z-gaps.md`, whose questions 1 and 3 the fold-ins answer |

**So the merge lane starts after both have landed.** Starting earlier means resolving the same paragraphs twice.
`origin/claude/rules-cite-fixes` already joined the corrected citations with version 3's rules. Use its text as the model for the nine hunks, but leave its provisional version 4 (`890e3197`, `7a92de0f`) behind.

## 3. The two fold-ins

### 3.1 An overtaken payment is credited

**The bits are free.** The field `payments_window` is a `u48` at LEDGER byte 32. An account can have 65,535 numbered payments of at most 99,999,999 cents, and each number is credited at most once. The sum is at most 6,553,499,934,465, and 2^43 is 8,796,093,022,208. Bits 43 to 47 therefore stay 0 today, and the late credits keep the bound. I computed this; RULES-WIRE-126 states the same bound.

**The rule works in a model.** `five-bits-model.py` compares the bit form with a plain set of numbers over 800,000 random payments: no difference, with 45,714 late credits and 161,553 payments lost because they came too late. In-order streams leave the bits 0. This is a model of the idea by the person who read the idea. It is not an independent check.

What a design must state, for `R >= 3` (`next` is `payment_next`, `m` the number that arrives):

1. **`m >= next`:** the payment is taken. The bits shift by `d = m + 1 - next`, and each number left out that is still in reach is marked owed. Numbers below 0 do not exist and are never marked.
2. **`m < next`:** let `k = next - 2 - m`. If `k` is 0 to 4 and bit `k` is set, the amount is added to the window and the bit cleared. Otherwise nothing happens. `m = next - 1` is always a repeat.
3. **Settlement** credits the low 43 bits, sets them to 0 and leaves the five bits as they are.
4. **"Overtaken by more than five" counts numbers, not payments.** A payment numbered 10 is lost once number 16 has been taken, even if 11 to 15 never came. The text must say this, and that such a payment is lost without a dead letter.
5. **A late payment counts from the window in which it arrives.** It does not take back a fee or a mark that was set before.

**What touches the bytes.** Only `card.network` owns them, and its mask already covers bytes 32 to 39. No mask, chain or engine change is needed. Three things are less obvious:

- **`settle/settlement.rs:275` reads all 48 bits as an amount and then writes 0.** Left alone at version 3, it would credit 2^43 cents for the lowest owed bit and forget the rest. This needs a test of its own.
- **Byte 37 holds bits of both values.** The field table behind `compare` and `check` goes by whole bytes, so it cannot name which value differs. The design has to give `payments_owed` a name and say how a difference is reported.
- **RULES-WIRE-145 and 146 become false.** They say that versions 2 and 3 give equal bytes on any stream without a missed due day, or with fees of 0. With the five bits this holds only while an account's payment numbers come in order with none left out. The oracle's random-stream tests of these lines, and the helper `tick_at_2_and_3` in the pipeline's tests, rest on them.

**Lines, invariants, examples.** About 20 existing lines are touched, most to say "43 bits at version 3"; RULES-AUTH-051 and 053 are narrowed to version 2. About 11 to 14 lines are new. V21 (INV-032) means the 43 bits. V22 (INV-033) must count late credits and also check the owed bits. F0 to F20 have payments in order and stay. Eight new examples are needed, and case P11 (5, 3, 4) gets a version 3 twin. Full table: `LINES.md`.

**The oracle** needs the same rule in its intake and in `credit_payments`, from the rules text alone, by an author who has not seen the operator. Its 38 version 3 tests stay except where they rest on WIRE-145 and 146.

**Vectors.** The five sketch areas under `origin/claude/sk-*` each carry a model and 240 vectors built on version 3 as it is now. They become stale. I would make them again only when an area is built.

### 3.2 The statement text names the possible late fee

- **Produced** in one place, `proof/report_cmd.rs:97-119`, for `card-year report statements`. No slot byte, digest, oracle or world change.
- **Text:** `, late fee up to <cents>`, the higher of the two parameters. The rules set no order between them, so "higher" must be computed.
- **Pinned** for version 1 by `fixtures/golden/statements.txt`, and for version 2 by the `fixtures/payments/statements.txt` that PROOF-1097 asks for. Neither may change. PROOF-639 says that no version 3 stream has committed texts, so a test over a worked example should hold the exact line.
- **Lines:** one new RULES-STMT line, one new PROOF line, and PROOF-1054 also forbids the phrase below version 3.

## 4. The lanes

All work goes to a side branch `cc/v3`, one worktree per lane. The coordinator merges each lane into `cc/v3`, and `cc/v3` into the line once, at the end.
"Lines" are requirement lines. File counts are estimates.

| Step | Lane | Needs | Size |
|---|---|---|---|
| 0 | L0 version 2 texts | `cc/land-fix-export` landed | 6 files, 1 line |
| 1 | L1 merge | L0, both landing lanes | 7 documents, 25 hunks or more, 10 glue files |
| 2 | L2 text of the fold-ins | L1 | 8 documents, 12 to 16 new lines, about 20 changed |
| 3 | L3a oracle, L3b wire, operators and settlement, L3c world | L2 | 6, 14 and 12 files |
| 4 | L4a check and report, L4b comparison and fixtures | L3a, L3b, L3c | 10 files, about 20 lines; 10 files, about 25 lines |
| 5 | L5 kills, matrix, determinism, mutants | L4a, L4b | 8 files, about 16 lines |
| 6 | L6 closing | L5 | README, RESULTS, BREAKS, markers |

### L0. Texts of version 2

From the line, before any version 3 code: run the fixture `payments` and commit `stdout.txt`, `statements.txt`, `check.txt`, `compare.txt` and `texts-from.txt` under `gym/card-year/fixtures/payments/`, with the test that compares them (PROOF-1097, 638).
After `cc/land-fix-export`, because that lane changes the report and check commands.
*Shown right by:* the test passes on the line and fails with one byte changed. This lane may go straight to the line, since it is a version 2 check.

### L1. The merge

Merge `origin/claude/a6-oracle`, then `origin/cc/m-a6-pipe`, then the glue. Change the old tests that use 3 as the unknown version to 4. Tests of version 3 stay red; list them by name in the lane's report.
*Inspected:* a zero-context reader of the merged documents, told to look for sentences that still know only two versions. The same reader reads the late-fee text afresh, since its corrected form was never inspected.
*Shown right by:* every test that passed on the line passes, by name, apart from the renamed ones.

### L2. Text of the two fold-ins

Design first (`rules-design.md`, then engine, proof and world), inspected; then the lines, inspected. Take numbers after the highest in use: WIRE-147, AUTH-054, SETTLE-091, STMT-101, INV-038, OPS-050, TICK-028, WORLD-366, PROOF-1153. Correct `decisions/regulation-z-gaps.md`.
*Inspected:* by an agent that writes a small Python model from the new lines alone and works the eight new examples by hand. Its model then judges L3a and L3b.
*Shown right by:* the model and the stated examples agree; no code changes.

### L3. Three lanes side by side

They touch different directories. L3a must not read L3b's code or the operators.

- **L3a, oracle.** First an inspection of the existing late-fee code, which nobody has made. Then failing tests and code for the five bits. *Shown right by* the inspector's model, and by `pyoracle-a` and `-b` for the fee alone.
- **L3b, pipeline.** First an inspection of the existing 36 tests in `tests/settle/fees.rs` and of the `wire` tests. Then failing tests for the five bits, inspected; then code in `wire/`, `ops/network.rs`, `settle/settlement.rs`, `run/constants.rs`. *Shown right by* F0 to F20 and the new examples at every barrier, one and three stages, and a restart between the overtaking and the late payment.
- **L3c, world.** Failing tests, then `world/params.rs`, `manifest.rs`, `check.rs`, `generate.rs`, `mutate/`, and the set `fees` with its pins. It needs only the oracle's fee, which works today, so it need not wait for L3a. *Shown right by* WORLD-340 to 366 and the fee floor of `world-design.md` §2.5.

### L4. Two lanes side by side

- **L4a.** Fee flags, V21, V22, V24 and V25, the `fees` line of a run, the statement line with its new phrase (PROOF-1050 to 1064, INV-032, 033, 036 to 038). V22 must work out the late credits from the stream by itself, not through `card.network`.
- **L4b.** Comparison at version 3, 25 fee streams, the new examples, `fees`, `hostile-fees` (PROOF-1065 to 1085, 1098), and a floor of one late credit and one lost payment.

Both edit the list of modules and `proof-core` support, so agree on signatures before they part.

### L5. Attacks

PROOF-1086 to 1096 and 1099: a kill around the fee, `matrix` and `determinism` over `fees`, and the 21 late-fee mutants of `proof-design.md` §11.2. New mutants for the five bits: a step that clears the bits, a step that credits them as money, a window of four or six, a late credit that leaves its bit set, and a restart that loses the bits. The last kind has no mutant today even for `payments_window` (`proof-design.md` §13.2).

### L6. Closing

README (what version 3 does, the statement text, limits), RESULTS (suites at `release`, January and the year), BREAKS, markers to `[x]`. Then one zero-context inspection of the whole difference, the gate, and the merge into the line.

### Digests of versions 1 and 2

They must not move at any step.

| Held by | What | Lanes |
|---|---|---|
| `tests/world-gen.rs`, `tests/world-mutate.rs`, `tests/world-params.rs` | ingress hashes, identities, manifest texts | all |
| `tests/proof-matrix.rs` (PROOF-757): `slice` `fd486ba3...`, `payments`, and the pins of `short`, `dense` and the hostile sets | digests of runs | L1, L3b, L3c, L4a, L4b, L5, L6 |
| `fixtures/golden/`, `fixtures/hostile/` | outputs and texts of version 1 | same |
| `fixtures/payments/` | texts of version 2 | from L1 on |
| `year` `4f32e07e...` (`RESULTS.md:156`) | a full year of version 2 | L3b, L6 |

Commands, from the lane's worktree, under the machine lock and after a `--no-run` build:

```
cargo test -p nc-gym-card --test world-gen --test world-mutate --test world-params --test proof-matrix --test proof-core
cargo test -p nc-gym-card -p nc-gym-card-oracle
```

A lane that needs to edit a pinned value of version 1 or 2 stops and reports. `git diff cc/card-year -- gym/card-year/fixtures/golden gym/card-year/fixtures/hostile` must be empty at every merge.

### Machine

Compiling is free, but runs share one lock. The card-year leg of the gate took 1,018 s today. Lanes in L3 should run their own test targets while they work and the full leg once, at the end.
Staffing: Opus for L1 to L5 and all inspections; Sonnet can do L0, the glue and the digest runs.

## 5. Risks

1. **The oracle stops being independent.** The five-bit formula in §3.1 is an implementation. Give the oracle's author the rules text, never this plan or `five-bits-model.py`.
2. **The base text has gone unread since its corrections.** Two of its three inspections had blocking findings. L1 pays for this once.
3. **"Never overtaken" and "not left out" are different.** The owed bits are set as soon as a number is left out, even if it never comes. Lines that compare versions 2 and 3 must be worded for that.
4. **The five bits can hide.** Every generated, well-formed stream leaves them 0. Only hostile streams and hand-made examples exercise them, so without the floor in L4b a green suite would prove little.
5. **The suites grow.** `fees` and `hostile-fees` run at every scale. I did not measure the added time.
6. **Suites that stay blind.** By its own design `sim`, `power`, `barriers`, `engine` and `external` run no version 3 stream. `proof-design.md` §13.2 must keep saying so.

I found no new break. The points above are gaps in unfinished work, not faults on the line.

## 6. Questions for Julian

Each can be answered with yes. None blocks L0 or L1.

1. **May a fee stand when a late-arriving payment would have prevented it?** If payment 4 overtakes payment 3 and 3 arrives after the due day, it is credited on arrival and the late fee stays. Recommendation: yes. 12 CFR 1026.10 speaks of the date of receipt, and in this model a payment is received when its record arrives. Reversing a fee would need a new kind of posting. Easy to change later: yes, as a rule of its own.
2. **Is "five numbers" the right reading of "overtaken by more than five"?** Recommendation: yes, numbers and not payments. It is what five bits can hold.
3. **Should the phrase stand on every statement of version 3, also one with a minimum payment of 0?** Recommendation: yes. It keeps one form of the line. The other reading prints it only where a payment is due, and is as easy to build.
4. **May version 3 arrive on the line as one merge, at the end?** Recommendation: yes. In between, its tests are red or its commands half there. The price is that other work on the rules waits, as you have already ruled.
5. **Should version 3 have committed texts, against PROOF-639?** Recommendation: no. A test over a worked example holds the statement line; committed texts would pin a rule that later areas will change.

Settled here, being technical: the bits get their own name, `payments_owed`; the sketch areas' vectors are remade only when an area is built; new lines take the next free numbers.

## 7. Where I did not look

- The nine conflicts of `rules-design.md` with `cc/rules-cite-port`: counted, not resolved.
- Both landing lanes merged together, and anything they commit after the heads named above.
- The content of the 36 fee tests: that they fail for the right reason is not checked one by one.
- The bodies of the five sketch areas, beyond their ids and vectors.
- The regulation itself. Citations are those of the repository's text.
