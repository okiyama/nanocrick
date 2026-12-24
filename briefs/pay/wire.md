# Dispatch: payments lane `wire`

**Worktree** `~/projects/nanocrick-pay-wire`, **branch** `cc/pay-wire`. The lane's author wrote the skeleton of
rules version 2 first (signatures only, merged as 29dc0dd) and now fills in its own module.

**Your files:** those whose first line says `// lane: wire` (the `wire` module of `gym/card-year/src/` and
`gym/card-year/tests/wire.rs`).

**What you build:** the version-2 bodies of the `wire` module: the PAYMENT kind and its codec, the known-answer
record, the new LEDGER and STATEMENT fields and their reserved bytes per rules version, the run parameter
`rules_version`.

**Requirement lines** (`docs/intent/gym/card-year/rules/rules-specs.md`, ids written `NC-GYM-CARD-<id>`):
RULES-WIRE-008, 011, 013, 023, 070, 104, 105, 114 (reworded); RULES-WIRE-124 to 140: as far as the pipeline's
`wire` module carries them. Lines about what running operators or settlement do with a record (the application
checks 129 to 134, the effect of 125) are tested by lanes `ops`, `settle` and `proof-fixtures`; here only their
constants, kinds, layouts and codecs.

**Design behind them:** `docs/intent/gym/card-year/rules/rules-design.md` §3 (records), §3.4 (application
checks), §4 (slots), and the worked examples.

**Particular to this lane:**
- Everyone else builds PAYMENT records and reads the new fields through this module.
- The existing tests the delta touches are listed in `~/projects/card-year-run/briefs/pay/tests-affected.md`
  (`tests/wire.rs:324`, `:857`, the tables behind `:1093`; the macro `check_view!` could not express a 6-byte
  value).
- At `R = 1` every byte and every verdict of today stays.
