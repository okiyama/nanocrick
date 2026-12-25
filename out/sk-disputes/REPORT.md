# sk-disputes: report

See `FOR-INSPECTOR.md` for commit, files, provisional answers and forks.

## Verified
- 12 CFR 1026.12, 1026.13 and Supplement I fetched from the eCFR versioner API, issue 2026-12-22 (`curl --compressed`); SHA-256 equal to `card-year-design.md` §8.2. The paragraphs and comments cited were read there. 1026.7, 1026.11 and 1026.52 were fetched from the same issue for 7(b)(3), 11(a)(1) and 52(b)(2)(i)(A).
- `python3 /home/claude/nc/out/sk-disputes/check.py`: my Python model gives version 3's cases F0 to F3 and the PAYMENT known-answer CRC.
- `fuzz.py`, seeds 0 to 399 (`fuzz.log`): the model holds these conditions at every midnight: DV1 to DV4, the `resolve_by` part of DV5, the upper bound of `credited` in DV7, the bound of DV8, DV9, and version 3's fee rule. Not checked by it: the rest of DV5 and DV7, DV6, DV10 to DV13.
- `python3 gen.py OUT` writes the values of G1 to G36.

## Not verified
- The examples come from the same author's model as the lines. No independent model has been written from the lines yet.
- No zero-context inspection has been done: this agent has no subagent tool.
- No code, no cargo, no engine, world or proof leaf.

## Breaks
None found: nothing here is built.
