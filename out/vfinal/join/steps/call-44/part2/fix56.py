"""fix56.py CLONE: points 5 and 6 of call 44 (findings 1 to 4 of 19-READER.md). Each text must be there exactly once."""
import sys, pathlib
C = pathlib.Path(sys.argv[1]) / 'docs/intent/gym/card-year'
def rep(f, old, new):
    p = C / f; s = p.read_text()
    assert s.count(old) == 1, (f, s.count(old), old[:70])
    p.write_text(s.replace(old, new))
E = 'engine/engine-specs.md'; W = 'world/world-specs.md'
# point 5
rep(E, "**NC-GYM-CARD-ENGINE-OPS-151** — Where `R` is 9 or higher, `card.edge`", "**NC-GYM-CARD-ENGINE-OPS-151** — Where `R` is 9 to 18, `card.edge`")
rep(E, "**NC-GYM-CARD-ENGINE-OPS-153** — Where `R` is 9 or higher, when", "**NC-GYM-CARD-ENGINE-OPS-153** — Where `R` is 9 to 18, when")
rep(W, "payload bytes 16 and 17 being `part` and `more` for a `CLEARING` and 0 for a `REVERSAL`, and all others 0.",
       "payload bytes 16 and 17 being `part` and `more` for a `CLEARING` and 0 for a `REVERSAL`, and all others 0, bytes 36 and 37 excepted where the rules version is 19 or higher.")
rep(W, "**NC-GYM-CARD-WORLD-667** — When applying mutation kind `reversal_payload_nonzero`,",
       "**NC-GYM-CARD-WORLD-667** — Where the base stream has rules version 18 or lower, when applying mutation kind `reversal_payload_nonzero`,")
# point 6
rep('rules/front-of-path-specs.md', "reserved bytes 36 to 47 (where `R` is 13 or higher 36 to 43, with 44 to 47 the two fields of `LIFE-148`),",
    "reserved bytes 36 to 47 (where `R` is 13 or higher 36 to 43, with 44 to 47 the two fields of `LIFE-148`, and where it is 19 or higher 36 to 39 and 42 to 43, with 40 to 41 the field of `ACQUIRER-020`),")
rep(W, "so zero in their payload bytes `18..64`.", "so zero in their payload bytes `18..64`, bytes 36 and 37 excepted where the rules version is 19 or higher.")
rep('proof/proof-specs.md', "`--rules-version 14`, `--rules-version 15`, `--rules-version 17`, `--rules-version 20` or `--rules-version 21` is given to `card-year generate` or `card-year run` with parameters whose `approvals_per_account` is above 2,047",
    "`--rules-version 14`, `--rules-version 15`, `--rules-version 16`, `--rules-version 17`, `--rules-version 18`, `--rules-version 19`, `--rules-version 20` or `--rules-version 21` is given to `card-year generate` or `card-year run` with parameters whose `approvals_per_account` is above 2,047")
rep('engine/engine-design.md', "- **Kinds.** No record kind is new (`NC-GYM-CARD-ENGINE-RUN-473`), so `RecordKind::all(19)` is `RecordKind::all(18)`. A leg with `acquirer` 0 has the bytes of version 18 (`NC-GYM-CARD-ENGINE-RUN-477`).\n",
    "- **Kinds.** No record kind is new (`NC-GYM-CARD-ENGINE-RUN-473`), so `RecordKind::all(19)` is `RecordKind::all(18)`. A leg with `acquirer` 0 has the bytes of version 18 (`NC-GYM-CARD-ENGINE-RUN-477`).\n"
    "- **Payload.** From version 19 on `reserved_is_zero()` of a `LegPayload` leaves payload bytes 36 and 37 out for an `AUTH_DECIDE`, an `AUTH_RECORD`, a `CLEARING`, a `REVERSAL` and a `REFUND`: they are `acquirer`, which no check refuses for its value but that of a `CLEARING` from the wrong bank (`NC-GYM-CARD-ENGINE-OPS-391`). Every other byte that it looks at for these kinds at version 18 it still looks at, and for every other kind it looks at bytes 36 and 37 as before.\n")
print('ok')
