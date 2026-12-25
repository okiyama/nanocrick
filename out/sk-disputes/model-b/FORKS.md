# FORKS, model B (rules version 4)

Written from `disputes-specs.md` and `rules-specs.md` before the examples file was opened. "Impl." is what
`model.py` does. Day numbers: START_DAY 21184 = 2028-01-01, account with cycle day 1, so statement 0 has
cut_day 21185 and due_day 21207 (24 January).

## Two readings

| # | Place | Reading 1 | Reading 2 | Input where they differ | Impl. |
|---|---|---|---|---|---|
| F1 | "Words": first and last day when `S = START_NS` (the first effective TICK stands on START_NS) | By the formulas: first day START_DAY, last day START_DAY − 1 | "When the window lies within one day ... the two are that day": the empty window at START_NS has both START_DAY, or both START_DAY − 1 | A claim and its clearing before the first TICK: `opened_day` is START_DAY under 1; "closing midnight included" could be read to give START_DAY − 1, which DV5 then forbids | 1 |

One fork. No other sentence was found to admit two outcomes for one stream. Two places were weighed and change no byte: the
order of intake and endings across accounts (SETTLE-009's list does not name the new steps, but nothing crosses
accounts), and whether DISP-064's "all cut statements" is read at the ending or at the end of the step (a statement cut
later in the step has G = 0).

## Gaps and suspected errors (one reading implemented; the outcome looks unintended)

| # | Rules | What the text does | Input and arithmetic |
|---|---|---|---|
| E1 | DISP-063 with 055: `q = M(nb(i) − X − W − Y, f(i))` | `nb(i)` and `f(i)` still hold a late fee that the disputed item itself caused one cycle earlier and that G(i−1) gives back. So a fee on a fee survives a full credit of the only purchase | Item 600,000, nothing paid, fees 3,000 (24 Jan) and 4,100 (24 Feb), claim 10 March (reason 1), upheld in full. G(0) = 3,000 − min(3,000, M(0,0)=0) = 3,000. q(1) = M(603,000 − 600,000 = 3,000, f 3,000) = 3,000; G(1) = 4,100 − 3,000 = 1,100. `fee_credited` 4,100 of 7,100; the account still owes 3,000 although nothing but the erroneous item was ever bought. Verified: `probe.py` "fee on fee" |
| E2 | DISP-061 `P(i)`, DISP-063 `P(i) >= q` | `P(i)` is every payment of the following cycle, those after the due day included, so a payment made late wipes the whole fee | Item 600,000, nothing by 24 Jan (fee 3,000), pays 2,500 on 26 Jan, claims 500,000 on 27 Jan, upheld. q = M(100,000,0) = 2,500 <= P = 2,500, so `fee_credited` = 3,000; the 2,500 came after the due day, so without the disputed 500,000 the fee would still have been charged. Selftest `payment_after_due_day_counts_in_P` |
| E3 | DISP-063 to 064 are evaluated only when a dispute ends | `P(i)` grows after the ending; G(i) rises but nothing recomputes it. A later unrelated credit collects the difference into its own `fee_credited` | E2 with the verdict before the late payment: q = 2,500 > P = 0, so `fee_credited` = 3,000 − 2,500 = 500, not 3,000. Paying 2,500 afterwards changes nothing until another dispute ends, whose `fee_credited` then gets the rest |
| E4 | DISP-054 `W(c)` with 064 | `W` takes out the whole `late_fee`, also the part already credited by an ended dispute, which `new_balance` no longer holds: subtracted twice | LATE_FEE_FIRST 65,535; items A 4,000,000, B 1,000, C 3,000,000; claims A and B on 26 Jan; A upheld 27 Jan: G(0) = 65,535 − M(3,001,000,0)=30,010 = 35,525. At 1 Feb nb = 3,031,010, X = 1,000, W = 65,535, req = M(2,964,475,0) = 29,644, below the 30,000 that C alone needs. `probe.py` "W twice" |
| E5 | DISP-034 and 041 use the days of the step, not the leg's stored second (`claim_s`, `verdict_s`) | A claim stamped within 60 days is refused, and a verdict stamped before `resolve_by` is overtaken by a lapse, when the TICK is late | Claim (reason 3, item of statement 0) stamped 2 March 12:00, next TICK 4 March after one on 3 March 00:00: first day 3 March = cut_day + 61, refused |
| E6 | DISP-066 | Shows credits of states 2, 3 and 5 with `closed_cycle = c`; a dispute ended after the last cut (`closed_cycle` = number of statements) is shown nowhere | Dispute ending after the last cycle close of the range |

## Cases the text settles, which a reader could get wrong

| # | Place | Implemented |
|---|---|---|
| S1 | DISP-032 test 8 looks at states 1 to 5 only, so a denied dispute blocks a second claim on its item and a refused one does not | as stated |
| S2 | DISP-038 `r` is the first day of the step, not the day of the leg | as stated |
| S3 | DISP-046: a claim whose `resolve_by` is the due day of a statement still counts for that due test, then lapses | as stated |
| S4 | DISP-057: `past_due` is set when `cycle_payments < req`, also when the fee charged is 0 (fee amounts 0) | as stated |
| S5 | STMT-059 with DISP-059: `minimum_due` on the statement includes disputed amounts; only the due test uses `req` | as stated |
| S6 | DISP-044: a denial ignores `verdict_amount`; a claim larger than `posted` is capped at `posted` | as stated |
