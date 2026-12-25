# sk-approval-life

Branch `claude/sk-approval-life`, head `2495dcfbfd995610bc0dc3ffa55202bcea6d9b3c`. Files, provisional answers and forks: `FOR-INSPECTOR.md`.

## Checks (scripts and logs in `evidence/`)

- `python3 fuzz.py`: 6,000 random streams at R 4 and 5 against the invariants of the specs; 46,080 orderings of one request, two parts and a reversal, with TICKs and one repeat, give one `posted` and one `reversed_amount` for each choice of final part; 1,500 streams give equal results at R 4 and 5 but for `parts` and `legs` bit 2.
- `python3 check2.py`: a second implementation on raw slots reads the examples file and agrees with 1,460 values in 112 rows of 51 examples. X3 (accepted parameters) is a table of refusals and was not run.
- The generated CRC method reproduces `0x981BC068` of `rules-design.md` §3.6.

## Limits

- One author wrote the lines, both models and the examples. Agreement shows consistency, not that a stranger reads the lines the same way.
- The three statements shown (L16, L17, P13) come from the first model only.
- No card-year code or oracle ran, and no cargo command.
- LIFE-008 (R 3 equals R 4 when nothing expires) held in every such stream of `eq34.py`; see `eq34.log`.

## Sources

- Regulation Z: 1026.7, 1026.12, 1026.13 and Supplement I fetched from the eCFR for 2026-12-22; all four SHA-256 values equal the registry's.
- Mastercard Transaction Processing Rules, 9 June 2026: direct download refused (403); rules 2.5 to 2.11 read through WebFetch, a summarising reader. No wording was compared. The registry's grade "reported, not opened" and the draft's "could not be opened" are out of date; neither file was changed.

## Breaks

None: nothing built was run.
