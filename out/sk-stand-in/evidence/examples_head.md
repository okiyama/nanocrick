Provisional: built on the draft's recommended option. Julian has not ruled.

# stand-in — Worked Examples (rules version 4)

Rules: `stand-in-design.md`. Requirement lines: `stand-in-specs.md`. Every number here follows from those lines and the lines of `rules-specs.md`.

**Common to all examples**, unless one says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `R = 4`, `RUN_TAG = 1`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`.
- Then `C = 1` and `slot_count = 47`: WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6; APPROVAL 7 to 26 for account 0 and 27 to 46 for account 1. Request `n` of account 0 has slot `7 + n`.
- A TICK stands at 1 January 00:00 and at every full hour after it, before any other record of that instant. The TICKs are not listed.
- "request:" stands for two adjacent records, `AUTH_DECIDE` and `AUTH_RECORD`, with the same time, amount and payload. The outcome given is that of the first; the second is dropped.
- Authorizations, clearings and advices carry merchant 77, category 5411 and the account's own issuer (1 for account 0, 2 for account 1). Times are UTC, amounts are cents. `answer_ms` "never" is 4,294,967,295.
- A row marked **state** gives fields as they stand after every record above it and every TICK up to and including its time. It does not list every field that is not 0.
- "dropped" means accepted, with nothing written to egress or to the dead letters.

