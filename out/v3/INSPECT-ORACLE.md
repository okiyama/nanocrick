# Inspection of the version 3 oracle's code

**Verdict: fit to build on. No blocking finding.** The oracle's code agrees with the version 3 rules text everywhere I compared them. One rule (the look back across a year's end) is right in the code but guarded by no test.

Object: `nc-gym-card-oracle`, `gym/card-year/oracle/`, branch `origin/claude/a6-oracle` at `237f4ec6`, fork point `96926b41`. Inspected 28 December 2026 on this machine. No branch was changed. Below, `O` is `gym/card-year/oracle`, `R` is `docs/intent/gym/card-year/rules/rules-design.md`, and `$S` is `/tmp/claude-1000/s/932045526554/scratchpad/insp-oracle` (my scripts and logs, wiped by a restart).

## Blocking findings

None.

## Other findings

**N1. No test holds the look back across a year's end.** `R` §10.3, F11, says "the look back over six cycles does not stop at a year's end". `O/src/settle.rs` l.331 obeys it. I planted an oracle whose look back ignores statements of an earlier calendar year than the missed one (`$S/plants_own.py`, plant 13): all 38 late-fee tests pass. F11 cannot show the difference: the missed statement S3 closes in 2029 and itself has a late fee, so the repeat amount applies either way. A case that does show it: F11 with payments of 10,000 on 20 November and 20 December. S1 has the fee of October, S2 and S3 have none, and the TICK at 25 January 2029 must charge 4,100, not 3,000. I ran it (`$S/year_case.py`): the oracle gives `cycle_late_fee` 4,100 and `posted_balance` 587,100; the plant gives 3,000 and 586,000. The score against `pyoracle-a` also catches the plant, in 2 of 60 streams, but that score is no test of the repository.
Fix: add this case to the rules (a line beside F11) and to `O/tests/late_fee.rs`. The pipeline's tests should have it too.

**N2. The refusal does not name the field as PROOF-1065 words it.** PROOF-1065 asks for an error that "names that field", meaning `late_fee_first` or `late_fee_repeat`. `O/src/plan.rs` l.64-65 writes `LATE_FEE_FIRST` or `LATE_FEE_REPEAT`, while the neighbouring refusal writes the field name `rules_version`. With both amounts out of range only the first is named. A test that searches for the lower-case name would fail. Show: `grep -n LATE_FEE_ O/src/plan.rs`.

**N3. PROOF-1065, 1066 and 1067 are cited by no oracle test**, though tests cover their content. 1067 (`last_statement` includes the fee) hangs on one test: my plant 19 fails 1 of 38. Show: `grep -rn "PROOF-106" O`.

**N4. The branch alone does not build the pipeline crate.** `cargo test -p nc-gym-card --no-run` stops with E0063, because 11 `Params` literals lack the two new fields. The lane's brief expected this; the merge needs the glue in `out/v3/glue.patch`, which I did not test.

## 1. Code against the rules

I read all of `O/src`. Each fee rule, its code, and a test that fails when the rule is broken (all in `settle.rs` unless named; "plant" is mine, "mutant" is the lane's):

| Rule | Lines | Code | Shown by |
|---|---|---|---|
| Fee charged when the due test fails, on the due day | SETTLE-069 to 073 | `test_due_day` l.307 | mutants 13, 14; plants 17, 18 |
| Repeat amount after a fee on one of the last six statements | SETTLE-070 | l.331, `REPEAT_CYCLES` l.19 | mutants 1 to 6; plants 14, 15 |
| Upper limit is the whole missed minimum | SETTLE-071, 072 | l.338-340 | mutants 8 to 10; plant 9 |
| Fee enters the balance and open-to-buy, not purchases or holds | SETTLE-076, 057, 058 | l.343, `apply_tick` l.137 | mutants 11, 12; plants 4, 21, 22 |
| A later payment does not undo it | SETTLE-074, 075 | no code touches it | mutant 20 |
| Amount 0: mark, no fee, not counted | SETTLE-091 | l.332, l.316 | mutant 14 |
| Statement shows the fee, ledger field cleared | STMT-057, 058, 061 | `close_cycle` l.382-390 | mutants 15, 16; plants 5, 6 |
| Minimum = 1% + fee, floor 2,500, at most the balance | STMT-059, 060, 062 | `minimum_due` l.409 | mutants 17 to 19; plant 20 |
| Amounts 0 to 65,535, judged at version 3 only | WIRE-141, 142, 144 | `plan.rs` l.64 | mutants 21 to 23; plants 10 to 12 |

**Worked examples.** Two checks that do not use the oracle's own tests:

- `$S/lines_check.py` builds the stream of 49 requirement lines (SETTLE-077 to 090, STMT-065 to 100 without 075) from the words of each line, with its own record encoder, and compares every value the line states. All 1,038 values agree.
- `$S/hand.py` is a case in no document, which I worked by hand first: a payment that meets the minimum exactly on the due day, one that is a cent short, the missing cent half an hour late, a first fee of 800 and a capped repeat fee of 2,500. All four statements, the ledger and open-to-buy came out as worked.

The date arithmetic agrees with Python's `datetime` on 70,000 days from 1970.

## 2. Independence

Holds. `[dependencies]` in `O/Cargo.toml` is empty, no source file names a nanocrick crate or `nc-gym-card`, and the only `#[path]` attributes point to the oracle's own test support. `O/tests/intake.rs` l.137 and l.195 enforce PROOF-204 and 205. The constants (2,500, 6 cycles, 99,999,999, 65,535, the offsets) are written out in the oracle and stand in the rules. That its author did not read the pipeline is the lane's statement; the code shows no sign otherwise, but I cannot prove it.

## 3. Do the tests have teeth

- **Package tests:** 203 pass in debug and in release, 0 fail.
- **`mutants.py`:** the list is the unchanged oracle and 25 wrong versions, not 26. 24 are caught. Survivor: 25, look back also reads the current cycle. It is harmless: that statement is not cut yet, so its fee is 0.
- **My 23 plants:** 19 are caught. Of the four survivors, number 13 is a real gap (N1). The other three cannot differ on any stream: 1, fee added instead of set (one due day per cycle, and the close clears the field); 2, fee shown only with the mark (a fee never exists without it); 16, no fee unless the balance is above 0 (a missed minimum means the account still owes, `R` l.577).
- **Score against the two Python models, version 3:** seeds 1 to 150 of each generator, 0 streams differ; 694 and 1,121 statements with a late fee.
- **Can the score see a fault?** Yes. I ran it (generator a, seeds 1 to 60) on my four survivors: plant 13 differs in 2 streams; plants 1, 2 and 16 differ in none, which fits the reasoning above.

## 4. Versions 1 and 2

Unchanged as far as I could test. I built the oracle of `96926b41` beside the new one (`$S/oldnew.py`): 600 random streams (1,045,428 records) and the fixtures `golden`, `hostile` (version 1), `payments`, `hostile-payments` (version 2) give the same bytes. The score at version 2, seeds 1 to 40 of both generators, shows 0 differences. In the old tests only the `Params` literals gained the two fields, and the "unknown version" example went from 3 to 4; no expected value changed.

## 5. For a later builder

- **The five-bits change** (PLAN.md) makes WIRE-145 and 146 false, and `credit_payments` reads all 48 bits as money today. Its author must get the rules text, never PLAN.md or `five-bits-model.py`.
- **Choices the text leaves open:** at an unknown version with bad amounts, the refusal names the version only. At version 2, ledger bytes 58-59 that are not zero are left as found; no real stream gets there.
- **Rules lines cited by no oracle test:** WIRE-013, 143; STMT-063, 064, 075, 101; INV-002 to 004, 013, 019 to 021, 030 to 034, 036 to 038. 143 concerns the manifest's defaults; the four STMT lines bind a program that shows statements as text, which the oracle does not do. I did not go through the INV lines one by one.
- I found no fee behaviour in the code that no line asks for.

## Not checked

- The pipeline against this oracle at version 3, and the run pins of versions 1 and 2: the pipeline crate does not build on this branch (N4).
- `record.rs` line by line against `R` §3 (I read it; the branch does not change it), and whether the rules themselves are right about Regulation Z.
- The Python models' own correctness. They and the oracle come from the same text, so an error in the text would pass everywhere.
- The mutants and plants ran against the 38 late-fee tests only, not the whole package.
- The merged tree. PLAN.md reports the oracle's tests pass there; I ran them on the branch only.
