# Forks in the text of rules versions 4 and 5

Written from `approval-life-specs.md` (`L` = `NC-GYM-CARD-RULES-LIFE-`) and `rules-specs.md`,
before the examples file was opened. "Taken" is what `model.py` does.

## F1. `STMT-027` against several postings of one approval (R 5). A contradiction, not listed as replaced
`STMT-027` names no version, so it holds at R 5 by the header of the life specs, and no row of its table
replaces it. It defines `STATEMENT.purchases` as "the sum of `APPROVAL.posted` over exactly those approvals
of the account that were posted by settlement steps after the one that cut the account's previous statement".
At R 5 `posted` is cumulative (L074) and one approval can be posted in two cycles.
- A: the statement holds `LEDGER.cycle_purchases` before the close (`STMT-018`, L076), the sum of the `d`s.
- B: it holds the sum of the whole `APPROVAL.posted` of the approvals posted since the last cut.
- Input: cycle day 1. 1 January: auth 30,000, clearing part 0 `more = 1` 12,000. Cycle closes for 1 January.
  4 January: part 1 final 18,000. Second statement: A `purchases` 18,000; B 30,000.
- Taken: A. B breaks `INV-003` / `INV-004`.

## F2. L093 "on its account"
"when a `REVERSAL` has been received for an approval, the card year shall subtract nothing from
`LEDGER.posted_balance` and nothing from `APPROVAL.posted` on its account."
- A: nothing is subtracted because of the reversal.
- B: from then on nothing is subtracted from that account's posted balance at all, payments (`SETTLE-060`) included.
- Input: a reversal, and a `PAYMENT` of 10,000 to the same account. A credits it, B does not.
- Taken: A.

## F3. L065 "so that an approval without its `AUTH_RECORD` record stays `PENDING`"
- A: expiry does not move it (the post rule still may: L079, `SETTLE-041`).
- B: it stays `PENDING` whatever else happens.
- Input: `AUTH_DECIDE` and `CLEARING`, no `AUTH_RECORD`, one TICK. A: state 2, flags 1. B: state 0.
- Taken: A (L079 is explicit).

## F4. L073 cites `SETTLE-048`, which the table replaces
L073 (R 4, states 0, 1, 3) says "act as `SETTLE-032` to `SETTLE-048` and `SETTLE-056` state"; the table gives
"`SETTLE-032` to `SETTLE-047`, `SETTLE-056`" as holding and `SETTLE-048` as replaced.
- A: `settled_s` of an `OPEN` approval that expires with no confirm and no post becomes `now` (L060).
- B: `SETTLE-048`, "neither ... applies", leaves it unchanged.
- Input: R 4, confirmed 1 January, no clearing, the expiry step. A: the step's stored second. B: the confirm's.
- Taken: A.

## Read closely and not counted as forks
- L057 measures `now` from the TICK's stored second, not from the last closed day boundary (L100 uses the
  boundary for the invariant, which is weaker and consistent).
- L054: expiry follows the over-clearing rule; an approval expiring in a step is never over at that moment.
- L078 to L083 "before the rule" means after the confirm rule (L054).
- L055/L085: a full reversal held before confirmation gives confirm and `REVERSED` in one step.
