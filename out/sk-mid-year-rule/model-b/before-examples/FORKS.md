# Model B: forks and gaps in the version 4 text

Written before the examples file was opened. Sources: mid-year-rule-specs.md and rules-specs.md only.
No fork was found that a stream run at one version can reach. All of those below need a crafted table,
a change of version inside a run, or concern what a program reports.

| # | Lines | Two readings | Taken | Input on which they differ |
|---|---|---|---|---|
| K1 | INV-043, Words | "its first accepted LIMIT_SET": accepted as the run applied it, or accepted at R = 4 whatever the run did | As the run applied it | Changed run at a barrier that is not early: LIMIT_SET(2), CHECKPOINT 1, switch 3 to 4, AUTH_DECIDE n=0. The table has request_limit 0 and limit_next 0. The first reading holds; the second requires limit_next 1 and reports V30 |
| K2 | SWITCH-006 | "the first accepted LIMIT_SET": accepted at R = 4 (as Words defines an early barrier), or accepted in that run (a record applied at R = 3 is never accepted) | At R = 4 | LIMIT_SET(2) applied with R = 3, then CHECKPOINT 1, switch to 4, three AUTH_DECIDE. Reading 1: the line does not cover this run. Reading 2: it does, and its claim is false (no request is refused; the throughout run refuses the third) |
| K3 | SWITCH-011 | "a data record (status_flag = 0x01) with category_code 6 stands, accepted or not": any record whose bytes say so, or only one that passes the host checks (as WIRE-157 words "data record") | Any record with status byte 0x01 and category 6 | A LIMIT_SET with a wrong CRC before E: reading 1 refuses, reading 2 runs |
| K4 | STMT-102, STMT-005, STMT-010 | A matching day with cycles_closed = C: no cycle closes, so the count stays; or the count follows the calendar and is reset | Stays (STMT-005 has "below C") | Table with cycles_closed = C, cycle_requests 1, and a TICK closing the cycle day. No stream reaches it |
| K5 | AUTH-062, AUTH-063 | cycle_requests > request_limit has no line: refuse and advance limit_next, or change nothing | Refuse and advance limit_next | Table with limit 1, count 2, limit_next 0; AUTH_DECIDE n=0: limit_next 1 or 0. No stream reaches it |
| K6 | SWITCH-016 | The open hold and the past-due account with a late fee must be one account, or may be two | May be two | A barrier with account 0 holding, account 1 past due: the comparison passes only under reading 2. Report only, not state |

## Gaps

| # | Line | Gap |
|---|---|---|
| G1 | SWITCH-017 | The runs N1 to N5 are defined only in the design file. The line cannot be implemented or checked from the specs text |

## Read as clear, though a reader may stumble

| Point | Why it is clear |
|---|---|
| The limit test also writes bytes 42 to 45 when the request is below the window, beyond 16, or already logged | AUTH-059, and the table's row for AUTH-008, 011, 013 |
| So a redelivery of an approved request that stands after the LIMIT_SET, with limit_next still below it, is counted | AUTH-059 and AUTH-062 name no exception. Intended or not, the text says it |
| A request refused by the limit and beyond the window gets no code, hence 15 at settlement, not 5 | AUTH-066 applies to the credit decision only; SETTLE-014 |
| A count of a closed cycle is zeroed also for an account without a limit | STMT-102 |
| A request counted while beyond the window, sent again after the window close has moved `window_base` past `n - 16` but not past `n` | AUTH-061 names no exception: `n < limit_next`, so it is refused and, if it then reaches the decision, given code 5 although it was counted and never declined. Limit 3; decide n=0; decide n=20 (counted); TICK (window_base 21): n=20 is below the window, no code. With window_base at most 20 the same resend would get code 5 |
