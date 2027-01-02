# Call 45: state

Written 2 January 2027. The call was narrowed while it ran: points 1, 2 and 3 are done here (`REPORT.md`); points 4 and 5 are left, and §3 below is the list a later agent can take up without asking.

## 0. Where the call stopped (2 January 2027, about 08:45) and what is left, in order

**Head of `cc/line`: `040d5969bd50089a8c5ac9fbadcce35c92370792`**, worktree `~/projects/nanocrick-line` clean, not pushed. Three commits on `5cd61a91`: `0cafd045` (a closed day below 0 counts as 0, B-148), `c6483c3e` (the condition of `PAY-201` and the beginning of a cycle, B-147 and B-149), `040d5969` (`BREAKS.md`: B-147 to B-150 fixed, B-152 to B-154 new). Nothing is half done and there is no patch file. `REPORT.md` is the long report, complete but for its last section (checks).

Shown so far:

- **The condition of `PAY-201`** (R4 in §2, built in the text and both models). Hand cases H1 to H10, each worked in `HAND.md` before its play, on copies of both models, A = B in all: R4 ends every case as the account without the payments except H3 (PB30, 482 cents against the cardholder), which no condition in the kept fields can pass. Call 44's candidate R1 is broken by H1 (934 cents against the issuer; B-152). Examples: 125, 2,259 values, 0 differ on model A and on model B, every version group (`out/rows-all.txt`; at `0cafd045` 122 examples, `out/rows-floor.txt`). The draw is finished and whole: 23,300 runs, 8,200 with a late fee, versions 15 to 21, models A and B equal in every run; R4 ends otherwise than the copy told which payments stood in 3 runs (B-153); 21 runs are `wrong` for the judge, put to kinds in §3.6, none by which payments stood. Table and figures: `REPORT.md` §1 and §5, `out/drawsum.txt`.
- **B-149**: built (`c6483c3e`), example PB28, other reading in `payments-design.md` §17. `REPORT.md` §2.
- **B-148**: built (`0cafd045`, its own commit), example PB27; six seeds and N2, N1 equal on both models. Its price is B-154 (`REPORT.md` §3): the owner may want it taken out again.

Still running when I stopped (they only write files; nothing waits on them): four check lists on the head of the line, started 08:36 through `~/projects/light.sh`: `bash checks45.sh short`, `long`, `misA`, `misB`. One line per check in `~/projects/cy-scratch/call45.Tv4Z/out/checks/LIST-<group>`, ended by a line `end <group>`; each check's output beside it as `c-<name>.txt`. Look for lines that do not say `exit 0`: two are known to end 1 (`pay-mis`, which is `pay_check.py misreadings`, and `acq-dropped`). In `misA` and `misB` every plant of `joined_misread.py` must be noticed by an example; the plants of this call (names in `REPORT.md` §7 and in the Guard lines of B-147 to B-152) **have not been run once**, so a plant that nothing notices is possible there. `LIST-pay` has ended, all `exit 0`; of the others 61 checks had ended `exit 0` and none otherwise when I stopped.

Left, in order:

1. Read the four lists when they have ended. Run the three groups not started: `cd` to this folder, `L=~/projects/nanocrick-line ~/projects/light.sh bash checks45.sh acq`, then `later`, then `world` (same `LIST-` files). Mend what a list shows; after any change `joined/joined_rows.py` (125 examples, 0 differ, both models).
2. The Rust doc tests, once, with the machine alone: `bash rust45.sh` (in this folder; it waits for `~/projects/turnstile.lock` and `~/projects/machine.lock`, which another lane held, and writes `~/projects/nanocrick-line/target/line-call-45.txt` with the clock log's line before and after). **Not run**: I ended my queued run before it got the lock. Expected from the last report: 234; 74 with 2 ignored; 114 with 3 ignored. Check `df -h /mnt/c` first (93 GB free at 08:36).
3. `python3 -I ~/projects/nanocrick-notes/tools-main-pc/copyscan.py` over the four changed texts (`payments-specs.md`, `payments-design.md`, `versions-together-examples.md`, `BREAKS.md`) and this folder: 0 runs at 08:40, before `REPORT.md` and this section were written; run it again.
4. Put the results of 1 to 3 in place of the word `CHECKS` at the end of `REPORT.md`, and hand the report back in under 60 lines (`REPORT.md` §1 first).
5. Remove the scratch `~/projects/cy-scratch/call45.Tv4Z` (clone `build/` at the head, `frozen/` a tree at `5cd61a91`, `final/`, `out/`). Its outputs are copied to `out/` here except `out/checks/`; keep the `LIST-` files. The copies of `m45.py` need a tree at `5cd61a91` (§1).
6. Points 4 and 5 of the call: §3 below.

## 1. Where

- Line: `~/projects/nanocrick-line`, branch `cc/line`. Head before the call `5cd61a91`; the commits of the call are in `REPORT.md`.
- This folder: `HAND.md` (hand sheets, each written before its play), `m45.py` (copies of both joined models by text replacement, made from the models **as they were at `5cd61a91`**: use it with `JOINED=<a tree at 5cd61a91>/gym/card-year/third-model/joined`; on the built models only the copy `W`, which changes nothing, can be made), `d45.py` (`runs`, `show`), `par45.sh`, `draw45.sh`, `drawsum.py` (the draw and its table), `hc45.py` + `hand45.py` (hand cases), `read45.py` (one run step by step, long output: send it to a file), `examples45.py` (the examples written, and three that were not), `build45.py`, `out/` (every output the report cites), `part-b/` (the readings of a second agent, §3).
- A tree at `5cd61a91` for the copies: `git -C ~/projects/nanocrick archive 5cd61a91 gym/card-year/third-model | tar -x -C <scratch>`.

## 2. What the names mean

Readings of the condition of `PAY-201` (`HAND.md` has the table): W (built before the call), R1 (the candidate of call 44), R2, R3, **R4 (built)**, X (no rule: a copy of model A that is told which payments stood when each claim was taken). `.G`: the beginning of a cycle compared with the kept book before the step (B-149, built). `.F`: each closed day at least 0 where a cycle is formed anew (B-148, built). So `R4.G.F` on a tree at `5cd61a91` is what the line's models now do, and `W` on the line's own tree is the same.

## 3. Left for a later agent (points 4 and 5 of the call)

A second agent read the eleven runs before the call was narrowed. Its pages are in `part-b/` (`READ.md` lists them). **I have not checked its readings**; each line below says what it reported and the command that shows the run. All commands: `cd` to this folder, `export JOINED=<tree at 5cd61a91>/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1`, through `~/projects/light.sh`.

### 3.1 The three runs with a late fee (rules version 15, fee 3,000)

`python3 d45.py show ret SEED 15 3000 R4.G.F`; step by step `python3 read45.py ret SEED 15 3000 > FILE`; the second agent's `part-b/fee.py ret SEED 15 3000 R4.G.F` sets the fee's cent-days against every TICK.

| Seed | At the end | Reported |
|---|---|---|
| 4418553 | −18 | a verdict of day 62 gives a late fee of 3,000 back, the return of day 68 charges it again (`FEE_AGAIN`); the running cycle is formed without the fee on days 62 to 67, 18,000 cent-days. First apart day 69 (balance equal, sum 501,897 against 519,897) |
| 4418746 | −25 | the same with the give-back inside the cycle before: days 56 to 63, 18,000 cent-days in cycle 2 and 6,000 in cycle 3 |
| 4418929 | −124 | rate 9,999; the fee charged again is 2,500; days 62 to 79, 45,000 cent-days |

Reported verdict: explained by `PAY-198` ("a fee that is charged again is no part of it and is owed from the day of the return") with the clause of `PAY-213` on a fee charged at a return; my judge (`m45.judge`) does not model that clause, its compared account bears the fee from the day it was first charged. Two things in the report that a later agent should settle: (a) the days without the fee are `max(D + 1, first day of the credit's cycle)` to `r − 1`, not "from the give-back"; (b) in 4418553 and 4418929 the fee's days in the cycle that was cut before the credit stay charged (the credit gave their interest back, the return adds it again): that is `payments-design.md` §19, item 6, and not the clause of `PAY-213`. Not done: a smallest case, and a judge that holds the fees of the run itself (the Words of `payments-specs.md` define the account without the returned payments so).

### 3.2 B-150 and B-151

- B-150 (a return after the cut lowers what the cut charged; `returned_interest` below 0): a consequence of B-148. The floor ends it on its case: `python3 hc45.py N1b` on copies of both models (`out/hand-5.txt`): without the floor the balance after the return is 660 and `interest_added` is −30; with it 690 and 0, and 711 on 2 April. `call-44/wrong8_cases.py N1b` cannot play it on the built models, since its copies replace text that is no longer there.
- B-151 (a purchase that a late step put on the statement before bears interest after it was credited in full, when the claim names the later statement): untouched. It holds with and without a returned payment, so `PAY-213` does not decide it; `payments-design.md` §19, item 8, has it for the owner. `call-44/wrong8_cases.py N1` plays it.

### 3.3 The five runs of the kind "another day (PB19, PB20)"

`python3 d45.py show ret SEED R 0 R4.G.F X.G.F` with R 15, 15, 15, 21, 16.

| Seed | Version | Reported |
|---|---|---|
| 4415750 | 15 | a late step, PB19: claim 0 of day 42 is taken by the step of day 43 00:00, which closes due day 41. `SET_ASIDE` 0 with, 1 without; +191 cents, against the cardholder |
| 4412815, 4413449 | 15 | `SET_ASIDE` 1 with, 0 without; −1,212 and −122, for the cardholder. "A credit given later in the cycle of the claim ended its interest", **but not as PB20 has it**: the claim found interest running with and without the payment, and a later return that turns only the test sets it aside; the claim's day is not after its cycle's due day |
| 4432599 | 21 | the same; −247 |
| 4430493 | 16 | `same` under `R4.G.F` and `X.G.F`; its −89 under `W` were B-148 (`purchases` of day 33 is −30,000) |

The oracle `X.G.F` ends as `R4.G.F` in all five, so none is a matter of which payments stood. **Open, and worth a look before anything else here:** for 4412815, 4413449 and 4432599 the second agent tried a copy that judges a claim again for a turned test only when the due day lies before `opened_on` (`part-b/variant.py`): the three become `same` and the other eight seeds keep their cents. It was played on these eleven seeds alone, on model A alone, on no example. If it holds, `PAY-201` judges claims that a turned test cannot concern (a claim of a day up to the due day is set aside or not by the beginning of its cycle alone), and the second exception of `PAY-213` is narrower than its words.

### 3.4 Three runs put to their kind

| Seed | Version | Reported, and what my own runs show |
|---|---|---|
| 4416618 | 15 | B-148: `purchases` of day 33 is −15,000. Mine: `same` under `R4.G.F`, wrong −16 under `R4.G` (`out/six.txt`) |
| 4431491 | 19 | B-148: −7,500 on day 33. Mine: `same` under `R4.G.F`, wrong −8 under `R4.G` |
| 4431588 | 19 | B-149, not B-148: `same` under `R4.G` and `R4.G.F`, −489 under `W`, `R4`, `R4.F` (reported; not run by me) |

### 3.5 Plants that nothing notices

- From call 44, untouched: N8, N2 and the reader's 8, 15 and 17 (`call-44/REPORT.md` and `PART2.md` say what each is). The lines of `PAY-201` that N8 and the reader's plants sat on were rewritten in this call, so each has to be stated again against `judge_disputed` (model A) and `relive_disputed` (model B) as they now are.
- From this call: three clauses of the built rule have a hand case and no example, because the call was told to write no more examples than its ruling asks. Each is worked in `HAND.md`, played on both models, and ready in `examples45.py` (add its name to `WRITTEN`, raise the count in `joined_rows.py`, add the plant to `joined_misread.py`):

  | Clause | Case | Plant that nothing notices |
  |---|---|---|
  | a payment is gone, on its `returned_day`, for a claim that comes after the step that took it back | `H2` (438 cents) | model A `(r < y.returned_day or y.o in earlier)` → `r <= y.returned_day`; model B `else self.g(m, 56, 2))` → `else self.g(m, 56, 2) + 1)` |
  | a payment that one step credits and takes back stood for no claim | `H10` (482 cents) | model A `or y.o in earlier)` → `or y.returned_day == f)`; model B `f + 1 if m in self.lasted else` → `f + 1 if self.g(m, 56, 2) == f else` |
  | a day below 0 counts as 0 in a running cycle that is free (`PAY-144`) | `F144` (10,000 cent-days) | model A `sum(max(0, on(d, 'purchases')) for d in days)` → `sum(on(d, 'purchases') for d in days)`; model B has one line for both branches, and example PB27 notices its plant |

### 3.6 What the draw of this call left (23,300 runs; `out/drawsum.txt`, per seed `out/draw-*.txt`)

The judge of the draw (`m45.judge`) calls 21 runs of the built condition `wrong`. Put to kinds, not gone after:

- **A fee charged again, 12 runs** (`out/fees-*.txt`, script `fees45.py R SEED...`): seeds 4510225, 4511807, 4511858, 4512318, 4512968, 4513283, 4513627, 4513902 (version 15), 4523276 (17), 4526286, 4526423 (18), 4530122 (20), 9 to 79 cents below the judge's account. In each a returned payment carries `FEE_AGAIN` and the tables first part on the day after that return (in 4530122 a week after it). It is the kind of §3.1: the judge's account bears the fee from its first day, `PAY-213` from the return. None was compared with an account that owes the fee from the return on.
- **The floor and a later credit, 7 runs** (B-154): seeds 4602135 (+40), 4602361, 4602681, 4610853 (0 at the end), 4610942 (+42), 4611030 (+10), 4621117 (+15). Each is `same` without the floor. Read day by day: 4610942 alone (`out/looks-4610942.txt`, `python3 looks45.py tight 4610942 15 3000 20 33 R4.G.F R4.G`): the return forms the cycle with the floor (575,000, the sum of `PAY-219`), a dispute credited a day later takes its days off as they stand, and the cycle ends with 23,040 where the account without the payments has 23,000 and the comparison of `PAY-219` (`ByDayFloor`) 23,050. A later agent decides whether a credit in a cycle that a return formed should floor too (then `DISP-092`/`PAY-200` change) or `PAY-219` should say less.
- **The claim's own credit ends the interest, 2 runs**: seeds 4528834 (ret, −118; the same at versions 15, 19, 21) and 4622358 (tight, version 20, −119). `out/looks-*.txt`, `out/why-*.txt` (`why45.py` prints what the built model weighs at each return). In 4528834 the due day is the 24th, the payment of the 24th meets the test, the claim of the 25th is set aside; without the payment the test fails, the claim finds interest (`SET_ASIDE` 0), and the claim's own credit of the 30th ends it. The return of the 54th sees the cycle with the credit, finds the test met, judges nothing: it is PB20 with the claim's own credit, the second exception of `PAY-213`. The judge's `after` looks at credits of other disputes only (`f.o != d.o`), which is why it says `wrong`. 4622358 has the same marks and the same 115,000 cent-days; why its test does not fail at the return of the 30th I did not work out.
- **Where the copy that knows which payments stood ends otherwise, 3 runs** (B-153): 4527517 (ret, version 19, 306 cents against the cardholder), 4610287 (tight, fee 3,000, 104), 4611903 (tight, fee 3,000, 0). Each has a claim that a late step took (`late` in its line). `out/show-4527517.txt`. Not read record by record: whether each is PB30 itself (a payment of the claim's day credited by a later step) is not shown.
- `other late fees`, 2,865 runs: not compared with the account without the payments at all; `SET_ASIDE` at the end equals that account's in 2,828 and not in 37 (not looked at).
