# sk-stand-in

Branch `claude/sk-stand-in`, head `658499a`. See `FOR-INSPECTOR.md` for files and forks.

## Verified (run in `evidence/`)
| Command | Result |
|---|---|
| `python3 base_check.py` | model equals numbers fixed in `rules-specs.md` (fees F0, F4; §10.1; both known-answer CRCs) |
| `python3 cross_v3.py 200` | model at `R` 2 and 3 equals `run-notes/pyoracle-a` on 200 hostile streams, every table, egress and dead letter |
| `python3 examples.py OUT.md` | 45 examples; expected values written by hand, all equal to the model at the first run |
| `python3 fuzz.py 600` | V1, V7, V8, V10, V11, V17, VS1, VS2 after every record, VS3 after midnight steps; `STANDIN-011` (R 3 against R 4) on a third of the streams |
| `python3 mutants.py` | 29 wrong readings, each caught by an example. One (reset for open accounts only) was not at first; S25 was extended |

I wrote the lines, the model and the hand values. Their agreement does not show that the lines read the same to someone else.

## Not verified
- VS4 and VS5 were not evaluated on generated well-formed streams; nor were the resume example (S41) by an actual restart, and nothing was built or run in Rust.
- Mastercard 2.2.2 and 2.3 and Visa 0004385 and 0005498 were read through WebFetch's summarising reader (the Mastercard base rules twice, the others once), not as page text. A direct download of the Mastercard PDF returned 403, and I did not try further. The Visa file is the April 2024 edition on a `bo.review.visa.com` address found by search. Check the current edition.

## Findings
1. **The timer has a published value.** Visa ID 0004385: 10 s for point-of-sale requests in the US, 5 s in Europe. The draft's 2 s default was kept, as instructed.
2. **Mastercard's published limits for US debit accumulate over days 1 to 4**; here each day starts at 0. No figure for credit was found.
3. The draft's premise (sources unopened) is out of date, as `out/cite-other` also found.
4. By reading: no invariant of version 3 notices an undefined bit set in `APPROVAL.legs`; `WIRE-110` forbids it, V13 covers reserved bytes only.

## Breaks
None in existing code; none was run.
