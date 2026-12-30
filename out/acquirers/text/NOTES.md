# Notes while writing: acquirers (rules version 19)

## Who may write what (settled from the code on the base, `c9e66137`)

- `gym/card-year/src/ops/*.rs`: one 64-bit slot mask per operator, the same for every slot kind. `card.edge` none; `card.network` 32..40; `card.issuer` 0..32; `card.limit` 40..48 (engine text of version 5). An operator reads only bytes it owns.
- Settlement (`src/settle/settlement.rs`, a TICK handler over the state table) is bound by no mask and runs while no record is in flight. It may write any byte.
- So APPROVAL 40..42 is written by settlement, in the step that first posts something for the approval. No mask moves.
- Byte 42 has no writer at intake. `card.issuer` could compare (12..16 is its own) and may not write 42. `card.limit` may write 42 and may not read 12..16; it runs before the issuer, so no scratch byte reaches it. Settlement never sees the clearing's merchant, which is stored nowhere. Bytes 40..46 of AUTH are card.limit's, so 40..46 cannot change owner.
- Ways out without an engine change, both outside my allotment: 46..48 could pass to `card.issuer` (free on AUTH), but APPROVAL 46..48 is allotted to kinds of authorization. Settlement writes that field, so it could live at 42..44, and the mark at 46.
- Taken: no mark. Posted, and only the input tells it apart. Byte 42 goes back.

## Names

- VP1 to VP8 are already the invariants of version 7 (parts). Mine use VQ1 on until the allocation names another. HR-P is free on this base (HR-L, HR-M, HR-R in use).

## Sources read as text

- TPR 9 June 2026: 1.2, 2.1, 2.11.2, 2.13, 2.13.1, 2.13.2, 2.18.1, 2.20, 3.15, 3.15.1. Search for another/different/wrong/other/single acquirer: one hit, line 6718, about receipts. Nothing on a claim by the wrong bank.
- Rules 1 Dec 2026: 5.4.1, 5.8.1, 5.13, 8.1 to 8.5. 8.2 net settlement is required of a customer that uses the interchange system for authorization and clearing; two customers may settle directly by bilateral agreement. 8.2.3 daily reconciliation. 5.4.1 speaks of the acquirer "that acquired the Transaction". The Settlement Manual is named there and was not opened.

## Work so far (30 Dec, evening)

- Models `acquirers_a.py`, `acquirers_b.py`, invariants, streams, 38 examples worked by hand and written first. Both models gave all 941 values of the first draft of the examples without one correction (`acquirers_check.py examples`).
- Own scratch: `/tmp/claude-1000/s/932045526554/scratchpad/acq.ByWgTK`.
