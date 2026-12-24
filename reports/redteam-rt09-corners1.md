# Red team rt09-corners1: corners of the generator at rules version 1

Binary: `~/projects/card-year-run/redteam/bin/card-year`. Scripts and raw results: `~/projects/card-year-run/redteam/rt09-corners1/`
(`corner.py`, lists `a a0 a2 b b2 b3 c0 c1 c2 .txt`, results of the same names `.tsv`; `refuse.sh`; `fuzz.py`, `fuzz.tsv`).
"Accepted" below means: `run`; `check-stream`; `run --kill-seed 3 --kills 8`; `check`; `compare --epochs all`; a second
`run` in another empty directory with `--partition 1,1,1 --batch 7 --ring 2 --verify-ownership --check-invariants`; and
closing days, due days and the chain of balances of every statement worked out again from rules-design 6.4 in Python.
All digests had to be equal.

## Breaks

### 1. Running out of memory aborts the process (signal 6) where a refusal is due

New variant of B-020 (fixed there for one image read). The README lists growth "until memory or time runs out" as not
attacked, so the owner may call this a declared gap; the process still dies of a signal with no named code.

```
bash -c 'ulimit -v 300000; exec card-year run --dir D --accounts 16 --approvals-per-account 65535 --end-date 2028-01-01'
```

- Expected: a named refusal, as the oracle's is when its own table does not fit (exit 70) or `NC-E-IO`.
- Seen: `memory allocation of 67108864 bytes failed`, exit 134 (SIGABRT), no digest. The same with `--accounts 8` and 4 (smallest).
  With `--accounts 1` it exits 0.
- Reproduced from an empty directory: 2 of 2 with 16 accounts at this limit; 5 of 5 with 16 accounts and no traffic
  (twice at 200 MB, three times at 450 MB). 16 accounts and no traffic also aborted at 90, 120, 150, 250, 300, 350 and 600 MB, and
  passed at 900 MB. The table is 67 MB. With 4 and with 8 accounts it was run once each.
- `run` aborts after both savepoints are committed. In the one case tried, the same `run` without the limit resumed from
  epoch 2 and printed the reference digest, so nothing is lost.
- `check`, `export`, `report summary` and `compare` on a finished 67 MB directory abort as well: 11 of 12 runs at 90, 200
  and 450 MB. The twelfth, `compare` at 200 MB, refused properly: `NC-E-IO: ... out of memory`, exit 74.
- Only an address-space limit was used. Real exhaustion of the machine was not tried, because other agents share it.
- Cause not traced. One candidate by reading: `savepoint::image` in `crates/nanocrick-core/src/savepoint.rs` allocates a
  whole image without a fallible reservation.

### 2. Minor: a run refused by the pre-pass has already made its directory

```
card-year run --dir D --approvals-per-account 1
```

- Expected (dispatch, and world-design 5.4 "No file or directory is created ... before every check has passed"): no `D`.
- Seen: exit 64, `approvals_per_account = 1 is too small for the busiest account; the smallest sufficient value is 148`,
  and `D` exists with an empty `command.lock`. Missing parents are made too (`x3/a/b`). `generate` does the same, and so
  does the refusal by the oracle (exit 70, table too large to allocate).
- proof-design 2.1 allows a refusal to add an empty lock file, so this is two documents in disagreement more than a wrong
  program. A correct `run` in the leftover directory gives the right digest (3 of 3).

### Observation: refusals of a parameter have no code name

They exit 64 and name the parameter (`card-year: cycle_day_max = 29 is outside 1 to 28`), without a `CARD-E-...` code. That
is what world-design 2.3 promises; the dispatch asked for a named code. The two exit-70 messages for a table too large name
only `A and N` (B-019, known).

## Answers to the dispatch's questions

- Cycle days 29, 30 and 31 cannot be asked for: the accepted range is 1 to 28, so every month has every closing day.
  Day 28 closes on 28 February in 2027 and 2028.
- More requests than approval slots cannot happen in a generated stream: the pre-pass refuses it and names the smallest
  sufficient value, or says that no accepted value suffices (65,535 slots, 66,240 requests).
- The seventeenth and later requests in a window are answered `UNLOGGED`; pipeline and oracle agree on up to 1,440 requests
  of an account in one window (`dense-1440-p86400`).
- A limit of 0 is refused; 1 and 99,999,999 cents are accepted.
- The largest accepted account count is 1,073,741,823 with one approval slot (one more is refused with 64). It asks for a
  table of 275 GB and ends in exit 70 here. The largest count run to the end was 200,000.

## Table: refused

| Corner | Parameters | Outcome |
|---|---|---|
| cd29 | `--cycle-day-max 29` | refused  rc=64 card-year: cycle_day_max = 29 is outside 1 to 28 |
| cd30 | `--cycle-day-min 30 --cycle-day-max 30` | refused  rc=64 card-year: cycle_day_min = 30 is outside 1 to 28 |
| cd31 | `--cycle-day-min 31 --cycle-day-max 31` | refused  rc=64 card-year: cycle_day_min = 31 is outside 1 to 28 |
| cd0 | `--cycle-day-min 0` | refused  rc=64 card-year: cycle_day_min = 0 is outside 1 to 28 |
| cd-inverted | `--cycle-day-min 9 --cycle-day-max 8` | refused  rc=64 card-year: cycle_day_min = 9 is above cycle_day_max = 8 |
| cd256 | `--cycle-day-max 256` | refused  rc=64 card-year: cycle_day_max: "256" is not in the text form of this parameter |
| max-days-plus1 | `--accounts 1 --start-date 2000-02-29 --end-date 2010-03-08 --settlement-period-s 86400 --approvals-per-account 30000` | refused  rc=64 card-year: end_date = 2010-03-08 makes a range of 3661 days, more than 3660 |
| before-2000 | `--start-date 1999-12-31` | refused  rc=64 card-year: start_date = 1999-12-31 is outside 2000-01-01 to 2099-12-31 |
| after-2099 | `--start-date 2099-12-31 --end-date 2100-01-01` | refused  rc=64 card-year: end_date = 2100-01-01 is after 2099-12-31 |
| end-before-start | `--start-date 2028-01-31 --end-date 2028-01-30` | refused  rc=64 card-year: end_date = 2028-01-30 is before start_date = 2028-01-31 |
| feb30 | `--start-date 2028-02-30 --end-date 2028-03-10` | refused  rc=64 card-year: start_date: "2028-02-30" is not in the text form of this parameter |
| feb29-2027 | `--start-date 2027-02-29 --end-date 2027-03-10` | refused  rc=64 card-year: start_date: "2027-02-29" is not in the text form of this parameter |
| feb29-2100 | `--end-date 2100-02-29` | refused  rc=64 card-year: end_date: "2100-02-29" is not in the text form of this parameter |
| p59 | `--settlement-period-s 59` | refused  rc=64 card-year: settlement_period_s = 59 is outside 60 to 86400 |
| p0 | `--settlement-period-s 0` | refused  rc=64 card-year: settlement_period_s = 0 is outside 60 to 86400 |
| p86401 | `--settlement-period-s 86401` | refused  rc=64 card-year: settlement_period_s = 86401 is outside 60 to 86400 |
| p172800 | `--settlement-period-s 172800` | refused  rc=64 card-year: settlement_period_s = 172800 is outside 60 to 86400 |
| p7000 | `--settlement-period-s 7000` | refused  rc=64 card-year: settlement_period_s = 7000 does not divide 86400 |
| p61 | `--settlement-period-s 61` | refused  rc=64 card-year: settlement_period_s = 61 does not divide 86400 |
| n0 | `--approvals-per-account 0` | refused  rc=64 card-year: approvals_per_account = 0 is outside 1 to 65535 |
| n65536 | `--accounts 2 --approvals-per-account 65536` | refused  rc=64 card-year: approvals_per_account = 65536 is outside 1 to 65535 |
| limit0 | `--limit-bands 1:0:0` | refused  rc=64 card-year: limit_bands: row 1 breaks 1 <= low = 0 <= high = 0 <= 99999999 |
| limit-max1 | `--limit-bands 1:1:100000000` | refused  rc=64 card-year: limit_bands: row 1 breaks 1 <= low = 1 <= high = 100000000 <= 99999999 |
| limitstep0 | `--limit-step 0` | refused  rc=64 card-year: limit_step = 0 is outside 1 to 99999999 |
| limitstep-over | `--limit-step 100000000` | refused  rc=64 card-year: limit_step = 100000000 is outside 1 to 99999999 |
| limit-inverted | `--limit-bands 1:5:4` | refused  rc=64 card-year: limit_bands: row 1 breaks 1 <= low = 5 <= high = 4 <= 99999999 |
| limit-neg | `--limit-bands 1:-5:4` | refused  rc=64 card-year: limit_bands: "1:-5:4" is not in the text form of this parameter |
| limit-weight0 | `--limit-bands 0:5:6` | refused  rc=64 card-year: limit_bands: weight of row 1 = 0 is outside 1 to 1000000 |
| limit-17rows | `--limit-bands 1:1:1,1:2:2,1:3:3,1:4:4,1:5:5,1:6:6,1:7:7,1:8:8,1:9:9,1:10:10,1:11:11,1:12:12,1:13:13,1:14:14,1:15:15,1:16:16,1:17:17` | refused  rc=64 card-year: limit_bands: number of rows = 17 is outside 1 to 16 |
| accounts-over | `--accounts 1073741824 --approvals-per-account 1 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | refused  rc=64 card-year: slot_count = 4294967297 is above 4294967295: accounts = 1073741824 and approvals_per_account = 1 need too many slots |
| accounts-u32max | `--accounts 4294967295 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | refused  rc=64 card-year: slot_count = 1112396529406 is above 4294967295: accounts = 4294967295 and approvals_per_account = 256 need too many slots |
| accounts-2e32 | `--accounts 4294967296` | refused  rc=64 card-year: accounts: "4294967296" is not in the text form of this parameter |
| burst-gap-over | `--burst-size-max 1000 --burst-gap-max-s 87` | refused  rc=64 card-year: burst_gap_max_s = 87 lets a burst of burst_size_max = 1000 requests last longer than a day |
| burst-1001 | `--burst-size-max 1001 --burst-gap-max-s 1` | refused  rc=64 card-year: burst_size_max = 1001 is outside 1 to 1000 |
| burst-inverted | `--burst-size-min 21 --burst-size-max 20` | refused  rc=64 card-year: burst_size_min = 21 is above burst_size_max = 20 |
| burst-permille1001 | `--burst-permille 1001` | refused  rc=64 card-year: burst_permille = 1001 is outside 0 to 1000 |
| q1-rate-over | `--candidates-per-day 1 --activity-classes 1:1001` | refused  rc=64 card-year: activity_classes: rate of row 1 = 1001 is outside 0 to 1000 |
| q0 | `--candidates-per-day 0` | refused  rc=64 card-year: candidates_per_day = 0 is outside 1 to 1440 |
| q1441 | `--candidates-per-day 1441` | refused  rc=64 card-year: candidates_per_day = 1441 is outside 1 to 1440 |
| issuer0 | `--issuers 0` | refused  rc=64 card-year: issuers = 0 is outside 1 to 65535 |
| issuer65536 | `--issuers 65536` | refused  rc=64 card-year: issuers = 65536 is outside 1 to 65535 |
| lag-32 | `--clearing-lag-weights 1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1` | refused  rc=64 card-year: clearing_lag_weights: number of entries = 32 is outside 1 to 31 |
| lag-0 | `--clearing-lag-weights 0,1` | refused  rc=64 card-year: clearing_lag_weights: entry 1 = 0 is outside 1 to 1000000 |
| prompt1001 | `--prompt-permille 1001` | refused  rc=64 card-year: prompt_permille = 1001 is outside 0 to 1000 |
| step7 | `--submission-step-s 7` | refused  rc=64 card-year: submission_step_s = 7 does not divide 86400 |
| merchant-over | `--merchants 1048577` | refused  rc=64 card-year: merchants = 1048577 is outside 1 to 1048576 |
| acct0 | `--accounts 0` | refused  rc=64 card-year: accounts = 0 is outside 1 to 4294967295 |

Refused after the directory was made (break 2):

| Corner | Parameters | Outcome |
|---|---|---|
| n1-busy | `--approvals-per-account 1` | BREAK?  DIR MADE rc=64 card-year: approvals_per_account = 1 is too small for the busiest account; the smallest sufficient value is 148 |
| dense-n-max-less1 | `--accounts 1 --start-date 2028-01-01 --end-date 2028-01-01 --candidates-per-day 1440 --activity-classes 1:1440000 --burst-permille 0 --approvals-per-account 1439` | BREAK?  DIR MADE command.lock rc=64 card-year: approvals_per_account = 1439 is too small for the busiest account; the smallest sufficient value is 1440 |
| dense-over-65535 | `--accounts 1 --end-date 2028-02-15 --candidates-per-day 1440 --activity-classes 1:1440000 --burst-permille 0 --approvals-per-account 65535` | BREAK?  DIR MADE command.lock rc=64 card-year: approvals_per_account = 65535 is too small for the busiest account; no accepted value suffices |

Refusals against a finished directory (`refuse.sh`): 10 of 10 left every file unchanged and printed no digest. Three of these ten only tested a flag given twice, not the parameter meant.

## Table: accepted

| Corner | Parameters | Outcome |
|---|---|---|
| one-acct-one-day | `--accounts 1 --end-date 2028-01-01 --activity-classes 1:4000` | held / records 47 slots 260 stmts 0 APPROVED:9 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:9 CLEARED:0 beyond 9 digest 284a63c9e81a 7s |
| one-acct-month | `--accounts 1 --activity-classes 1:4000` | held / records 1091 slots 260 stmts 1 APPROVED:36 DECLINED_FUNDS:102 UNLOGGED:0 OPEN:0 CLEARED:36 beyond 0 digest 0d703e2fc119 43s |
| one-acct-one-slot | `--accounts 1 --approvals-per-account 1 --end-date 2028-01-01 --activity-classes 1:0 --burst-permille 1000 --burst-size-min 1 --burst-size-max 1` | held / records 31 slots 5 stmts 0 APPROVED:1 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:1 CLEARED:0 beyond 1 digest a047590bde20 8s |
| sameday-cycle-hit | `--accounts 20 --end-date 2028-01-01 --cycle-day-min 1 --cycle-day-max 1` | held / records 96 slots 5181 stmts 20 APPROVED:24 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:24 CLEARED:0 beyond 24 digest 40f75eb95382 9s |
| sameday-cycle-miss | `--accounts 20 --end-date 2028-01-01 --cycle-day-min 2 --cycle-day-max 2` | held / records 96 slots 5181 stmts 0 APPROVED:24 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:24 CLEARED:0 beyond 24 digest ae6783a6e702 8s |
| start-dec31 | `--accounts 50 --start-date 2027-12-31 --end-date 2028-01-10` | held / records 1829 slots 13001 stmts 17 APPROVED:462 DECLINED_FUNDS:90 UNLOGGED:0 OPEN:65 CLEARED:397 beyond 65 digest 84e26dc4acba 22s |
| one-day-dec31 | `--accounts 50 --start-date 2027-12-31 --end-date 2027-12-31` | held / records 179 slots 12951 stmts 0 APPROVED:50 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:49 CLEARED:1 beyond 49 digest da00d3ab26ad 10s |
| end-jan1-2029 | `--accounts 50 --start-date 2028-12-20 --end-date 2029-01-01` | held / records 2261 slots 13001 stmts 15 APPROVED:596 DECLINED_FUNDS:86 UNLOGGED:4 OPEN:85 CLEARED:511 beyond 85 digest eb936dd6a146 21s |
| two-new-years | `--accounts 10 --start-date 2027-12-31 --end-date 2029-01-01 --approvals-per-account 4096` | held / records 20267 slots 41121 stmts 121 APPROVED:1202 DECLINED_FUNDS:3714 UNLOGGED:10 OPEN:0 CLEARED:1202 beyond 0 digest 19e9b134ef34 812s |
| leap-feb-only | `--accounts 50 --start-date 2028-02-29 --end-date 2028-02-29` | held / records 159 slots 12951 stmts 0 APPROVED:40 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:39 CLEARED:1 beyond 39 digest 4e15e99cff28 7s |
| leap-span | `--accounts 50 --start-date 2028-02-27 --end-date 2028-03-02` | held / records 907 slots 13001 stmts 8 APPROVED:259 DECLINED_FUNDS:15 UNLOGGED:0 OPEN:78 CLEARED:181 beyond 78 digest a0e6539c28e0 9s |
| leap-cd28 | `--accounts 50 --start-date 2028-02-28 --end-date 2028-03-28 --cycle-day-min 28 --cycle-day-max 28` | held / records 5047 slots 13001 stmts 100 APPROVED:1169 DECLINED_FUNDS:395 UNLOGGED:1 OPEN:55 CLEARED:1114 beyond 55 digest 3ffb7a05fb29 31s |
| nonleap-cd28 | `--accounts 50 --start-date 2027-02-28 --end-date 2027-03-28 --cycle-day-min 28 --cycle-day-max 28` | held / records 4978 slots 13001 stmts 100 APPROVED:1190 DECLINED_FUNDS:335 UNLOGGED:7 OPEN:54 CLEARED:1136 beyond 54 digest 1e01c1b5755e 29s |
| cd1-3months | `--accounts 10 --start-date 2028-01-01 --end-date 2028-04-01 --cycle-day-min 1 --cycle-day-max 1 --approvals-per-account 2048 --settlement-period-s 86400` | held / records 3411 slots 20541 stmts 40 APPROVED:725 DECLINED_FUNDS:523 UNLOGGED:0 OPEN:7 CLEARED:718 beyond 7 digest ff320b5bd51f 223s |
| end-in-feb29 | `--accounts 40 --start-date 2028-02-10 --end-date 2028-02-29 --settlement-period-s 14400 --approvals-per-account 512` | held / records 2715 slots 20601 stmts 28 APPROVED:710 DECLINED_FUNDS:224 UNLOGGED:0 OPEN:46 CLEARED:664 beyond 46 digest b65e5e57437e 103s |
| cd28-3months | `--accounts 10 --start-date 2027-12-28 --end-date 2028-03-28 --cycle-day-min 28 --cycle-day-max 28 --approvals-per-account 4096 --settlement-period-s 86400` | held / records 3396 slots 41021 stmts 40 APPROVED:723 DECLINED_FUNDS:516 UNLOGGED:0 OPEN:2 CLEARED:721 beyond 2 digest f5cc67867c2e 170s |
| cd5-6 | `--accounts 40 --start-date 2027-11-05 --end-date 2028-02-06 --cycle-day-min 5 --cycle-day-max 6 --approvals-per-account 1024` | held / records 13449 slots 41201 stmts 160 APPROVED:2041 DECLINED_FUNDS:2471 UNLOGGED:7 OPEN:23 CLEARED:2018 beyond 23 digest f38e24056dc7 145s |
| century-first | `--accounts 20 --start-date 2000-01-01 --end-date 2000-03-01` | held / records 5164 slots 5221 stmts 41 APPROVED:830 DECLINED_FUNDS:566 UNLOGGED:3 OPEN:12 CLEARED:818 beyond 12 digest 7604f1e22208 57s |
| century-last | `--accounts 20 --start-date 2099-11-30 --end-date 2099-12-31` | held / records 2784 slots 5201 stmts 20 APPROVED:518 DECLINED_FUNDS:211 UNLOGGED:3 OPEN:21 CLEARED:497 beyond 21 digest e33e32d9fa52 33s |
| p60-day | `--accounts 20 --end-date 2028-01-01 --settlement-period-s 60 --activity-classes 1:20000` | held / records 2293 slots 5181 stmts 1 APPROVED:383 DECLINED_FUNDS:28 UNLOGGED:0 OPEN:376 CLEARED:7 beyond 376 digest 12e16cb7f892 7s |
| p60-week | `--accounts 20 --end-date 2028-01-07 --settlement-period-s 60` | held / records 10495 slots 5181 stmts 5 APPROVED:135 DECLINED_FUNDS:4 UNLOGGED:0 OPEN:28 CLEARED:107 beyond 28 digest c057165908ee 21s |
| p86400 | `--accounts 50 --settlement-period-s 86400` | held / records 4497 slots 12951 stmts 50 APPROVED:1154 DECLINED_FUNDS:478 UNLOGGED:7 OPEN:50 CLEARED:1104 beyond 50 digest 11e03e3f9eb2 48s |
| p86400-one-day | `--accounts 50 --settlement-period-s 86400 --end-date 2028-01-01 --activity-classes 1:20000` | held / records 2072 slots 12951 stmts 1 APPROVED:748 DECLINED_FUNDS:52 UNLOGGED:201 OPEN:733 CLEARED:15 beyond 733 digest 899edd93a222 8s |
| p43200 | `--accounts 50 --settlement-period-s 43200` | held / records 4528 slots 12951 stmts 50 APPROVED:1154 DECLINED_FUNDS:480 UNLOGGED:5 OPEN:50 CLEARED:1104 beyond 50 digest 5a5e7a43e919 43s |
| p675 | `--accounts 30 --settlement-period-s 675 --end-date 2028-01-05` | held / records 1096 slots 7771 stmts 5 APPROVED:158 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:56 CLEARED:102 beyond 56 digest 15b4f374caf7 8s |
| p64 | `--accounts 5 --settlement-period-s 64 --end-date 2028-01-02` | held / records 2749 slots 1296 stmts 1 APPROVED:17 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:12 CLEARED:5 beyond 12 digest 6efd75c25ff0 6s |
| n65535 | `--accounts 2 --approvals-per-account 65535` | held / records 1225 slots 131077 stmts 2 APPROVED:151 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:8 CLEARED:143 beyond 8 digest d1996961c4be 44s |
| n1-zero-traffic | `--accounts 100 --approvals-per-account 1 --activity-classes 1:0 --burst-permille 0` | held / records 878 slots 401 stmts 100 APPROVED:0 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:0 CLEARED:0 beyond 0 digest b4c799ddcb19 100s |
| zero-traffic-one-day | `--accounts 100 --approvals-per-account 1 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | held / records 128 slots 401 stmts 1 APPROVED:0 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:0 CLEARED:0 beyond 0 digest a707ade1d362 24s |
| zero-traffic-quarter | `--accounts 10 --approvals-per-account 1 --activity-classes 1:0 --burst-permille 0 --end-date 2028-03-31 --settlement-period-s 86400` | held / records 195 slots 61 stmts 30 APPROVED:0 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:0 CLEARED:0 beyond 0 digest 41c79cbb8c53 61s |
| limit1 | `--accounts 50 --limit-bands 1:1:1 --end-date 2028-01-08` | held / records 1067 slots 12951 stmts 12 APPROVED:0 DECLINED_FUNDS:407 UNLOGGED:0 OPEN:0 CLEARED:0 beyond 0 digest 70a3011af35b 12s |
| limit1-step-max | `--accounts 50 --limit-bands 1:1:99999999 --limit-step 99999999 --end-date 2028-01-08` | held / records 1067 slots 12951 stmts 12 APPROVED:0 DECLINED_FUNDS:407 UNLOGGED:0 OPEN:0 CLEARED:0 beyond 0 digest 81dcfd2d8630 21s |
| limit-max | `--accounts 50 --limit-bands 1:99999999:99999999 --limit-step 1 --end-date 2028-01-08` | held / records 1379 slots 12951 stmts 12 APPROVED:407 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:95 CLEARED:312 beyond 95 digest 85ea3409075f 36s |
| limit-16rows | `--accounts 50 --limit-bands 1:1:1,1:2:2,1:3:3,1:4:4,1:5:5,1:6:6,1:7:7,1:8:8,1:9:9,1:10:10,1:11:11,1:12:12,1:13:13,1:14:14,1:15:15,1000000:16:99999999 --end-date 2028-01-08` | held / records 1379 slots 12951 stmts 12 APPROVED:407 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:95 CLEARED:312 beyond 95 digest 1fa021ecf62c 18s |
| huge-amounts | `--accounts 20 --limit-bands 1:99999999:99999999 --categories 1:1:99999999:99999999 --end-date 2028-01-08` | held / records 569 slots 5181 stmts 5 APPROVED:17 DECLINED_FUNDS:148 UNLOGGED:0 OPEN:1 CLEARED:16 beyond 1 digest 55b8934818a5 16s |
| huge-amounts-low-limit | `--accounts 20 --limit-bands 1:99999998:99999998 --limit-step 1 --categories 9999:1:99999999:99999999 --end-date 2028-01-08` | held / records 553 slots 5181 stmts 5 APPROVED:0 DECLINED_FUNDS:165 UNLOGGED:0 OPEN:0 CLEARED:0 beyond 0 digest 2f03d4b156b2 22s |
| exact-limit | `--accounts 20 --limit-bands 1:100:100 --categories 1:1:100:100 --end-date 2028-01-08` | held / records 569 slots 5181 stmts 5 APPROVED:17 DECLINED_FUNDS:148 UNLOGGED:0 OPEN:1 CLEARED:16 beyond 1 digest cf2961858660 18s |
| one-cent | `--accounts 20 --limit-bands 1:5:5 --categories 1:1:1:1 --end-date 2028-01-08` | held / records 613 slots 5181 stmts 5 APPROVED:63 DECLINED_FUNDS:102 UNLOGGED:0 OPEN:3 CLEARED:60 beyond 3 digest 608d60f6fcc7 17s |
| burst-all-20 | `--accounts 30 --burst-permille 1000 --burst-size-min 20 --burst-size-max 20 --approvals-per-account 1024 --end-date 2028-01-05` | held / records 7750 slots 30811 stmts 5 APPROVED:1778 DECLINED_FUNDS:911 UNLOGGED:460 OPEN:484 CLEARED:1294 beyond 484 digest 48637738b09e 32s |
| burst-17 | `--accounts 30 --burst-permille 1000 --burst-size-min 17 --burst-size-max 17 --burst-gap-max-s 1 --activity-classes 1:0 --approvals-per-account 1024 --end-date 2028-01-05` | held / records 6437 slots 30811 stmts 5 APPROVED:1609 DECLINED_FUNDS:791 UNLOGGED:150 OPEN:430 CLEARED:1179 beyond 430 digest b609507e9bbf 29s |
| burst-1000-gap1 | `--accounts 5 --end-date 2028-01-05 --burst-permille 1000 --burst-size-min 1000 --burst-size-max 1000 --burst-gap-max-s 1 --approvals-per-account 8192 --limit-bands 1:99999999:99999999` | held / records 50568 slots 40976 stmts 1 APPROVED:559 DECLINED_FUNDS:0 UNLOGGED:24478 OPEN:198 CLEARED:361 beyond 198 digest 5a543fcaf143 32s |
| dense-1440 | `--accounts 4 --end-date 2028-01-03 --candidates-per-day 1440 --activity-classes 1:1440000 --approvals-per-account 8192` | held / records 35109 slots 32781 stmts 1 APPROVED:561 DECLINED_FUNDS:3497 UNLOGGED:13222 OPEN:94 CLEARED:467 beyond 94 digest 1947b0a33354 30s |
| dense-1440-p60 | `--accounts 4 --end-date 2028-01-02 --candidates-per-day 1440 --activity-classes 1:1440000 --approvals-per-account 8192 --settlement-period-s 60 --limit-bands 1:99999999:99999999` | held / records 29191 slots 32781 stmts 1 APPROVED:11520 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:8258 CLEARED:3262 beyond 8258 digest 6380d29b5a56 38s |
| dense-n-full | `--accounts 1 --end-date 2028-02-14 --candidates-per-day 1440 --activity-classes 1:1440000 --burst-permille 0 --approvals-per-account 64800` | held / records 130765 slots 64805 stmts 2 APPROVED:36 DECLINED_FUNDS:15134 UNLOGGED:49630 OPEN:0 CLEARED:36 beyond 0 digest 4cf2f268d7dc 100s |
| q1 | `--accounts 50 --candidates-per-day 1 --activity-classes 1:1000 --end-date 2028-01-05` | held / records 869 slots 12951 stmts 6 APPROVED:259 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:86 CLEARED:173 beyond 86 digest 3020e43c7b32 28s |
| issuer65535 | `--accounts 50 --issuers 65535 --end-date 2028-01-05` | held / records 814 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:78 CLEARED:156 beyond 78 digest 953e323ccc2e 17s |
| lag-31-last | `--accounts 50 --end-date 2028-02-15 --approvals-per-account 512 --clearing-lag-weights 1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1000000 --prompt-permille 0` | held / records 6687 slots 25801 stmts 76 APPROVED:1522 DECLINED_FUNDS:897 UNLOGGED:2 OPEN:880 CLEARED:642 beyond 880 digest 1adb02d16db4 58s |
| lag-all-beyond | `--accounts 50 --end-date 2028-01-01 --clearing-lag-weights 1 --prompt-permille 0` | held / records 176 slots 12951 stmts 1 APPROVED:49 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:49 CLEARED:0 beyond 49 digest cf4be45a287f 7s |
| prompt1000 | `--accounts 50 --prompt-permille 1000 --end-date 2028-01-05` | held / records 892 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:0 CLEARED:234 beyond 0 digest f2030b6e0028 12s |
| prompt1000-1s-p86400 | `--accounts 50 --prompt-permille 1000 --prompt-max-s 1 --settlement-period-s 86400 --end-date 2028-01-05` | held / records 777 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:0 CLEARED:234 beyond 0 digest e35c2b5bcac3 9s |
| step1 | `--accounts 50 --submission-step-s 1 --end-date 2028-01-05` | held / records 814 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:78 CLEARED:156 beyond 78 digest f1bcc96445b3 12s |
| merchant-max | `--accounts 50 --merchants 1048576 --end-date 2028-01-05` | held / records 812 slots 12951 stmts 6 APPROVED:231 DECLINED_FUNDS:9 UNLOGGED:0 OPEN:77 CLEARED:154 beyond 77 digest 1f95e215e4b1 10s |
| seedmax | `--accounts 50 --seed ffffffffffffffff --end-date 2028-01-05` | held / records 807 slots 12951 stmts 8 APPROVED:224 DECLINED_FUNDS:13 UNLOGGED:3 OPEN:75 CLEARED:149 beyond 75 digest b4803eecca6b 9s |
| acct-200k | `--accounts 200000 --approvals-per-account 1 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | held / records 200028 slots 800001 stmts 7062 APPROVED:0 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:0 CLEARED:0 beyond 0 digest d3626aa50896 76s |
| burst-16 | `--accounts 30 --burst-permille 1000 --burst-size-min 16 --burst-size-max 16 --burst-gap-max-s 1 --activity-classes 1:0 --approvals-per-account 1024 --end-date 2028-01-05` | held / records 6137 slots 30811 stmts 5 APPROVED:1609 DECLINED_FUNDS:791 UNLOGGED:0 OPEN:430 CLEARED:1179 beyond 430 digest 7f0fb80c7edf 150s |
| burst-1000 | `--accounts 5 --end-date 2028-01-05 --burst-permille 1000 --burst-size-min 1000 --burst-size-max 1000 --burst-gap-max-s 86 --approvals-per-account 8192` | held / records 46441 slots 40976 stmts 1 APPROVED:392 DECLINED_FUNDS:4263 UNLOGGED:18311 OPEN:16 CLEARED:376 beyond 16 digest 0dddd9df163a 53s |
| burst1-gap86400 | `--accounts 20 --burst-permille 1000 --burst-size-min 2 --burst-size-max 2 --burst-gap-max-s 86400 --end-date 2028-01-05` | held / records 907 slots 5181 stmts 3 APPROVED:276 DECLINED_FUNDS:10 UNLOGGED:0 OPEN:89 CLEARED:187 beyond 89 digest e3ccba4bccf1 32s |
| dense-1440-p86400 | `--accounts 4 --end-date 2028-01-03 --candidates-per-day 1440 --activity-classes 1:1440000 --approvals-per-account 8192 --settlement-period-s 86400 --limit-bands 1:99999999:99999999` | held / records 34668 slots 32781 stmts 1 APPROVED:192 DECLINED_FUNDS:0 UNLOGGED:17088 OPEN:97 CLEARED:95 beyond 97 digest 8305cbaea2eb 65s |
| dense-one-hour | `--accounts 4 --end-date 2028-01-03 --candidates-per-day 1440 --activity-classes 1:1440000 --approvals-per-account 8192 --hour-weights 1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1000000 --limit-bands 1:99999999:99999999` | held / records 34734 slots 32781 stmts 1 APPROVED:192 DECLINED_FUNDS:0 UNLOGGED:17088 OPEN:100 CLEARED:92 beyond 100 digest e5ed538d90d3 28s |
| dense-n-max | `--accounts 1 --start-date 2028-01-01 --end-date 2028-01-01 --candidates-per-day 1440 --activity-classes 1:1440000 --burst-permille 0 --approvals-per-account 1440` | held / records 2912 slots 1444 stmts 0 APPROVED:36 DECLINED_FUNDS:305 UNLOGGED:1099 OPEN:33 CLEARED:3 beyond 33 digest dff31866655b 18s |
| issuer1 | `--accounts 50 --issuers 1 --end-date 2028-01-05` | held / records 814 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:78 CLEARED:156 beyond 78 digest e4e05a509059 34s |
| issuer65535-all | `--accounts 65536 --issuers 65535 --end-date 2028-01-01 --approvals-per-account 8 --activity-classes 1:100 --burst-permille 0` | held / records 78602 slots 720897 stmts 2227 APPROVED:6426 DECLINED_FUNDS:25 UNLOGGED:0 OPEN:6290 CLEARED:136 beyond 6290 digest 9c6536d0116b 97s |
| lag-only1-step86400 | `--accounts 50 --clearing-lag-weights 1 --prompt-permille 0 --submission-step-s 86400 --end-date 2028-01-05` | held / records 847 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:45 CLEARED:189 beyond 45 digest db43683c4751 38s |
| prompt0 | `--accounts 50 --prompt-permille 0 --end-date 2028-01-05` | held / records 812 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:80 CLEARED:154 beyond 80 digest e8dba5904ffd 28s |
| prompt1000-1s | `--accounts 50 --prompt-permille 1000 --prompt-max-s 1 --end-date 2028-01-05` | held / records 892 slots 12951 stmts 6 APPROVED:234 DECLINED_FUNDS:6 UNLOGGED:0 OPEN:0 CLEARED:234 beyond 0 digest 6d27e7acbc99 31s |
| prompt1000-day | `--accounts 50 --prompt-permille 1000 --prompt-max-s 86400 --settlement-period-s 60 --end-date 2028-01-03` | held / records 4766 slots 12951 stmts 2 APPROVED:138 DECLINED_FUNDS:0 UNLOGGED:0 OPEN:24 CLEARED:114 beyond 24 digest c73cb104fd7f 31s |
| merchant1 | `--accounts 50 --merchants 1 --end-date 2028-01-05` | held / records 815 slots 12951 stmts 6 APPROVED:235 DECLINED_FUNDS:5 UNLOGGED:0 OPEN:78 CLEARED:157 beyond 78 digest 866c1068615d 25s |
| seed0 | `--accounts 50 --seed 0000000000000000 --end-date 2028-01-05` | held / records 929 slots 12951 stmts 13 APPROVED:277 DECLINED_FUNDS:4 UNLOGGED:0 OPEN:88 CLEARED:189 beyond 88 digest 65fdd814c30b 32s |

## Random mixtures of the same extremes

`python3 fuzz.py 1 420 fuzz.tsv`: 44 worlds of 1 to 3 days around year ends, 29 February and a month end, each with
`--approvals-per-account` at exactly the smallest accepted value; 44 held. Parameters in `fuzz.tsv`.

## Memory probes (the first column of the parameters is the limit in bytes)

| Corner | Parameters | Outcome |
|---|---|---|
| mem-max-accounts | `4000000000 --accounts 1073741823 --approvals-per-account 1 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=70 digest=None dir=[('command.lock', 0)] / card-year: the oracle refuses parameters the generator accepts: A and N ask for a table of 274877906752 bytes, which cannot be allocated |
| mem-max-n | `4000000000 --accounts 65532 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=70 digest=None dir=[('command.lock', 0)] / card-year: the oracle refuses parameters the generator accepts: A and N ask for a table of 274869517888 bytes, which cannot be allocated |
| mem-60M | `60000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=70 digest=None dir=[('command.lock', 0)] / card-year: the oracle refuses parameters the generator accepts: A and N ask for a table of 67110976 bytes, which cannot be allocated |
| mem-90M | `90000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 524288 bytes failed |
| mem-120M | `120000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 33554432 bytes failed |
| mem-150M | `150000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 67108864 bytes failed |
| mem-200M | `200000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 134217728 bytes failed |
| mem-250M | `250000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 67108864 bytes failed |
| mem-300M | `300000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 67108864 bytes failed |
| mem-350M | `350000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 67108864 bytes failed |
| mem-450M | `450000000 --accounts 16 --approvals-per-account 65535 --activity-classes 1:0 --burst-permille 0 --end-date 2028-01-01` | mem rc=-6 digest=None dir=[('command.lock', 0), ('dlq.bin', 0), ('egress.bin', 0), ('epochs.tsv', 712), ('ingress.bin', 5632), ('ingress.manifest', 1284), ('lock', 0), ('sp.a', 67153920), ('sp.b', 67153920)] / memory allocation of 67108864 bytes failed |

## Not done

- The longest range (3,660 days) was never run; 3,661 is refused. The longest run was 368 days (`two-new-years`).
- A year of cycle day 1 alone was started and stopped by me for time; three months stand in for it.
- Many worlds were shortened to 5 or 8 days, because the machine was loaded.
- One kill seed only (3, 8 kills). No kill from outside.
- Accounts above 200,000, and tables near the size of the machine's memory.
- `--burst-gap-max-s`, `--hour-weights`, `--categories` and `--merchants` got a few values each.

## Side effect outside the scratch directory

This machine sends every abort to WSL's crash capture. My aborts left 10 dumps, about 1.1 GB, in
`/mnt/c/Users/Julian/AppData/Local/Temp/wsl-crashes/`. The folder held exactly 10 files, all from my process ids; it may
have dropped older dumps to make room. I did not intend this and did not touch the folder; the files can be deleted.
