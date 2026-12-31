# Notes while writing tokens and virtual card numbers (rules version 12)

Branch `cc/v12-text` on `cc/fop-text` at `8834ce61`. Not for the repository.

## Decided, with the reason
- One order: route 4, credential 9, open 3, request limit 5, control 10, funds 2. Late: route 4, token 9, virtual card 7, overtaken and limits 7, else 6. A refused leg is a dead letter before all of them (final version 10, `7d730d73`).
- `op_scratch[1]` = 6: the network refuses the token, in time or late.
- 9 = the number is not good here (never issued, ended, wrong entry mode, a token at the wrong merchant). 10 = the owner's controls (merchant lock, amount left).
- `CREDENTIAL` on an account that is not open takes effect (REVIEW-OF-DRAFT R1, R2).
- `primary_value` 99,999,999 where there is no limit, since `WIRE-073` rejects 0.
- No change of version to or from 12.
- Run settings that need a ninth account digit are refused under the name of `I`.

## Suspends
Last one 30 December 14:14 to 15:12, before anything was run here.
None after that until the end of the work (checked with `journalctl -k`); every run listed in FOR-INSPECTOR.md started after 15:12.

## Found on the way
- T40: my sum by hand of `card_word` was wrong (0x38596f). Both models gave 0x38516f, and the sum done again agrees.
- No example said what an egress record carries. The misreading "the pipeline puts the card in the token's place" showed on streams and broke no example: the one thing T1 is about. T40 states it now.
- The first streams hardly ever used up a virtual card within a window. Streams of the kind `busy` were added, and malformed `CREDENTIAL` records made more frequent.
- The first values of the set `credentialed` (merchants and on-file share of `presented`) had no approval by a card locked to a merchant and no decline for credit by a virtual card. Now 8 merchants, 400 on file, 200 misuse, limits ten times higher for reusable cards.
- `world-design.md` §7.1 said that version 5 has category codes 5, 6 and 10: a slip of the version 10 edit of lists. Mended.
- `WORLD-109` had lost its commas in the same way. Mended.
- I stopped a scan of my own once by name (`pkill -f " v4.py"`) instead of by process id. The pattern would also have hit a script of that name of anybody else; I saw none, and did not look before.

## Settled late
- `unknown_kind` at version 12 draws 13, the lowest code above the highest kind (`WORLD-164`).
- `records_credential` is a manifest line of its own, so the manifest has eleven lines more.
- No example had a virtual card that the network declines near a used-up request limit; T28 has one now.
- `compare` gave 4 violations in 200 streams (4, 116, 148, 180), all in `elsewhere`, the replay by version 10. It sent every numbered request beyond the log to a wrong issuer. A late request by a good token beyond the log is counted by the network, as version 6 says (`stand-in-design.md` §5.3), so it must keep its issuer. The rules and both models were right. The mended check still sees the fault it is for: with a model that lets a refused late number beyond the log use the network's limits, it fails on all 7 of 48 streams where that changes the table.

## Fix round, 31 December
- The laptop was suspended from 21:43 on 30 December to 11:15 on 31 December; all runs of the fix round are after that.
- `onto.py` makes the shared-file edits over the final version 10, for the join.
