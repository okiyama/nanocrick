# Call 45: state

Written 2 January 2027. The call was narrowed while it ran: points 1, 2 and 3 are done here (`REPORT.md`); points 4 and 5 are left, and §3 below is the list a later agent can take up without asking.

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

- B-150 (a return after the cut lowers what the cut charged; `returned_interest` below 0): a consequence of B-148. Whether the built floor ends it is in `REPORT.md` (`out/n1b-build.txt`: `call-44/wrong8_cases.py N1b` on the built models).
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
