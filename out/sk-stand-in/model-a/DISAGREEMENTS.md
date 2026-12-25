# DISAGREEMENTS: stand-in, model A against `stand-in-examples.md`

`python3 score.py <stand-in-examples.md>`: 45 examples, 45 equal, 0 not equal; 697 of 697 single values (outcomes,
fields, egress lists, CRCs, record bytes, accepted and refused parameters). The model was not changed after the examples
were opened (`sha256sum -c frozen-before-examples.sha256`). So there is no mismatch to assign to a misreading, a fork or
an error in an example.

The score is not empty: each rejected reading of `FORKS.md` that has a switch, and A12, breaks at least one example.

| Fork | Rejected reading | Examples it breaks |
|---|---|---|
| A1 | BEYOND_FREE | 1 |
| A2 | NEXT_ONLY_LATE | 3 |
| A3 | NEXT_ROUTED | 1 |
| A4 | GAP_OK | 1 |
| A5 | HOLD_ADVICE | 2 |
| A6 | ADVICE_REPAIRS | 1 |
| A7 | ADVICE_IS_RECORD | 1 |
| A8 | RESET_BY_STAMP | 5 |
| A9 | RESET_AT_START | 1 |
| A10 | LATE_BEFORE_ROUTE | 1 |
| A12 | no `settled_s` for a stand-in hold | 8 |

## What the examples do not settle

1. **VS4 rests on a definition outside the specs (B1).** Five late requests of 10 cents on day 1, the midnight TICK, then a
   sixth late one stamped 23:59:59 of day 1. The step set `standin_count` to 0, so 0 + 1 <= 5 and stand-in approves: six
   approvals with `request_s` on day 1 against a limit of 5. The model shows `response` 5 six times and VS4 violated. Whether
   the stream is well formed is said only in `stand-in-design.md` §7. `STANDIN-076` should name the property it needs
   (every request stands before the TICK that closes the day of its stamp).
2. **`settled_s` of a stand-in hold (A12)** follows from `SETTLE-047` only if "the confirm rule" there includes
   `STANDIN-060`. Eight examples show the intended value; no requirement line of version 4 says it.
3. **Who is bound (B2).** The list of lines that do not bind the oracle names no STANDIN line, so `STANDIN-007`, `-008`,
   `-010` and `-085` to `-087` bind the oracle by the letter, unlike the lines they replace.
4. **A request beyond the log that is repeated (A13)** has no example: n = 16 in time, then n = 16 late. `STANDIN-037`
   declines it, since the first raised `network_next` to 17; `standin_sum` stays 0.

## Not modelled

V18, V20 and V23 are not checked by `invariants.py`; VS4 and VS5 only on request. Lines about manifests, recorded versions
and the checker's own output (`-007`, `-008`, `-010`, `-085` to `-087`) are not tested.
