# sk-interest: report

## What exists
See `FOR-INSPECTOR.md`. Branch `claude/sk-interest` at `c81e1c9`. No code, engine leaf or test was written.

## Verified
- **Sources.** 1026.5, .7, .10, .13, .52, .53, .54, .55 and Supplement I fetched from the eCFR versioner, issue 2026-12-22; SHA-256 equal to the registry in `card-year-design.md` §8.2. 1026.14 and 1026.60, which the draft says must be opened first, were opened; their hashes are in the design §10.
- **Values.** `python3 evidence/model.py`: a running-sum model and an item-by-item model in fractions agree on 4,000 random streams (15,795 statements, 6,160 with a positive sum, 2,558 cut late). E1 to E38 were computed by the first and checked by the second.
- **Power of the examples.** `python3 evidence/mut.py`: 27 wrong implementations, each caught by at least one of E1 to E38. The same script checks V30, and the statement side of V26 to V28, on 10,862 statement pairs of well-formed streams.
- E41's CRC routine reproduces the published CRC of the payment record in `rules-design.md` §3.6.

## Not verified
- Both models have one author. They share one reading of the text; the zero-context models are the real test.
- E39, E40, E42 to E44 and E47 were derived by hand or from single model figures, not run as record streams. The models work on accounts, not records.
- The LEDGER side of V27 to V29 was not run.
- The zero-context inspection of the phase has not happened.

## Findings
- With the draft's minimum of $25 or 1%, an account that pays each minimum can owe more every month; the version 4 minimum closes that from the second statement on (E38).
- A statement cut so late that it is never tested gives the account a free cycle (E32, E37). It follows version 3's rule for the late fee and favours the cardholder.
- `HOUSE-RULES.md` H4 ("truncate once per balance per cycle") agrees with the rule taken.

## Breaks
None in existing code; none was run.
