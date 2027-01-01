import sys; sys.path.insert(0,'..')
from ed import *; from ed import T,D
X='rules/approval-kinds-examples.md'
txt(X,'| X1 to X5 | refusals, bounds and neighbouring versions |','| X1 to X5 | refusals, bounds and neighbouring versions |\n| J1 to J3 | extensions beside stand-in and beside a virtual card |')
txt(X,'- Every request goes to issuer 1. The two legs of a request have the same time, amount and mark, and a leg without a mark is that of a final request.',
 '- Every request goes to issuer 1. The two legs of a request have the same time, amount and mark, and a leg without a mark is that of a final request.\n- Every request of a run with `R` 10 or higher reads the chip, with `entry_mode` 1, `evidence` 1 and the correct `evidence_value`, has the `answer_ms` 0 and carries no number, unless J1 to J3 say otherwise. Every account has the `rate` 0, `REFUNDS` is 4 and `DISPUTES` is 4, and no record of versions 8 to 12 comes. The fields that those versions add are not stated.')
t=T[D+X].rstrip('\n')+'\n\n'+'''## J1: the network answers an extension for 0

Run: `R = 13`, `STANDIN_TIMER_MS = 2,000`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 15,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, extending number 0, `answer_ms` 9,000 | approved, emitted |
| 20 Jan 12:10 | `ADVICE`: slot 10, 0 | dropped |
| 22 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 9, 15,000 | dropped |

| After the TICK | State |
|---|---|
| 20 Jan 10:00 | AUTH 1: `standin_sum` 0, `standin_count` 1, `open_to_buy` 35,000; APPROVAL 9: `state` 1, `settled_s` 122,400; APPROVAL 10: `state` 0, `response` 6, `legs` 193 |
| 20 Jan 13:00 | APPROVAL 9: `state` 1, `request_amount` 15,000, `first_day` 2, `settled_s` 1,774,800; APPROVAL 10: `state` 6, `legs` 197, `flags` 0, `settled_s` 1,774,800 |
| 22 Jan 13:00 | APPROVAL 9: `state` 2, `posted` 15,000, `flags` 0; LEDGER 3: `confirmed_holds` 0; AUTH 1: `open_to_buy` 35,000 |

The network counts the request and adds nothing. Its approval waits for the advice, as every approval of the network does, and the term of the estimate starts again in the step that takes the advice, second `20 × 86,400 + 13 × 3,600 = 1,774,800`. The advice has the amount of the request, 0 (`LIFE-217`).

## J2: a hold raised by a virtual card gives back what is not used

Run: `R = 20`, the four ceilings and `ENTRY_POINTS` 0.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:10 | `CREDENTIAL`: slot 1, issue of the virtual card, kind 4, `last_month` 3, limit 50,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, estimate, by the virtual card, typed | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 3,000, extending number 0, by the virtual card, typed | approved, emitted |
| 22 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 9, 9,000 | dropped |

| After the TICK | State |
|---|---|
| 1 Jan 10:00 | AUTH 1: `card_left` 40,000; APPROVAL 9: `hold` 10,000 |
| 20 Jan 10:00 | AUTH 1: `card_left` 37,000; APPROVAL 9: `hold` 13,000; APPROVAL 10: `state` 6, `hold` 0 |
| 22 Jan 13:00 | AUTH 1: `card_left` 41,000; APPROVAL 9: `state` 2, `posted` 9,000, `hold` 0 |

Both requests take their amount from the card when they are approved. The join moves 3,000 from the use of the one to that of the other, which changes nothing: `(3,000 − 0) + (10,000 − 13,000) = 0` (`ENTRY-029`). The claim uses 9,000 of 13,000, so 4,000 come back.

## J3: a hold of a virtual card raised without the card

Run: `R = 20`, the four ceilings and `ENTRY_POINTS` 0.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:10 | `CREDENTIAL`: slot 1, issue of the virtual card, kind 4, `last_month` 3, limit 50,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, estimate, by the virtual card, typed | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 3,000, extending number 0 | approved, emitted |
| 22 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 9, 9,000 | dropped |

| After the TICK | State |
|---|---|
| 1 Jan 10:00 | AUTH 1: `card_left` 40,000; APPROVAL 9: `hold` 10,000 |
| 20 Jan 10:00 | AUTH 1: `card_left` 37,000; APPROVAL 9: `hold` 13,000; APPROVAL 10: `state` 6, `hold` 0 |
| 22 Jan 13:00 | AUTH 1: `card_left` 41,000; APPROVAL 9: `state` 2, `posted` 9,000, `hold` 0 |

The second request takes nothing from the card at intake. The hold that it raises is that of a marked approval, so the step that joins it takes the 3,000: `10,000 − 13,000 = −3,000`. The table after each step is that of J2, but for the mark of slot 10.
'''; T[D+X]=t
sub('PROOF-1900','of `approval-kinds-examples.md` but X4 as one stream','of `approval-kinds-examples.md` but X4 as one stream','other than 81 kinds streams','other than 84 kinds streams')
txt('proof/proof-design.md','**81 kinds streams**','**84 kinds streams**'); txt('proof/proof-design.md','X2 runs at rules version 7 and X5 at version 5, all others at version 13.','X2 runs at rules version 7, X5 at version 5, J2 and J3 at version 20, all others at version 13.')
txt('rules/tokens-examples.md','| `R = 13` | refused |','| `R = 25` | refused |'); txt('rules/entry-limits-examples.md','| `R = 13` | refused |','| `R = 25` | refused |')
C='rules/stand-in-complete-examples.md'
txt(C,'**What version 8 adds.**','**What version 13 adds.** An `ADVICE` can have the amount 0 (`LIFE-217`). The one of S42, 1 Jan 09:30, is dropped and not dead-lettered. It names APPROVAL 7, whose bit 2 of `legs` is set already.\n\n**What version 8 adds.**')
txt('rules/stand-in-complete-design.md','a table of its own there: bit 3 of `legs` after a clearing, and two records of S42.','a table of its own there: bit 3 of `legs` after a clearing, and two records of S42. A third record of S42 is accepted from version 13 on.')
save()
