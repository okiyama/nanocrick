# Inspection: payments delta of the proof leaf (`980cbd5..3cf9e2f`, NC-GYM-CARD-PROOF)

Worktree `~/projects/nanocrick-cy-payments` at `3cf9e2f`, read 2026-12-24 00:10 to 00:35 CST. Design and lines inspected
together. Numbers alone are PROOF ids. Where I say what "today's program" does, I read `~/projects/nanocrick-card-year` at `e6aaa82`.

**79 new lines (575 to 653), 14 older lines reworded (004 174 188 201 206 211 216 250 251 252 257 378 407 566).
5 BLOCKING, 16 NON-BLOCKING, 8 FORKS.** (566, 592, 610, 616, 624, 641, 644 and 645 of the dispatch's list are 566 reworded and seven new.)

I ran a small model of rules §5.6 and §6.1 to §6.5, written from the text: every expected value of P0 to P14 and all marks of
`calendar` are right, and each of the 18 mutants fails the case named for it.

## BLOCKING

**B1. The two files that hold the version-1 text have no required origin, and no line says who writes them (637, 638, 268, 480).**
637 defines them as "the texts that a fresh `card-year run --fixture golden` and `card-year report statements` over its
directory print". A team that builds version 2, changes a word of the version-1 text by accident, and then creates the files
from its own program passes 638. The files must come from the program *before* the delta. Also, 268 says only
`attack matrix --write-golden` writes "the committed goldens", 265 lists five files, and no line says whether the two texts
belong to them; if they do, any later `--write-golden` renews the text silently (481 compares nothing with the old).
*Fix:* "`stdout.txt` and `statements.txt` are committed from the program at a named revision that knows version 1 alone,
before any version-2 code; no command writes them; a change needs its reason in the commit."

**B2. `compare` and `check` change their version-1 text as soon as the layouts name the new fields (565, 187, 643).**
Today both name a byte through the slot layout: LEDGER byte 32 is reserved, so `compare` prints `field reserved`, bytes 32..33,
and V13 prints field `reserved` with "at byte 32". WIRE-104 and 105 now give that byte the name `payments_window`. With the
new layout table and no test of `R`, `compare` at `R = 1` prints `payments_window`, bytes 32..38, and V5 on an uncut statement
names `minimum_due`. 565 speaks of "a reserved byte" without saying that at `R = 1` these bytes are reserved, 643 fixes only
the invariant's name, and no golden holds either output.
*Fix:* "Where the rules version is 1, `compare` and the checker shall treat LEDGER 28 to 63 and STATEMENT 41 to 63 as reserved
bytes when they name a place", with one test of each text.

**B3. The minimum payment is attacked only where it is 2,500 or 0 (608, 613, 614, 629, 640).**
Every statement in P0 to P14 has a balance of 27,500 to 30,000 or below 0, and every one in `calendar` 90,000 to 100,000. A
pipeline and an oracle that both compute "2,500 when the balance is above 0" pass every case, `calendar`, and all 18 mutant
tests (run in my model; so does a minimum without the cap at the balance). The branches `b / 100` (above 250,000) and "the whole balance" (below 2,500) are seen only by V19 and by equality, and
the floor of `payments` (627 to 634) does not ask for a statement of either kind, so both may be vacuous. §13.2 admits only
the upper bound of 99,999,999.
*Fix:* two cases with stated values (new balance 250,100 gives 2,501; 1,000 gives 1,000), each with a payment of exactly the
minimum and one cent less; two mutants (no percentage; no cap at the balance); two items in the floor.

**B4. No attack reaches WIRE-130, "`domain_id` is not a LEDGER slot", by itself (609, §9.3 rejected cases).**
The case `domain_id` 1 keeps `account_slot` 1, so 1 + 2 is not 1 and WIRE-131 rejects it already. The mutation
`wrong_slot_kind` keeps the payload too. Two programs that both omit the LEDGER range check pass everything, and then accept
`domain_id` 5 with `account_slot` 3 (`A = 2`): a payment written into bytes 32 to 39 of a STATEMENT slot, where `due_day` lies.
*Fix:* add the rejected cases (`domain_id` 5, `account_slot` 3) and (`domain_id` 2, `account_slot` 0).

**B5. V22 does not say what the checker counts as an accepted PAYMENT (589, 590, §8 "Payments the stream holds").**
INV-033 compares with *accepted* records, which means host checks (§3.3) and application checks (§3.4). 589 says only "the
PAYMENT records that precede the CHECKPOINT". §8 names "the conditions of `rules-design.md` §3.4" and no host check. A checker
built from that sentence counts a PAYMENT with a wrong CRC, a non-zero reserved field or a place after END_OF_STREAM as taken,
and reports a false V22 on `hostile-payments`, whose version-1 kinds may hit payments. 590 states only what must not be called.
*Fix:* "accepted: passes the host checks of §3.3 and the application checks of §3.4 and stands before an accepted
END_OF_STREAM"; say whether the engine's `validate`, which the clean-barrier test uses, may be used (fork F2); add a test in
which an accepted payment is missing from the image *and* dead-lettered, and V22 must report it.

## NON-BLOCKING

1. **616 and 649 cannot show a mark.** `short` ends on 2028-01-08 and its first due day is 28 January, so no due test runs.
   WIRE-125 beyond a due day is attacked by nothing. Use `golden` (cycle day 1 is due on 24 January), or compare P0 at both versions.
2. **616 does not say which manifest carries the records of `short` at version 2.** Generating `short` with version 2 may add
   payments (due 28 January less up to 21 days). Say "the record bytes of `short` under a manifest edited to version 2".
3. **No expected sinks are stated for P0 to P14.** 607 only requires equality. State them: one egress record, no dead letter.
   Over `payments`, V17 would catch a payment in egress; no line evaluates the invariants on the cases other than P6 (641).
4. **No mutant for the rejection rules of a payment** (WIRE-130 to 133). 378 asks for §5.6 and §6.5, not §3.4. Only the
   rejected cases guard them, with the hole of B4.
5. **The mutant "due day tested one day late" is also caught by P0, P2 and P3**, so `calendar` is not "the cheapest test that
   must fail". Harmless, but §11.2 needs each case to be a test of its own name; 607 to 612 describe one suite.
6. **No line for a payment flag at version 1.** §2 calls `--payment-stop-max 3` without version 2 "a usage error"; only
   WORLD-244 says so. 526 covers what `validate` refuses, and here `set` refuses.
7. **575 says `run` shall "generate a stream"**, also on a directory that already holds one. Scope it to a directory without a manifest.
8. **§2: "A command that finds a stream in its directory takes the version from the manifest"** is false of `generate`, which
   compares and exits 64 (WORLD-085). `run` exits 65 for the same conflict (646). Say both.
9. **653 has no basis in the engine leaf of this worktree.** Its step 7 has no test of `epoch_id`, so N13(a) would be accepted.
   `cc/card-year` has it (`b98cb7b`, ENGINE-RUN-155), not yet merged here.
10. **Life time limit against the year (116, 622).** Outside `fast` a life has 900 s by default. The year took 485 s without
    kills on a busy machine (`CHECKPOINTS.md`). With the suite on all cores (413), the reference life may be killed as a hang. Not measured.
11. **622 and 605 each need a year run.** Give the year its own time budget in §15, or let 605 use the killed run of 623.
12. **623 compares "before the outputs of that run are removed"**, but 113 has the kill run itself remove `killed/` at exit 0.
    Say that the suite calls the kill run as a function, or that `killed/` is kept for this schedule.
13. **§9.1, "The model has two halves, written apart ... `apply_tick(table, params, timestamp)`"** prescribes the inside of
    the oracle, contradicts "its own affair", and has no line. Drop it or make it a note.
14. **No line limits the cost of `last_statement`.** The world leaf asks for a cost that does not grow with the slots; the
    interface says only that `slots` may be costly.
15. **Default directory at version 1:** 004 gives the formula; no line pins one literal name. Today's tests do (`slice-4487ca82fbc8fe73`); keep that value.
16. **Self-checks of the floor:** 629 to 631 do not say from which program's images the due tests are read. Say the pipeline's.

## FORKS (both readings, no choice made)

| Line | Reading 1 | Reading 2 | Smallest input |
|---|---|---|---|
| F1 575, 646, 047, 048 | `--rules-version` alone names no stream; an equal version runs what is there | it names `slice` at that version, which differs: exit 65 | `run --dir D --rules-version 2`, `D` made with `--world payments` |
| F2 590 | the checker may use the engine's host validation, which no operator calls | it may use nothing of the pipeline for acceptance | a valid PAYMENT that `validate` wrongly refuses: silent, or V22 |
| F3 187 for V20, V22 | field on the left: `payments_window` for the sum; `past_due` for the mark | `cycle_payments`, the last term; `flags` when the mark is on a statement | an image with `cycle_payments` one too high |
| F4 643 | the image is judged alone: V13 only | in a run directory V18 also compares it with the earlier image: V13 and V18 | STATEMENT byte 48 = 1 on a statement the earlier image already holds |
| F5 608, 611 | "a payment case" is P0 to P14 | also the rejected cases and P1 at `R = 1` | the case with number 65,535: is it stopped and resumed? |
| F6 607, 611 | "the pipeline" is `card-year run`, stopped by `--stop-at-epoch` | `assemble` in memory; or stopped by `SIGKILL` | P2, whose image is not clean: start checks run, or not |
| F7 §3 table, 003 | `year` is a fixture name | only a world set the suites use | `card-year run --fixture year`: runs, or exit 64 |
| F8 629 to 631 | a due test with minimum 0 counts | only one with a minimum above 0 | an account with balance 0 and no payment gives "equal to the minimum" and "no credit" at once |

F8 matters most for the attack: under reading 1 two thirds of the floor of 629 are met by accounts that owe nothing.

## Answers to the dispatch

**(a) Version 1, output by output.** The claim holds for `run` and `report statements` over `golden`, subject to B1.

| Output at `R = 1` | Line that fails when it gains a line, a column or a word |
|---|---|
| `run`, fresh, `golden` | 638; also 581, 427 |
| `digest.txt` | through 035, the same text |
| `run` with `checked`, `kept`, `resumed from`; a kill run's list | **none** to the byte (427 gives the form) |
| `run` over `hostile`, with non-zero reasons | **none** for the text; its hashes are goldens |
| digest, export, sinks, ingress | 036, 265; the manifest is pinned by the world leaf |
| `report statements` | 638 (`golden`), 578. The line in §2 is letter for letter what today's program prints |
| `report decisions` | **none** |
| `report summary` | only through 012, "the same counts" |
| `check` | names of V19 to V23 only (592, 643); its form and the violation text: **none** (B2) |
| `compare`, pass and difference | **none** (B2) |
| default directory name | 004, formula only (item 15) |
| `generate`, `mutate`, `check-stream`, `export` | **none**; `check-stream` cannot name W17, W18 (WORLD-286) |
| `epochs.tsv` | 025, form; unchanged by the delta |
| `measure --results` | **none**: 642 adds the version at 2 and does not say that nothing is added at 1 |

**(b) The attack.** The cut-off is attacked for real: P1, P2, P5 and `calendar` place payments on both sides by position, with
values stated in the text, required of each program by itself (608), and due days from a table of the attack's own (615). All 28
cycle days, three month ends, 29 February and a year's end are in `calendar`. 613 and 614 do not say "each by itself"; with
612 that follows. The marks of 614 (4 for cycle days 1 to 5, 3 for 6 to 28) hold only if the purchase of 1 December is posted
by the TICK of 2 December 00:00; if it is cleared later, cycle day 1 gives 3. §9.3 should say so. The rejected cases expect
something stated (609) plus the program's own run without the record (610), which is sound. `hostile-payments` has no stated
values: equality and V1 to V23 only.

Rules attacked by no case with stated values, no mutant and no invariant:
- WIRE-130 (B4); WIRE-125 past a due day (item 1); WIRE-124 for the pipeline (oracle: 597; the engine leaf has RUN-146).
- WIRE-134 at its accepting edges: timestamps `OPEN_NS` and `END_NS − 1`, amount 1.
- WIRE-135 and 136, the encoder bytes and the CRC: left to the rules leaf's tests.
- SETTLE-066 as a decision: no case has a purchase approved out of a credit balance or out of credit a payment freed.
- STMT-042 and 043 when one step closes two cycles; STMT-049, an earlier statement never tested; STMT-052 above `C`.

Attacked only by V19 and by equality: the two branches of STMT-038 and 039 in B3.

**(c) The checker.** V19 to V21 and V23: which image, which barrier, and skipped or not are defined. V23 uses the image V18
uses (`images/`, the other savepoint file, `--previous`); without one, 188 names it as skipped. 591 does not repeat that.
V22: B5. V2 to V4 and V13 at `R = 1`: 174 with INV-002 to 004, 013, 035 is enough. V20 has no stated field name (F3).
The 593 and 641 predictions are right: in my model V2 to V4 and V19 to V23 hold on P6 with the payment moved.

**(d) The oracle's interface** is complete for an implementer with the rules leaf and §9.1: types, `None`, version 1, no change
of state. The world leaf's `StatementAsked` lacks only `cycle`. Nothing lets the oracle depend on the pipeline (204, 205).
What to remove or add: items 13 and 14.

**(e) The command line.** Default without any flag: `slice`, version 1.

| Flags | Result |
|---|---|
| `--rules-version 1` or `2` alone, new directory | `slice` at that version, 2 with the default payment settings |
| `--world slice` / `year` / `payments` | 1 / 2 / 2 |
| `--world year --rules-version 1` | the year without payments; `--world payments --rules-version 1` likewise |
| `--world slice --rules-version 2 --payment-stop-max 3`, any order | accepted (648) |
| a payment flag at version 1 | 64, in the design and WORLD-244 (item 6) |
| `--fixture X --rules-version v` | 64, also when `v` is the fixture's own (647) |
| value 0, 3, `two`; flag twice; flag on `check`, `compare`, `mutate` | 64 (577, 570, 001) |
| `run` on a directory of the other version | 65, nothing changed (646), also with `--fresh` |
| `run --world year` on an old version-1 year directory given by `--dir` | 65 (048); without `--dir` a new directory, since the name differs |
| `generate` on such a directory | 64 (WORLD-085; no line here) |
| `run --dir D` without world flags | runs what is there, either version (047) |
| `run --dir D --rules-version v` with `v` equal to the manifest's | F1 |

**(f) The year.** At the scale `long` only: one schedule of 100 kills (622), sinks and last barrier against the oracle (623),
and one unkilled run at its last barrier (605). No suite checks the invariants over it. I estimate three year runs, two year
generations (100 s each) and 100 restores of a 132 MB table: 30 to 45 minutes of the 2 hours, the lines assume no time and
§16 leaves it open. **No line makes the fast tier depend on a year run**: at `fast` 595, 603, 607 to 618, 620, 649 and 650 use
`payments`, its hostile form, the cases (60 days, hourly) and `calendar` (122 days, two TICKs a day).

**(g) Missing from §13.2:**
- the 1% and whole-balance branches of the minimum (B3);
- two cycles closed by one step with payments, and a statement never tested because the next was cut first;
- a decision that uses credit freed or created by a payment;
- the year between its barriers: only the last is compared, and no invariant is evaluated on it;
- the suites `engine` (N13 included) and `external` over version-2 streams; the row names `barriers`, `sim` and `power` only;
- an image of a version-1 run resumed under version 2: only the engine leaf's RUN-147;
- kills aimed at an image that holds an uncredited payment: 611 stops there and does not kill.

The other new rows of §13.2 are true as far as I can tell.

## Checked and found right
651 ids, unique, all `[ ]`, house form; 575 to 653 without a gap; no measured number in a line. Every date and amount of §9.3.
P1 and P2 equal from 26 January but for the marks (650). P1 at `R = 1` equals P0 at `R = 1`. The kinds, sets and names the leaf
takes from the world and engine deltas exist there under the same names. Design table §3 and the scale lines agree.

## Where I looked hardest, and what I did not check
Hardest: §9.3 against the rules, the text of version 1, V22, the flags. Not checked: whether `payments` meets its floor or
`hostile-payments` can be made (needs the generator); the time of any tier; older lines the delta does not touch; my model has
no approvals, holds or stream positions beyond the TICKs. No cargo command was run. Model:
`~/projects/card-year-run/scratch/pay-proof-ears/m.py`, `cases.py`, `extra.py`.
