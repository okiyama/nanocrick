# stand-in — Worked Examples (rules version 6)

Rules: `stand-in-design.md`. Requirement lines: `stand-in-specs.md`. Every number here follows from those lines and from the lines of `rules-specs.md`, `approval-life-specs.md` and `mid-year-rule-specs.md`. Two models of the rules (`gym/card-year/third-model/stand-in/`) give every value below, and a script raises each number of a result by one and sees that the example then disagrees.

**Common to all examples**, unless one says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `R = 6`, `RUN_TAG = 1`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`.
- Then `C = 1` and `slot_count = 47`: WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6; APPROVAL 7 to 26 for account 0 and 27 to 46 for account 1. Request `n` of account 0 has slot `7 + n`.
- A TICK stands at 1 January 00:00 and at every full hour after it, before any other record of that instant. The TICKs are not listed.
- "request:" stands for two adjacent records, `AUTH_DECIDE` and `AUTH_RECORD`, with the same time, amount and payload. The outcome given is that of the first; the second is dropped.
- Authorizations, clearings and advices carry merchant 77, category 5411 and the account's own issuer (1 for account 0, 2 for account 1). Times are UTC, amounts are cents. `answer_ms` "never" is 4,294,967,295.
- A row marked **state** gives fields as they stand after every record above it and every TICK up to and including its time. It does not list every field that is not 0.
- "dropped" means accepted, with nothing written to egress or to the dead letters.

## The timer

### S01. An answer at the last millisecond

30,000 is above the stand-in limit of 20,000. The issuer answers, so that limit does not matter.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 30,000, `answer_ms` 2,000 | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x1`, `holds_window` 30,000, `window_next` 1, `standin_sum` 0, `network_next` 1, `standin_count` 0; egress so far: request 0 |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 30,000, `answer_ms` 2,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `hold` 30,000, `legs` 1; AUTH 1: `open_to_buy` 70,000, `standin_sum` 0, `network_next` 1 |

### S02. An answer one millisecond late, advised in the same window

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` 2,001 | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0, `window_next` 1, `standin_sum` 15,000, `network_next` 1, `standin_count` 1, `open_to_buy` 100,000; egress so far: request 0 |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 15,000, `answer_ms` 2,001 | dropped |
| 1 Jan 09:45 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 09:45** | **state** | APPROVAL 7: `legs` 5, `state` 0, `response` 0, `hold` 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 15,000, `settled_s` 122,400; LEDGER 3: `confirmed_holds` 15,000, `posted_balance` 0; AUTH 1: `open_to_buy` 85,000, `decision_log` `0x0`, `window_base` 1, `standin_sum` 15,000, `standin_count` 1; WORLD 0: `recon_breaks` 0 |

### S03. An issuer that never answers

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, `answer_ms` never | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `hold` 0, `legs` 1, `settled_s` 0; AUTH 1: `standin_sum` 100, `standin_count` 1, `open_to_buy` 100,000; egress so far: request 0 |

### S04. A timer of 0

Parameters that differ: `STANDIN_TIMER_MS = 0`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, `answer_ms` 1 | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x61`, `holds_window` 100, `standin_sum` 100, `standin_count` 1; egress so far: requests 0, 1 |

### S05. A late request with the wrong issuer number

The network finds no route, so it asks nobody and stands in for nobody. Account 0 belongs to issuer 1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, `answer_ms` never, issuer 2 | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x4`, `standin_sum` 0, `standin_count` 0, `network_next` 1; egress so far: nothing |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 4 |

### S06. The answer time on the record leg is not read

The two legs disagree. The one on `AUTH_DECIDE` counts.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 100, `answer_ms` never | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `hold` 100; AUTH 1: `standin_count` 0 |

## The limits

### S07. One amount on its limit and one a cent above

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 2,001 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,001, `answer_ms` 2,001 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x76`, `standin_sum` 20,000, `standin_count` 1, `window_next` 2, `network_next` 2; egress so far: request 0 |
| **1 Jan 10:00** | **state** | APPROVAL 8: `state` 3, `response` 7, `hold` 0, `settled_s` 122,400 |

### S08. A sum that ends exactly on the limit

The last request is for one cent.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 1, `answer_ms` never | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x7666`, `standin_sum` 50,000, `standin_count` 3; egress so far: requests 0, 1, 2 |

### S09. A declined request uses nothing up

Request 2 would end one cent above the limit. Request 3 fits.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 10,001, `answer_ms` never | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 10,000, `answer_ms` never | **emitted** |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x6766`, `standin_sum` 50,000, `standin_count` 3; egress so far: requests 0, 1, 3 |

### S10. The fifth and the sixth approval

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 1,000, `answer_ms` never | dropped |
| **1 Jan 09:35** | **state** | AUTH 1: `decision_log` `0x766666`, `standin_sum` 5,000, `standin_count` 5; egress so far: requests 0, 1, 2, 3, 4 |

### S11. The limits hold across the windows of a day and end with it

The request at 23:59:59 is the last of 1 January; the one at 00:00:00 stands after the TICK of that instant.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 14:30 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 23:59:59 | request: account 0, request 2, 10,001, `answer_ms` never | dropped |
| **1 Jan 23:59:59** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `decision_log` `0x7`; egress so far: requests 0, 1 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `network_next` 3, `window_next` 3; APPROVAL 9: `response` 7, `state` 3 |
| 2 Jan 00:00 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1, `network_next` 4; egress so far: requests 0, 1, 3 |

### S12. The step at the start of the range closes no day

The day before the range and its first day share one set of limits.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 31 Dec 23:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 00:00** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2; WORLD 0: `days_closed` 0 |
| 1 Jan 09:30 | request: account 0, request 2, 20,000, `answer_ms` never | dropped |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0; WORLD 0: `days_closed` 1 |

### S13. A missing TICK at midnight

The day ends for the limits with the step that closes it, not with the time on a request. The ignored TICK resets nothing.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 22:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 22:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 23:00 | TICK | effective |
| 2 Jan 00:30 | request: account 0, request 2, 20,000, `answer_ms` never | dropped |
| **2 Jan 00:30** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2 |
| 1 Jan 23:00 | TICK | ignored |
| **2 Jan 00:30** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2; WORLD 0: `ticks_ignored` 1 |
| 2 Jan 01:00 | TICK | effective |
| **2 Jan 01:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0; WORLD 0: `days_closed` 1 |
| 2 Jan 01:30 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| **2 Jan 01:30** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1; egress so far: requests 0, 1, 3 |

### S14. A limit of 0

The network never approves. It still answers.

Parameters that differ: `STANDIN_DAY_COUNT = 0`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1, `answer_ms` never | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x7`, `standin_sum` 0, `standin_count` 0, `network_next` 1; egress so far: nothing |

### S15. Each account has limits of its own

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1; AUTH 2: `standin_sum` 20,000, `standin_count` 1, `decision_log` `0x6`; egress so far: requests 0, 0 of account 1 |

## The late answer, repeats and order

### S16. Stand-in has answered, then the same request comes with an answer in time

Whatever the issuer would say now, the first answer stands, and one record reaches egress.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` 0 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0, `standin_sum` 15,000, `standin_count` 1, `network_next` 1; egress so far: request 0 |

### S17. The issuer has answered, then the same request comes late

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` never | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x1`, `holds_window` 15,000, `standin_sum` 0, `standin_count` 0; egress so far: request 0 |
| 1 Jan 10:30 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` never | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `hold` 15,000; AUTH 1: `standin_count` 0; egress so far: request 0 |

### S18. Stand-in declined, then the same request comes in time

A decline is an answer too.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,001, `answer_ms` never | dropped |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 0, 20,001, `answer_ms` 0 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x7`, `holds_window` 0; egress so far: nothing |
| **1 Jan 10:00** | **state** | APPROVAL 7: `response` 7, `state` 3 |

### S19. A late request repeated in its own window and in a later one

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` never | dropped |
| 1 Jan 10:30 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` never | dropped |
| **1 Jan 10:30** | **state** | AUTH 1: `standin_sum` 15,000, `standin_count` 1, `network_next` 1, `window_next` 1, `decision_log` `0x0`; egress so far: request 0 |

### S20. A late request overtaken by a higher number

Request 1 comes first. The network has not seen request 0, but it cannot tell it from a repeat and declines it. The issuer has the log and still answers request 2 after request 3.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 1, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 0, 1,000, `answer_ms` never | dropped |
| 1 Jan 09:32 | request: account 0, request 3, 1,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:33 | request: account 0, request 2, 1,000, `answer_ms` 0 | **emitted** |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x1167`, `standin_sum` 1,000, `standin_count` 1, `holds_window` 2,000, `network_next` 4, `window_next` 4; egress so far: requests 1, 3, 2 |

### S21. The issuer returns in the middle of a burst

Each request has one answer, from whoever answered it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, `answer_ms` 2,001 | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 60,000, `answer_ms` 2,000 | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 5,000, `answer_ms` never | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 60,000, `answer_ms` 0 | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `decision_log` `0x26166`, `holds_window` 60,000, `standin_sum` 15,000, `standin_count` 3, `window_next` 5, `network_next` 5; egress so far: requests 0, 1, 2, 3 |
| 1 Jan 09:50 | `ADVICE` account 0, request 0, 5,000 | dropped |
| 1 Jan 09:50 | `ADVICE` account 0, request 1, 5,000 | dropped |
| 1 Jan 09:50 | `ADVICE` account 0, request 3, 5,000 | dropped |
| **1 Jan 10:00** | **state** | LEDGER 3: `confirmed_holds` 75,000; AUTH 1: `open_to_buy` 25,000; APPROVAL 11: `state` 3, `response` 2; WORLD 0: `recon_breaks` 0 |

### S22. A request beyond the decision log

Sixteen answers in time fill the log. The network cannot see that, so its approval counts against the limits although nothing is logged and nothing reaches egress.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | sixteen requests, 0 to 15: account 0, 100 each, `answer_ms` 0 | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 16, 100, `answer_ms` never | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x1111111111111111`, `holds_window` 1,600, `window_next` 17, `network_next` 17, `standin_sum` 100, `standin_count` 1; egress so far: requests 0 to 15 of account 0 |
| **1 Jan 10:00** | **state** | APPROVAL 23: `response` 15, `state` 3, `hold` 0; AUTH 1: `open_to_buy` 98,400, `standin_sum` 100 |

## The disagreement

### S23. Stand-in approves what the issuer would have refused for lack of credit

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 5,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:30** | **state** | AUTH 1: `open_to_buy` 5,000 |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000, `settled_s` 126,000; LEDGER 3: `confirmed_holds` 20,000; AUTH 1: `open_to_buy` −15,000 |
| 1 Jan 11:30 | request: account 0, request 1, 1, `answer_ms` 0 | dropped |
| **1 Jan 11:30** | **state** | AUTH 1: `decision_log` `0x2`; egress so far: request 0 |

### S24. Before the advice the issuer lends the same money again

The issuer does not know of the 20,000 and approves the whole limit.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 30,000, cycle day 15 | dropped |
| 1 Jan 09:10 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:20 | request: account 0, request 1, 30,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `decision_log` `0x16`, `holds_window` 30,000; egress so far: requests 0, 1 |
| **1 Jan 10:00** | **state** | LEDGER 3: `confirmed_holds` 50,000; AUTH 1: `open_to_buy` −20,000; WORLD 0: `recon_breaks` 0 |

### S25. Stand-in approves for an account that is not open

The day ends for an account that is not open as for any other. The hold stays when the account opens, and counts against its limit.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 15,000; LEDGER 3: `confirmed_holds` 15,000; AUTH 1: `status` 0, `open_to_buy` −15,000; egress so far: request 0 |
| **2 Jan 00:00** | **state** | AUTH 1: `status` 0, `standin_sum` 0, `standin_count` 0, `network_next` 1 |
| 2 Jan 10:30 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| **2 Jan 10:30** | **state** | AUTH 1: `status` 1, `open_to_buy` 35,000 |

### S26. Stand-in declines what the issuer would have approved

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 25,000, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 25,000, `answer_ms` 2,000 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 7; APPROVAL 8: `state` 1, `response` 1, `hold` 25,000; AUTH 1: `open_to_buy` 75,000; egress so far: request 1 |

## The advice

### S27. Lost: the clearing is posted in full and flagged

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `legs` 1; AUTH 1: `open_to_buy` 100,000 |
| 3 Jan 12:30 | `CLEARING` account 0, request 0, 15,000 | dropped |
| **3 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `response` 6, `legs` 3, `flags` 1, `hold` 0, `posted` 15,000, `settled_s` 306,000; LEDGER 3: `posted_balance` 15,000, `confirmed_holds` 0, `cycle_purchases` 15,000, `cycle_purchase_count` 1; AUTH 1: `open_to_buy` 85,000 |

### S28. Repeated in the same and in a later window

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 09:41 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 15,000, `settled_s` 122,400; LEDGER 3: `confirmed_holds` 15,000 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `legs` 5, `hold` 15,000, `settled_s` 122,400; LEDGER 3: `confirmed_holds` 15,000 |

### S29. In the window of the clearing, after it

The step confirms first and posts second, so the approval was known in time.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 12:30 | `CLEARING` account 0, request 0, 15,000 | dropped |
| 1 Jan 12:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `legs` 7, `flags` 0, `hold` 0, `posted` 15,000, `settled_s` 133,200; LEDGER 3: `confirmed_holds` 0, `posted_balance` 15,000 |

### S30. One window after the clearing

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 12:30 | `CLEARING` account 0, request 0, 15,000 | dropped |
| **1 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `flags` 1, `settled_s` 133,200 |
| 1 Jan 13:30 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 14:00** | **state** | APPROVAL 7: `state` 2, `legs` 7, `flags` 1, `hold` 0, `posted` 15,000, `settled_s` 133,200; LEDGER 3: `confirmed_holds` 0, `posted_balance` 15,000 |

### S31. One window before the clearing

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 11:30 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 1, `hold` 15,000, `settled_s` 129,600 |
| 1 Jan 12:30 | `CLEARING` account 0, request 0, 14,000 | dropped |
| **1 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `flags` 0, `hold` 0, `posted` 14,000, `settled_s` 133,200; LEDGER 3: `confirmed_holds` 0, `posted_balance` 14,000; AUTH 1: `open_to_buy` 86,000 |

### S32. Before its own request

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `legs` 4, `response` 0, `hold` 0 |
| 1 Jan 10:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `legs` 5, `response` 6, `hold` 15,000, `settled_s` 126,000 |

### S33. For requests the issuer decided, and for a stand-in decline

An advice confirms a stand-in approval and does nothing else.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 99,999, `answer_ms` 0 | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 20,001, `answer_ms` never | dropped |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 09:41 | `ADVICE` account 0, request 1, 99,999 | dropped |
| 1 Jan 09:42 | `ADVICE` account 0, request 2, 20,001 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `legs` 5, `hold` 15,000; APPROVAL 8: `state` 3, `response` 2, `legs` 5, `hold` 0; APPROVAL 9: `state` 3, `response` 7, `legs` 5, `hold` 0; LEDGER 3: `confirmed_holds` 15,000; egress so far: request 0 |

### S34. For a request that never comes

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `ADVICE` account 0, request 9, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 16: `state` 0, `legs` 4, `response` 0, `hold` 0, `settled_s` 0; LEDGER 3: `confirmed_holds` 0; AUTH 1: `network_next` 0 |

### S35. With another amount than the request

The amount of record is that of the `AUTH_RECORD` leg, here 15,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 99,999,999 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `request_amount` 15,000, `hold` 15,000; LEDGER 3: `confirmed_holds` 15,000 |

### S36. Two advices in reverse order

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `ADVICE` account 0, request 1, 5,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 0, `hold` 0; APPROVAL 8: `state` 1, `hold` 5,000; LEDGER 3: `confirmed_holds` 5,000; AUTH 1: `open_to_buy` 95,000 |
| 1 Jan 11:30 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 1, `hold` 15,000, `settled_s` 129,600; APPROVAL 8: `state` 1, `settled_s` 126,000; LEDGER 3: `confirmed_holds` 20,000; AUTH 1: `open_to_buy` 80,000 |

### S37. A missing record leg

The advice alone makes no hold: the amount of record is not known.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `legs` 4, `hold` 0 |
| 1 Jan 10:30 | `AUTH_RECORD` account 0, request 0, 15,000, `answer_ms` 0 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `legs` 5, `hold` 15,000, `settled_s` 126,000 |

### S38. A clearing above the approved amount, advised and not advised

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 10,000 | dropped |
| 1 Jan 12:30 | `CLEARING` account 0, request 0, 10,001 | dropped |
| 1 Jan 12:31 | `CLEARING` account 0, request 1, 10,001 | dropped |
| **1 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `flags` 2, `posted` 10,001; APPROVAL 8: `state` 2, `flags` 1, `posted` 10,001; LEDGER 3: `posted_balance` 20,002, `cycle_purchase_count` 2 |

### S39. Legs that disagree on the amount of a stand-in approval

The hold is the recorded amount. The comparison behind `recon_breaks` looks at the issuer's own approvals only, so nothing is counted.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 16,000, `answer_ms` 0 | dropped |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 16,000; AUTH 1: `standin_sum` 15,000; WORLD 0: `recon_breaks` 0 |

## Outages, statements and stops

### S40. A silence across a cycle close

Request 0 is cleared on the closing day without an advice and stands on the statement. Request 1 is approved on the same day and leaves no trace on it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 20:30 | `CLEARING` account 0, request 0, 15,000 | dropped |
| **2 Jan 00:00** | **state** | STATEMENT 5: `new_balance` 15,000, `purchases` 15,000, `purchase_count` 1, `minimum_due` 2,500, `closing_day` 21,184, `cut_day` 21,185, `due_day` 21,207, `status` 1; APPROVAL 7: `flags` 1, `state` 2; APPROVAL 8: `state` 0, `response` 6; AUTH 1: `open_to_buy` 85,000, `standin_sum` 0, `standin_count` 0 |
| 5 Jan 09:30 | `ADVICE` account 0, request 1, 20,000 | dropped |
| **5 Jan 10:00** | **state** | APPROVAL 8: `state` 1, `hold` 20,000, `settled_s` 468,000; LEDGER 3: `confirmed_holds` 20,000, `posted_balance` 15,000, `cycle_purchases` 0; AUTH 1: `open_to_buy` 65,000 |

### S41. A stop in the middle of a day

The CHECKPOINT commits counters above 0, a log entry of 6 and an approval without its advice. A run resumed from it ends like one that never stopped: request 2 is declined only if the counters came back.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:40 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:40** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `network_next` 2, `window_next` 2, `window_base` 1, `decision_log` `0x6`; APPROVAL 7: `state` 0, `response` 6, `legs` 1; APPROVAL 8: `state` 0, `response` 0, `legs` 1; egress so far: requests 0, 1 |
| — | the process is killed and resumed from the image | — |
| 1 Jan 10:50 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:51 | `AUTH_DECIDE` account 0, request 1, 20,000, `answer_ms` never | dropped |
| 1 Jan 10:52 | request: account 0, request 2, 10,001, `answer_ms` never | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000; APPROVAL 8: `state` 0, `response` 6; APPROVAL 9: `state` 3, `response` 7; LEDGER 3: `confirmed_holds` 20,000; AUTH 1: `open_to_buy` 80,000, `standin_sum` 40,000, `standin_count` 2; egress so far: requests 0, 1 |

## Records and parameters that are refused

### S42. Malformed advices and answer times

Merchant, category and issuer are 0 in this example. Each row after the first advice changes one thing in a good record.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `ADVICE`, `domain_id` 7, `account_slot` 1, `approval_slot` 7, amount 100 | dropped |
| 1 Jan 09:30 | `domain_id` 1, an AUTH slot | dead letter, reason 11 |
| 1 Jan 09:30 | `account_slot` 2, another account | dead letter, reason 11 |
| 1 Jan 09:30 | `account_slot` 3, a LEDGER slot | dead letter, reason 11 |
| 1 Jan 09:30 | `domain_id` 8, `approval_slot` 7 | dead letter, reason 11 |
| 1 Jan 09:30 | `approval_slot` 6, a STATEMENT slot | dead letter, reason 11 |
| 1 Jan 09:30 | amount 0 | dead letter, reason 11 |
| 1 Jan 09:30 | amount 100,000,000 | dead letter, reason 11 |
| 1 Jan 09:30 | record byte 80 is 1 | dead letter, reason 11 |
| 1 Jan 09:30 | without `CRC_PRESENT` | dead letter, reason 11 |
| 1 Jan 09:30 | stamped `END_NS` | dead letter, reason 11 |
| 1 Jan 09:30 | `domain_id` and `approval_slot` 47, which is `slot_count` | dead letter, reason 8 |
| 1 Jan 09:30 | `category_code` 8 | dead letter, reason 11 |
| 1 Jan 09:30 | an `AUTH_DECIDE` for slot 1, approval slot 7, with record byte 84 = 1 | dead letter, reason 11 |
| 1 Jan 09:30 | a `CLEARING` for slot 7 with record byte 80 = 1 | dead letter, reason 11 |
| **1 Jan 09:30** | **state** | APPROVAL 7: `legs` 4; AUTH 1: `window_next` 0, `network_next` 0; egress so far: nothing |

### S43. The same kinds of record under rules version 5

Parameters that differ: `R = 5`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` 1 | dead letter, reason 11 |
| 1 Jan 09:31 | `ADVICE` account 0, request 0, 15,000 | dead letter, reason 11 |
| 1 Jan 09:32 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` 0 | **emitted** |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x1`, `network_next` 0, `standin_sum` 0, `standin_count` 0; egress so far: request 0 |

### S44. Run parameters

With the other parameters of this file:

| Value | Run |
|---|---|
| `STANDIN_TIMER_MS = 0` | accepted |
| `STANDIN_TIMER_MS = 4,294,967,294` | accepted |
| `STANDIN_TIMER_MS = 4,294,967,295` | refused |
| `STANDIN_MAX_AMOUNT = 0` | accepted |
| `STANDIN_MAX_AMOUNT = 99,999,999` | accepted |
| `STANDIN_MAX_AMOUNT = 100,000,000` | refused |
| `STANDIN_DAY_SUM = 99,999,999` | accepted |
| `STANDIN_DAY_SUM = 100,000,000` | refused |
| `STANDIN_DAY_COUNT = 255` | accepted |
| `STANDIN_DAY_COUNT = 256` | refused |
| `R = 25` | refused |
| `A = 100,000`, `N = 65,535`, whose slot ids do not fit 32 bits | refused |
| `R = 5`, `STANDIN_TIMER_MS = 4,294,967,295`, `STANDIN_DAY_COUNT = 999`, handed over other than by a manifest | accepted; the values are not read |

### S45. Known bytes

`AUTH_DECIDE` of account 0, request 0, 15,000 cents, `answer_ms` 2,001, `sequence_id` 1,008, 1 January 09:30 (`timestamp_ns` 1,830,331,800,000,000,000), merchant 77, category 5411, issuer 1. `record_crc32` is `0x25A5DED4`.

```
f00300000000000000f0191813a56619
01000000020001a0983a000000000000
0000000000000000d4dea52501000000
00000000000000000000000000000000
01000000070000004d00000023150100
d1070000000000000000000000000000
00000000000000000000000000000000   (twice)
```

Stand-in approves it. The egress record differs in record byte 22, `0x02`, and in `record_crc32`, `0xB4791A25`.

`ADVICE` of the same request, `sequence_id` 1,009, 1 January 09:45 (`timestamp_ns` 1,830,332,700,000,000,000). `record_crc32` is `0xEB725BA7`.

```
f103000000000000001848a4e4a56619
07000000070001a0983a000000000000
0000000000000000a75b72eb01000000
00000000000000000000000000000000
01000000070000004d00000023150100
00000000000000000000000000000000
00000000000000000000000000000000   (twice)
```

## The limits' day without a step at midnight

### S46. Two sets of limits in one UTC day

The limits hold between two steps that close a day. The TICK at midnight is missing here, so request 0 uses the counters of 1 January and request 1 those that the step at 01:00 has reset. Two approvals carry times of 2 January, with a limit of one.

Parameters that differ: `STANDIN_DAY_COUNT = 1`.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 23:00 | TICK | effective |
| 2 Jan 00:10 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| 2 Jan 00:11 | request: account 0, request 1, 1,000, `answer_ms` never | dropped |
| 2 Jan 01:00 | TICK | effective |
| **2 Jan 01:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0; WORLD 0: `days_closed` 1 |
| 2 Jan 01:30 | request: account 0, request 2, 1,000, `answer_ms` never | **emitted** |
| 2 Jan 02:00 | TICK | effective |
| **2 Jan 02:00** | **state** | APPROVAL 7: `response` 6, `request_s` 173,400; APPROVAL 8: `response` 7; APPROVAL 9: `response` 6, `request_s` 178,200; AUTH 1: `standin_sum` 1,000, `standin_count` 1; egress so far: requests 0, 2 |

### S47. A request behind the TICK that closed its day

Request 1 is stamped in the last second of 1 January and stands after the TICK of 2 January 00:00. It uses the new counters. Two approvals carry times of 1 January, with a limit of one. Such a stream is not well formed.

Parameters that differ: `STANDIN_DAY_COUNT = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_count` 0, `network_next` 1; APPROVAL 7: `response` 6, `request_s` 120,600 |
| 1 Jan 23:59:59 | request: account 0, request 1, 1,000, `answer_ms` never | **emitted** |
| **2 Jan 01:00** | **state** | AUTH 1: `standin_sum` 1,000, `standin_count` 1; APPROVAL 8: `response` 6, `request_s` 172,799; egress so far: requests 0, 1 |

## More of the timer, the log and the advice

### S48. An answer one millisecond before the timer

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 30,000, `answer_ms` 1,999 | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x1`, `holds_window` 30,000, `standin_sum` 0, `standin_count` 0 |

### S49. Beyond the log: repeats, an advice and a clearing

The sixteen entries are taken. Request 16 is approved by stand-in and nobody is told; its repeat is below `network_next` and counts nothing. Request 17 comes in time first, which raises `network_next`, so its late copy is declined and counts nothing either. The step gives both the response 15. The advice does not change that, and the clearing is posted as one without an approval.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | sixteen requests, 0 to 15: account 0, 100 each, `answer_ms` 0 | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 16, 100, `answer_ms` never | dropped |
| 1 Jan 09:32 | request: account 0, request 16, 100, `answer_ms` never | dropped |
| 1 Jan 09:33 | request: account 0, request 17, 100, `answer_ms` 0 | dropped |
| 1 Jan 09:34 | request: account 0, request 17, 100, `answer_ms` never | dropped |
| 1 Jan 09:40 | `ADVICE` account 0, request 16, 100 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `standin_sum` 100, `standin_count` 1, `network_next` 18, `window_next` 18, `holds_window` 1,600; egress so far: requests 0 to 15 of account 0 |
| **1 Jan 10:00** | **state** | APPROVAL 23: `response` 15, `state` 3, `legs` 5, `hold` 0, `settled_s` 122,400; APPROVAL 24: `response` 15, `state` 3; LEDGER 3: `confirmed_holds` 1,600 |
| 1 Jan 10:30 | `CLEARING` account 0, request 16, 100 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 23: `state` 3, `flags` 1, `posted` 100, `legs` 7; LEDGER 3: `posted_balance` 100, `confirmed_holds` 1,600; AUTH 1: `open_to_buy` 98,300 |

### S50. The last entry of the log

Request 15 comes first, with entry 15. The requests it passed can no longer be decided after the step.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 15, 100, `answer_ms` never | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x6000000000000000`, `window_next` 16, `network_next` 16, `standin_count` 1; egress so far: request 15 |
| **1 Jan 10:00** | **state** | APPROVAL 22: `response` 6, `state` 0; APPROVAL 7: `response` 15, `state` 0, `settled_s` 0; AUTH 1: `window_base` 16, `decision_log` `0x0` |

### S51. A decision between the advice and the step

The advice sets a bit of the approval. The issuer's decision reads the account, which the hold reaches at the step.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 30,000, cycle day 15 | dropped |
| 1 Jan 09:10 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:20 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:30 | request: account 0, request 1, 30,000, `answer_ms` 0 | **emitted** |
| **1 Jan 10:00** | **state** | LEDGER 3: `confirmed_holds` 50,000; AUTH 1: `open_to_buy` −20,000 |
| 1 Jan 10:30 | request: account 0, request 2, 1, `answer_ms` 0 | dropped |
| **1 Jan 10:30** | **state** | AUTH 1: `decision_log` `0x2`; egress so far: requests 0, 1 |

### S52. An advised approval that is cleared without its record leg

It stays `PENDING` through the confirm rule, so the clearing is posted as one without an approval, although the advice is there.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 09:50 | `CLEARING` account 0, request 0, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 2, `response` 6, `legs` 6, `flags` 1, `hold` 0, `posted` 15,000; LEDGER 3: `confirmed_holds` 0, `posted_balance` 15,000 |

## The request limit

### S53. The request is counted and the network's answer stands

The limit is two. Requests 0 and 1 use it up, whoever answers. The issuer refuses request 2; the network, which does not know the limit, approves request 3.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 2 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 1,000, `answer_ms` never | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `request_limit` 2, `cycle_requests` 2, `limit_next` 2, `decision_log` `0x61`, `standin_count` 1 |
| 1 Jan 09:32 | request: account 0, request 2, 1,000, `answer_ms` 0 | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 1,000, `answer_ms` never | **emitted** |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x6561`, `cycle_requests` 2, `limit_next` 4, `network_next` 4, `standin_sum` 2,000, `standin_count` 2, `holds_window` 1,000; egress so far: requests 0, 1, 3 |
| 1 Jan 09:40 | `ADVICE` account 0, request 3, 1,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1; APPROVAL 8: `state` 0, `response` 6; APPROVAL 9: `state` 3, `response` 5; APPROVAL 10: `state` 1, `response` 6, `hold` 1,000; LEDGER 3: `confirmed_holds` 2,000; AUTH 1: `open_to_buy` 98,000, `cycle_requests` 2 |

### S54. A request that the network declines uses one up as well

The limit is one. The network declines request 0 for its amount; the issuer has nothing left for request 1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 1 request | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 25,000, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 1,000, `answer_ms` 0 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x57`, `cycle_requests` 1, `limit_next` 2, `standin_count` 0; egress so far: nothing |

### S55. A late request with the wrong issuer number at a limit that is used up

No route comes first, and the request still raises `limit_next`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 1 request | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 1,000, `answer_ms` never, issuer 2 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x41`, `cycle_requests` 1, `limit_next` 2, `network_next` 2, `standin_count` 0; egress so far: request 0 |

### S56. The repeat of a stand-in approval from before the limit

The limit of one arrives after request 0. The repeat of request 0 is the first request the limit sees, so it is counted there; the counters of stand-in and `network_next` stay as they are.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `LIMIT_SET` account 0, 1 request | dropped |
| 1 Jan 09:32 | `AUTH_DECIDE` account 0, request 0, 1,000, `answer_ms` never | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x6`, `cycle_requests` 1, `limit_next` 1, `standin_sum` 1,000, `standin_count` 1, `network_next` 1, `window_next` 1 |
| 1 Jan 09:33 | request: account 0, request 1, 1,000, `answer_ms` 0 | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x56`, `limit_next` 2; egress so far: request 0 |

### S57. Beyond the log and under a limit

Request 16 finds no free entry. Both parties count it: the issuer against the request limit, the network against its own.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 18 requests | dropped |
| 1 Jan 09:30 | sixteen requests, 0 to 15: account 0, 100 each, `answer_ms` 0 | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 16, 100, `answer_ms` never | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `cycle_requests` 17, `limit_next` 17, `network_next` 17, `standin_sum` 100, `standin_count` 1; egress so far: requests 0 to 15 of account 0 |

### S58. An account that is not open, over a limit of the network

The issuer would have given 3 to both. The network does not know that the account is not open, and gives 7 to the late one because of its amount.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 09:30 | request: account 0, request 0, 25,000, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 25,000, `answer_ms` 2,000 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x37`, `status` 0, `standin_count` 0, `network_next` 2 |

## The end of an approval

### S59. An approval that is never advised waits past the day on which its hold would have ended

Both requests come at 09:30 for 5,000. The hold of request 1 is confirmed at 1 January 10:00 and its two days end on 3 January 10:00, so the first step that closes a day after that ends it. Request 0 has no hold that could end. Its clearing is one without an approval; the clearing of request 1 comes after the end.

Parameters that differ: `HOLD_DAYS = 2`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30 | request: account 0, request 1, 5,000, `answer_ms` 0 | **emitted** |
| **3 Jan 23:00** | **state** | APPROVAL 7: `state` 0, `settled_s` 0; APPROVAL 8: `state` 1, `hold` 5,000, `settled_s` 122,400; AUTH 1: `open_to_buy` 95,000 |
| **4 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `legs` 1, `flags` 0, `settled_s` 0; APPROVAL 8: `state` 4, `hold` 0, `flags` 0, `settled_s` 345,600; AUTH 1: `open_to_buy` 100,000 |
| 10 Jan 12:30 | `CLEARING` account 0, request 0, 5,000 | dropped |
| 10 Jan 12:31 | `CLEARING` account 0, request 1, 5,000 | dropped |
| **10 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `flags` 1, `posted` 5,000, `settled_s` 910,800; APPROVAL 8: `state` 4, `flags` 4, `posted` 5,000, `settled_s` 910,800; LEDGER 3: `posted_balance` 10,000, `confirmed_holds` 0 |

### S60. An advice after the day on which the hold would have ended

The term begins with the hold, not with the request. The advice of 6 January makes a hold with two whole days of its own.

Parameters that differ: `HOLD_DAYS = 2`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, `answer_ms` never | **emitted** |
| 6 Jan 09:30 | `ADVICE` account 0, request 0, 5,000 | dropped |
| **6 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 5,000, `settled_s` 554,400; AUTH 1: `open_to_buy` 95,000 |
| **8 Jan 23:00** | **state** | APPROVAL 7: `state` 1, `hold` 5,000 |
| **9 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `response` 6, `legs` 5, `hold` 0, `flags` 0, `settled_s` 777,600; LEDGER 3: `confirmed_holds` 0; AUTH 1: `open_to_buy` 100,000 |
| 9 Jan 09:30 | `ADVICE` account 0, request 0, 5,000 | dropped |
| **9 Jan 10:00** | **state** | APPROVAL 7: `state` 4, `hold` 0, `settled_s` 777,600 |

### S61. An advised hold that has ended, cleared for more

Parameters that differ: `HOLD_DAYS = 2`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 10,000 | dropped |
| **4 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `response` 6, `hold` 0 |
| 5 Jan 12:30 | `CLEARING` account 0, request 0, 10,001 | dropped |
| **5 Jan 13:00** | **state** | APPROVAL 7: `state` 4, `flags` 6, `legs` 7, `posted` 10,001, `settled_s` 478,800; AUTH 1: `open_to_buy` 89,999 |

## Late fees and payments out of turn

### S62. A late fee on a purchase the issuer was never told of

The clearing without an advice is a purchase like any other: it is on the statement, has a minimum payment, and costs a late fee when nothing is paid by 24 January, the due day. Request 1 is approved and never advised or cleared; it is on no statement. There are two statements for each account here, so the APPROVAL slots of account 0 begin at 9.

Parameters that differ: `DAYS = 60`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 20:30 | `CLEARING` account 0, request 0, 15,000 | dropped |
| **2 Jan 00:00** | **state** | STATEMENT 5: `new_balance` 15,000, `minimum_due` 2,500, `due_day` 21,207; APPROVAL 9: `state` 2, `flags` 1; APPROVAL 10: `state` 0 |
| **24 Jan 23:00** | **state** | LEDGER 3: `past_due` 0, `cycle_late_fee` 0, `posted_balance` 15,000 |
| **25 Jan 00:00** | **state** | LEDGER 3: `past_due` 1, `cycle_late_fee` 2,500, `posted_balance` 17,500; AUTH 1: `open_to_buy` 82,500 |
| **2 Feb 00:00** | **state** | STATEMENT 6: `previous_balance` 15,000, `purchases` 0, `late_fee` 2,500, `new_balance` 17,500, `minimum_due` 2,675, `flags` 1; APPROVAL 10: `state` 0, `response` 6, `flags` 0; AUTH 1: `open_to_buy` 82,500 |

### S63. A payment out of turn beside a stand-in approval

Payment 1 overtakes payment 0. The LEDGER notes in `payments_owed` that number 0 is owed; bytes 32 to 38 of the AUTH slot hold the counters of stand-in and do not take part. The advice comes after the clearing has been posted.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `CLEARING` account 0, request 0, 15,000 | dropped |
| 1 Jan 09:50 | `PAYMENT` account 0, number 1, 4,000 | dropped |
| **1 Jan 09:50** | **state** | LEDGER 3: `payments_window` 4,000, `payments_owed` 1, `payment_next` 2; AUTH 1: `standin_sum` 15,000, `standin_count` 1, `network_next` 1 |
| **1 Jan 10:00** | **state** | LEDGER 3: `posted_balance` 11,000, `payments_window` 0, `payments_owed` 1; AUTH 1: `open_to_buy` 89,000 |
| 1 Jan 10:20 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 10:30 | `PAYMENT` account 0, number 0, 3,000 | dropped |
| **1 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 8,000, `cycle_payments` 7,000, `payments_owed` 0, `payment_next` 2, `confirmed_holds` 0; APPROVAL 7: `state` 2, `flags` 1, `legs` 7; AUTH 1: `open_to_buy` 92,000, `standin_sum` 15,000, `standin_count` 1 |

### S64. A stop with both parties' books open

The CHECKPOINT stands inside a day and inside a window. The image holds what the network has given today, an approval the issuer does not know of, a request limit in use and a payment that is owed. After the resumption request 1 needs `standin_sum`, request 2 the request limit and payment 0 the mark in the LEDGER.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 2 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:20 | `PAYMENT` account 0, number 1, 4,000 | dropped |
| 1 Jan 10:40 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:40** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1, `network_next` 1, `request_limit` 2, `cycle_requests` 1, `limit_next` 1, `decision_log` `0x0`; LEDGER 3: `payments_window` 4,000, `payments_owed` 1; APPROVAL 7: `state` 0, `response` 6, `legs` 1 |
| — | the process is killed and resumed from the image | — |
| 1 Jan 10:45 | `PAYMENT` account 0, number 0, 3,000 | dropped |
| 1 Jan 10:50 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:51 | request: account 0, request 1, 30,001, `answer_ms` never | dropped |
| 1 Jan 10:52 | request: account 0, request 2, 100, `answer_ms` 0 | dropped |
| **1 Jan 11:00** | **state** | LEDGER 3: `posted_balance` −7,000, `payments_owed` 0, `confirmed_holds` 20,000; AUTH 1: `open_to_buy` 87,000, `cycle_requests` 2, `limit_next` 3, `standin_sum` 20,000, `standin_count` 1, `network_next` 3; APPROVAL 7: `state` 1, `hold` 20,000; APPROVAL 8: `response` 7; APPROVAL 9: `response` 5; egress so far: request 0 |

## Numbers above 255

### S65. A request number that needs two bytes

Request 298 leaves 298 numbers out and is beyond the log. Its repeat is below `network_next` and counts nothing.

Parameters that differ: `N = 300`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 298, 100, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 298, 100, `answer_ms` never | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `network_next` 299, `window_next` 299, `standin_sum` 100, `standin_count` 1, `decision_log` `0x0`; egress so far: nothing |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 299; APPROVAL 305: `response` 15, `state` 3 |
| 1 Jan 10:30 | request: account 0, request 299, 100, `answer_ms` never | **emitted** |
| **1 Jan 10:30** | **state** | AUTH 1: `network_next` 300, `standin_count` 2, `decision_log` `0x6` |

## The manifest

### S66. Lines of a version 6 manifest

With the default values, the thirteen lines that version 5 does not have, each group directly after the line named first:

```
request_limit_spread_days = 14
standin_timer_ms = 2000
standin_max_amount = 20000
standin_day_sum = 50000
standin_day_count = 5
answer_usual_max_ms = 1000
answer_slow_permille = 10
answer_slow_max_ms = 10000
outage_permille = 100
outage_max_s = 14400
advice_delay_max_s = 3600

records_limit_set = 0
records_advice = 0

limits_beyond_range = 0
advices = 0
advices_beyond_range = 0
```

The blank lines stand for the lines between; a manifest has none. The counts are those of a stream with no limit and no advice.

| Manifest | Reader |
|---|---|
| `rules_version = 6`, the lines of version 5 and these thirteen | accepted |
| the same with `standin_day_count = 0` | accepted |
| the same with `standin_day_count = 256` | refused, exit code 65 |
| the same with `standin_timer_ms = 4294967295` | refused, exit code 65 |
| the same with `outage_max_s = 86401` | refused, exit code 65 |
| the same without `standin_timer_ms` | refused, exit code 65 |
| the same without `records_advice` | refused, exit code 65 |
| the same with `advices` before `limits_beyond_range` | refused, exit code 65 |
| `rules_version = 6` and the lines of version 5 only | refused, exit code 65 |
| `rules_version = 5`, the lines of version 5 and `advices = 0` at its place | refused, exit code 65 |
| `rules_version = 5` and the lines of version 5 | accepted |

## More of the reset, the hold and the clearing

### S67. The count of the request limit outlives the reset

The limit is two for a cycle that ends on 15 January. The step at midnight ends the network's counters and not the issuer's count, so the third request finds the limit used up. The window has moved on by one, and requests 1 and 2 have the first two entries of the log.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 2 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| **1 Jan 23:00** | **state** | AUTH 1: `standin_sum` 1,000, `standin_count` 1, `cycle_requests` 1, `limit_next` 1 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `request_limit` 2, `cycle_requests` 1, `limit_next` 1 |
| 2 Jan 09:30 | request: account 0, request 1, 1,000, `answer_ms` 0 | **emitted** |
| 2 Jan 09:31 | request: account 0, request 2, 1,000, `answer_ms` 0 | dropped |
| **2 Jan 09:31** | **state** | AUTH 1: `window_base` 1, `decision_log` `0x51`, `cycle_requests` 2, `limit_next` 3; egress so far: requests 0, 1 |

### S68. The reset reaches every account

With three accounts the slots are AUTH 1 to 3, LEDGER 4 to 6, STATEMENT 7 to 9 and APPROVAL from 10 on.

Parameters that differ: `A = 3`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 2, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 2, request 0, 10,000, `answer_ms` never | **emitted** |
| **1 Jan 23:00** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1; AUTH 2: `standin_sum` 15,000, `standin_count` 1; AUTH 3: `standin_sum` 10,000, `standin_count` 1 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `network_next` 1; AUTH 2: `standin_sum` 0, `standin_count` 0, `network_next` 1; AUTH 3: `standin_sum` 0, `standin_count` 0, `network_next` 1 |

### S69. Advice and smaller clearing in one window

The clearing of request 0 is 3,000 below what was approved. The advice of 15,000 leaves the clearing's amount and time alone, also on request 1, which has no clearing. The step at 10:00 confirms both holds with the amount of the request and releases the whole hold of request 0 when it posts, so 9,000 stay held.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 9,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `CLEARING` account 0, request 0, 12,000 | dropped |
| 1 Jan 09:50 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 09:51 | `ADVICE` account 0, request 1, 9,000 | dropped |
| **1 Jan 09:51** | **state** | APPROVAL 7: `legs` 7, `state` 0, `clearing_amount` 12,000, `clearing_s` 121,200; APPROVAL 8: `legs` 5, `state` 0, `clearing_amount` 0, `clearing_s` 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 2, `flags` 0, `hold` 0, `posted` 12,000; APPROVAL 8: `state` 1, `flags` 0, `hold` 9,000, `posted` 0, `clearing_amount` 0; LEDGER 3: `confirmed_holds` 9,000, `posted_balance` 12,000; AUTH 1: `open_to_buy` 79,000 |

### S70. Declined by the network at a request limit that is used up

The limit is one. Request 1 comes too late from an issuer that would have refused it for the limit, code 5. The network does not know the limit. It declines for the amount, and the code is its own.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 1 request | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 25,000, `answer_ms` never | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x71`, `cycle_requests` 1, `limit_next` 2, `standin_sum` 0, `standin_count` 0; egress so far: request 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `response` 1, `state` 1; APPROVAL 8: `response` 7, `state` 3, `hold` 0 |

### S71. A clearing without an advice in the last window of a day

The step at midnight closes a day, ends the counters and posts the clearing, all in one step.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` never | **emitted** |
| 1 Jan 23:30 | `CLEARING` account 0, request 0, 15,000 | dropped |
| **1 Jan 23:30** | **state** | APPROVAL 7: `state` 0, `legs` 3, `posted` 0; AUTH 1: `standin_sum` 15,000, `open_to_buy` 100,000 |
| **2 Jan 00:00** | **state** | APPROVAL 7: `state` 2, `flags` 1, `posted` 15,000, `settled_s` 172,800; LEDGER 3: `posted_balance` 15,000, `confirmed_holds` 0; AUTH 1: `standin_sum` 0, `open_to_buy` 85,000 |

### S72. A clearing that carries the answer time of its request

A clearing repeats its request up to the issuer number and is zero after it. One with the whole payload of a late request has a byte that must be zero, and so has such an advice. Both are dead letters and change nothing. The clearing that follows without the answer time is posted.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, `answer_ms` 2,001 | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000, `answer_ms` 2,001 | **dead letter, reason 11** |
| 1 Jan 09:45 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 12:30 | `CLEARING` account 0, request 0, 15,000, `answer_ms` 2,001 | **dead letter, reason 11** |
| **1 Jan 13:00** | **state** | APPROVAL 7: `legs` 5, `state` 1, `hold` 15,000, `clearing_amount` 0; LEDGER 3: `posted_balance` 0, `confirmed_holds` 15,000 |
| 1 Jan 13:30 | `CLEARING` account 0, request 0, 15,000 | dropped |
| **1 Jan 14:00** | **state** | APPROVAL 7: `legs` 7, `state` 2, `flags` 0, `hold` 0, `posted` 15,000; LEDGER 3: `posted_balance` 15,000, `confirmed_holds` 0; AUTH 1: `open_to_buy` 85,000 |
