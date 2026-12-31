
**C** marks a line that the closing lane marked as done in its last marker commit (18 of the 37). Each plant is one changed constant, comparison or branch behind an environment variable, in one build of my clone; the same build without the variable is the baseline. I chose the lines after reading the closing lane's page, which lists its own plants by name, so this choice is not blind. My plant for PROOF-944 is the same as its `P944`, and SETTLE-069b comes from an open point in `out/v3/TODO.md`. The edits are my own.

## The must-not-break list

1. **Engine.** No difference in `crates/`, `conformance/`, `CLAUDE.md`, the Cargo files or anything else outside the card year. `AGENTS.md` did not change. (Script.)
2. **Versions 1 and 2.** (Script, each difference read.)
   - All 15 older fixture files are unchanged; five new texts were added under `fixtures/payments/`.
   - Of 211 long hexadecimal constants (digests and pins) none is gone from any file.
   - 2,503 tests before, 2,786 after. 45 names are gone; each has a successor, renamed or widened to version 3. 120 test bodies changed. Those I read ask for more than before or put 4 for 3 as the unknown version. No older test became ignored.
   - Whether all of these tests pass is for the gate to show.
3. **Synthetic data.** No name of a person, bank, shop or card network and no number of 13 to 19 digits that could be a card stands in the added lines of the four specs files. "Mastercard" stands twice in the README diff, in a sentence that was there before. (Script.)
4. **`BREAKS.md`.** B-001 to B-106 without a gap. (Script.) Version 3 entered B-104 to B-106 and closed B-101. I ran eight reproductions, and each does what its entry says. Fixed, and seen to be fixed: B-089, B-098, B-104. Open, and seen to happen: B-099, B-100. Half closed: B-103 is refused for `epochs.tsv` and still waits for `sp.a`. B-105 and B-106: the planted fault passes the tests at `96abff4b` and is caught at `068c789d`.

## The money

**The model.** `inspect/latefee_model.py` was written from the rules text alone. It agrees with ten accounts I worked by hand over three statements and with the stated cases F0 to F22, except F16, which has two accounts and was not tried (33 checks).

**Against the pipeline.** On the generated set `fees` at `068c789d`, release build: all 624 ledger and statement slots of the last savepoint are equal byte for byte, and all 576 printed statement lines are equal. The hold amounts are taken from the table and not modelled. The stream has 7,301 records and 210 fees, 536,832 cents in all, which is the README's figure: 52 first and 158 repeat, 59 cut to the missed minimum, 37 after a part payment. The oracle agrees with the same run at all 366 savepoints and in both output files (`compare --epochs all`), so model, pipeline and oracle say the same. The stream has **no payment out of turn**, so `fees` says nothing about that part of version 3; `hostile-fees` and the worked cases T1 to T14 do. My model did not run on those streams.

**Against Regulation Z**, 12 CFR Part 1026, eCFR issue of 2026-12-22, fetched on 30 December. 1026.52 has not been amended since 14 May 2024. (Read.)

| Clause | What it asks | The card year | Does the text say so? |
|---|---|---|---|
| 1026.52(b)(1)(ii) | Safe harbour for a late fee: $8. For a smaller issuer $32, and $43 for a repeat: (E) with (A) and (B) | Defaults $30 and $41, with no claim to be the limits of today. Other amounts can be set | Yes: HR-33 and §13 |
| 1026.52(b)(1)(i) | Or an amount based on the issuer's costs | Not modelled | Yes: §13 |
| comment 52(b)(1)(ii)-1.i and 1.i.A | Repeat amount until six complete billing cycles have passed without that violation; a late payment falls in the cycle in which it may first be treated as late | Six statements back, the fee standing in the cycle of the day after the due day | Yes: agrees |
| 1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1.i to iii | Never above the minimum that was missed, taken whole after a part payment, and not the next minimum | The same | Yes: agrees |
| 1026.52(b)(2)(ii) | One fee for one event | One fee for each missed minimum | Yes: agrees |
| 1026.7(b)(11)(i)(A), comment 7(b)(11)-6 | The same due day every month | Day 1 to 28, fixed for the account | Yes: agrees |
| 1026.7(b)(11)(i)(B), comment 7(b)(11)-4 | The late fee that may come; the highest will do with words such as "up to $8" | `late fee up to`, on every statement | Yes: agrees |
| 1026.7(b)(6)(iii), comment 7(b)(6)-3 | Totals for the period and the year to date, under the heading "Fees" | Both totals, by the year of the closing day; not the form | The totals yes, the form no: finding 2 |
| 1026.7(b)(12) | Repayment warning and estimates | Missing | Yes: §13, the decision on gaps, the README |
| 1026.10(c) | Undo a charge that comes from crediting too late | Not modelled; reaches only a payment more than five numbers behind | Yes: §6.6 |

## What the proof really proves

- **Pipeline against oracle at version 3.** `fees` (366 savepoints), `hostile-fees` (364), 28 fee streams and 17 streams of overtaken payments are compared at every savepoint, with both output files. January at version 3 is in no suite; it was compared by hand, by the coordinator and by me. The year at version 3 was compared at the last savepoint only. The requirement lines I read promise no more, and `RESULTS.md` says it in words for the year. (Read, and the logs of the closing lane.)
- **Mutants** (small wrong changes that a named test must catch). The list has 90. The 38 new ones ran once, at `8bc45d92`: 38 caught. The 52 older ones ran at `e95ce4820f36`, before version 3, and never since. No line and no sentence of the README claims a run of all 90; the README states the split.
- **Kills.** The suite kills one version 3 case, F0. I killed one run of `fees` five times: at the settlement of two days with three and four fees, inside the write of a savepoint, at a payment, and in the middle of an output record. All five landed, and the run ended with the digest of the run without kills.
- **Damaged tables.** `check` on four images with one wrong value each, exit 1 every time, naming the right rule, slot and field: an open fee one cent low (V25), a first amount for a repeat (V24), a minimum without the fee (V19), a reserved byte (V13). The unchanged image passes.

## Figures in README and RESULTS

By script (`inspect/trace_figures.py`), 67 of the 68 figures and output lines added to the two pages stand in the logs of the closing lane. The 68th is a list that the README shortens with "…"; its count, 364, is in the log. The measured revision `78397d16` and `068c789d` differ in the two pages only. My own runs of the three digests that PROOF-757 names (`slice`, `payments`, `fees`) gave exactly the digests the README shows.

## Open points that go on

- The closing lane left items 116, 122 and 123 of `out/vfinal/BACKLOG-NOTES.md` open, and says so in its page. All three are gaps in tests, not in the program: a new sentence in the worked cases that no list holds goes unnoticed; report lines are held to stated text in three cases only; its plants ran against six test programs. My plants add `settle`, `ops` and `wire`.
- **clippy**: the one error, `src/proof/compare/payments/tests.rs:514`, was written on 24 December (`9b7a2730`) and is in `cc/card-year`. (Script: `git blame`.)
- **rustfmt**: the tree was never formatted with it: 375 files differ at `2381b558`, 388 at `068c789d`. Older than version 3.

## Not verified

- The whole test suite: I ran 88 chosen tests without a plant, all green, and have not seen the gate pass.
- The full list of 90 mutants, the scale `long` and the year at version 3: I did not run them and do not plan to.
- The proof, engine and world design texts were read only where a changed line led there, and the oracle's code not at all; I rely on the comparison of its outputs.
- The court orders on the 2024 late fee rule, which §13 relies on.
