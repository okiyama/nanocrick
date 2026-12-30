# front of the path — Worked Examples (rules version 10)

Rules: `front-of-path-design.md`. Requirement lines: `front-of-path-specs.md`. Every number here follows from those lines and from the lines of `rules-specs.md`, `approval-life-specs.md`, `mid-year-rule-specs.md` and `stand-in-specs.md`. Two models of the rules (`gym/card-year/third-model/front-of-path/`) give every value below, and a script raises each number of a result by one and sees that the example then disagrees.

**Common to all examples**, unless one says otherwise:

- The parameters are those of `stand-in-examples.md` with `R = 10`: `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `RUN_TAG = 1`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`.
- Slots are WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6; APPROVAL 7 to 26 for account 0 and 27 to 46 for account 1. Request `n` of account 0 has slot `7 + n`, and of account 1 slot `27 + n`.
- TICKs, "request:", "dropped" and rows marked **state** are used as in `stand-in-examples.md`. `answer_ms` is 0 where none is given, and "never" is 4,294,967,295.
- Authorizations, clearings and advices carry merchant 77, category 5411 and the account's own issuer (1 for account 0, 2 for account 1).

**Presentations** are named like this:

| Words | `entry_mode` | `evidence` | Value |
|---|---|---|---|
| chip, contactless | 1, 2 | 1 | correct |
| swipe, keyed, on file | 3, 4, 5 | 0 | none |
| online | 6 | 0 | none |
| online without a result | 6 | 2 | none |
| online confirmed | 6 | 5 | correct |
| … with a wrong value | the same | the same | the lowest bit of the first byte is changed |
| … with a wrong last byte, last bit | the same | the same | the lowest, the highest bit of the last byte is changed |
| … with the value for something | the same | the same | the value that the record would have with that one field changed |
| … without a value | the same | bit 0 clear | none |
| no presentation | 0 | 0 | none |

## Who refuses

### F01. A forged request, and an issuer that answers in time

Credit alone would have approved request 0. Request 1 is for the whole of the credit, so it is approved only if nothing of request 0 is held.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, chip with a wrong value | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100,000, chip | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x18`, `holds_window` 100,000, `window_next` 2, `network_next` 2; egress so far: request 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 8, `hold` 0, `presentation` 97, `request_amount` 5,000, `settled_s` 122,400, `flags` 0; APPROVAL 8: `state` 1, `response` 1, `hold` 100,000, `presentation` 33; LEDGER 3: `confirmed_holds` 100,000; AUTH 1: `open_to_buy` 0; WORLD 0: `recon_breaks` 0 |

### F02. A forged request, and a late issuer

The network would have approved request 0 by its limits. It refuses it, and counts nothing. Request 1 is the same purchase with the right value.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, chip with a wrong value, `answer_ms` never | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x8`, `standin_sum` 0, `standin_count` 0, `network_next` 1, `window_next` 1, `holds_window` 0; egress so far: nothing |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, chip, `answer_ms` never | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x68`, `standin_sum` 5,000, `standin_count` 1, `network_next` 2; egress so far: request 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 8, `presentation` 97, `hold` 0; APPROVAL 8: `state` 0, `response` 6, `presentation` 33, `hold` 0; AUTH 1: `open_to_buy` 100,000 |

### F03. A forged request when the network's limits are used up

Requests 0 to 2 take the 50,000 cents of a day. Requests 3 and 4 are both declined, and the codes say why: the presentation comes before the limits.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, chip, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, chip, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 10,000, chip, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 100, chip with a wrong value, `answer_ms` never | dropped |
| 1 Jan 09:34 | request: account 0, request 4, 100, chip, `answer_ms` never | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `decision_log` `0x78666`, `standin_sum` 50,000, `standin_count` 3, `network_next` 5; egress so far: requests 0 to 2 of account 0 |
| **1 Jan 10:00** | **state** | APPROVAL 10: `state` 3, `response` 8, `presentation` 97; APPROVAL 11: `state` 3, `response` 7, `presentation` 33 |

### F04. Forged requests use nothing of the network's limits

Three forged requests of 20,000 come first. If the network had counted them, or approved them and been overruled later, requests 3 to 5 would be declined.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, chip with a wrong value, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, contactless with a wrong value, `answer_ms` never | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 20,000, online confirmed with a wrong value, `answer_ms` never | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 20,000, chip, `answer_ms` never | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 20,000, contactless, `answer_ms` never | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 10,000, online confirmed, `answer_ms` never | **emitted** |
| **1 Jan 09:35** | **state** | AUTH 1: `decision_log` `0x666888`, `standin_sum` 50,000, `standin_count` 3; egress so far: requests 3 to 5 of account 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `presentation` 97; APPROVAL 8: `presentation` 98; APPROVAL 9: `presentation` 118; APPROVAL 10: `presentation` 33; APPROVAL 11: `presentation` 34; APPROVAL 12: `presentation` 54 |

### F05. A request without proof

A swipe proves nothing and is approved on credit alone, by the issuer and by the network. The approval says that it was only claimed. Request 2 is a chip that sends no value, and is refused.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, swipe | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, swipe, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 5,000, chip without a value | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x861`, `holds_window` 5,000, `standin_sum` 5,000; egress so far: requests 0, 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `hold` 5,000, `presentation` 67; APPROVAL 8: `state` 0, `response` 6, `presentation` 67; APPROVAL 9: `state` 3, `response` 8, `presentation` 97; AUTH 1: `open_to_buy` 95,000 |

### F06. The eight honest presentations

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100, swipe | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 100, keyed | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 100, on file | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 100, online | **emitted** |
| 1 Jan 09:36 | request: account 0, request 6, 100, online without a result | **emitted** |
| 1 Jan 09:37 | request: account 0, request 7, 100, online confirmed | **emitted** |
| **1 Jan 09:37** | **state** | AUTH 1: `decision_log` `0x11111111`, `holds_window` 800; egress so far: requests 0 to 7 of account 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `presentation` 33; APPROVAL 8: `presentation` 34; APPROVAL 9: `presentation` 67; APPROVAL 10: `presentation` 68; APPROVAL 11: `presentation` 69; APPROVAL 12: `presentation` 70; APPROVAL 13: `presentation` 78; APPROVAL 14: `presentation` 54, `state` 1, `mcc` 5,411 |

## The evidence value

### F07. Each covered field

Every request is for 100 cents at merchant 77, by chip, and its value belongs to a request that differs in the one field named. Request 6 has its own.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip with the value for 101 cents | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, chip with the value for merchant 78 | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, chip with the value for account slot 2 | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, chip with the value for approval slot 11 | dropped |
| 1 Jan 09:34 | request: account 0, request 4, 100, chip with the value for contactless | dropped |
| 1 Jan 09:35 | request: account 0, request 5, 100, chip with the value for the online label | dropped |
| 1 Jan 09:36 | request: account 0, request 6, 100, chip | **emitted** |
| **1 Jan 09:36** | **state** | AUTH 1: `decision_log` `0x1888888`, `holds_window` 100; egress so far: request 6 |

### F08. Fields that are not covered

Each value was computed for category 5411 and issuer 1 at another time. The category that arrives is recorded. A wrong issuer number leaves the request without a route.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip, category 5999 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, chip, issuer 2 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x41`; egress so far: request 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `mcc` 5,999, `presentation` 33, `state` 1; APPROVAL 8: `response` 4, `presentation` 33, `state` 3 |

### F09. The value of another request

Request 1 is equal to request 0 in amount, merchant and presentation, and carries its value. The request number differs, so the value is wrong. The whole of request 0 sent again is a repeat, in the same window and in the next.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, chip with the value for approval slot 7 | dropped |
| 1 Jan 09:32 | request: account 0, request 0, 100, chip | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x81`, `holds_window` 100, `window_next` 2; egress so far: request 0 |
| 1 Jan 10:01 | request: account 0, request 0, 100, chip | dropped |
| **1 Jan 10:01** | **state** | AUTH 1: `decision_log` `0x0`, `window_base` 2, `window_next` 2, `open_to_buy` 99,900; egress so far: request 0 |

### F10. One bit

The values differ from the right one in the lowest bit of the first byte, in the lowest bit of the last byte, and in the highest bit of the last byte.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless with a wrong value | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless with a wrong last byte | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, contactless with a wrong last bit | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x888`; egress so far: nothing |

### F11. The step down to a claim

Someone without the key tries a chip and is refused. Then the same purchase comes as a swipe and is believed. Nothing in the table tells it from an honest swipe.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, chip with a wrong value | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, swipe | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 8, `presentation` 97; APPROVAL 8: `state` 1, `response` 1, `presentation` 67, `hold` 5,000; AUTH 1: `open_to_buy` 95,000 |

### F12. An online checkout

The authentication succeeded, and the value covers that too: request 1 carries the value of a checkout whose authentication had no result. Request 2 claims success and brings no value.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, online confirmed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, online confirmed with the value for authentication 1 | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, online confirmed without a value | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x881`; egress so far: request 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `presentation` 54; APPROVAL 8: `presentation` 118; APPROVAL 9: `presentation` 118 |

## Every combination

### F13. The 36 combinations

Each cell is one `AUTH_RECORD`, and a value that is present is correct. With a value that is wrong, every "proven" becomes "refused" and nothing else changes.

| `entry_mode` | not tried, no value | not tried, value | no result, no value | no result, value | succeeded, no value | succeeded, value |
|---|---|---|---|---|---|---|
| `evidence` | 0 | 1 | 2 | 3 | 4 | 5 |
| 1 chip | refused | **proven** | refused | refused | refused | refused |
| 2 contactless | refused | **proven** | refused | refused | refused | refused |
| 3 swipe | claimed | refused | refused | refused | refused | refused |
| 4 keyed | claimed | refused | refused | refused | refused | refused |
| 5 on file | claimed | refused | refused | refused | refused | refused |
| 6 online | claimed | refused | claimed | refused | refused | **proven** |

`presentation` is the mode, plus 8 for "no result" or 16 for "succeeded", plus 32 for proven, 64 for claimed or 96 for refused:

| `entry_mode` | `evidence` 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| 1 | 97 | 33 | 105 | 105 | 113 | 113 |
| 2 | 98 | 34 | 106 | 106 | 114 | 114 |
| 3 | 67 | 99 | 107 | 107 | 115 | 115 |
| 4 | 68 | 100 | 108 | 108 | 116 | 116 |
| 5 | 69 | 101 | 109 | 109 | 117 | 117 |
| 6 | 70 | 102 | 78 | 110 | 118 | 54 |


### F14. Malformed legs

Each row changes the bytes named in a good `AUTH_DECIDE` of request 0 for 100 cents, presented as a swipe, and gives the record a new CRC. The same rows on the `AUTH_RECORD` have the same outcome.

| Record bytes | Outcome |
|---|---|
| none | emitted |
| 84 is 0 | dead letter, reason 11 |
| 84 is 7 | dead letter, reason 11 |
| 84 is 255 | dead letter, reason 11 |
| 85 is 6 | dead letter, reason 11 |
| 85 is 8 | dead letter, reason 11 |
| 85 is 128 | dead letter, reason 11 |
| 86 is 1 | dead letter, reason 11 |
| 87 is 1 | dead letter, reason 11 |
| 88 is 1 | dead letter, reason 11 |
| 95 is 128 | dead letter, reason 11 |
| 96 is 1 | dead letter, reason 11 |
| 127 is 1 | dead letter, reason 11 |
| 85 is 1 | dropped, code 8 |
| 85 is 1, 88 is 1 | dropped, code 8 |
| 85 is 2 | dropped, code 8 |

The last three are well formed and contradict themselves: a swipe has no value and no online authentication.


## The two legs

### F15. Legs that differ

The leg of the decision decides, and the leg of the record is stored. Neither sees the other. In a well-formed stream the two agree, and an approved request never reads "refused".

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100, chip | **emitted** |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 100, chip with a wrong value | dropped |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 1, 100, chip with a wrong value | dropped |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 1, 100, chip | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `presentation` 97, `hold` 100; APPROVAL 8: `state` 3, `response` 8, `presentation` 33, `hold` 0; egress so far: request 0 |

### F16. A record leg without its decision, and a second record leg

The first `AUTH_RECORD` is stored whether or not anybody has answered. The second changes nothing.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 100, contactless | dropped |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 0, 100, swipe | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `legs` 1, `state` 0, `response` 0, `presentation` 34; APPROVAL 8: `legs` 0, `presentation` 0; AUTH 1: `window_next` 0 |
| 1 Jan 10:05 | `AUTH_DECIDE` account 0, request 0, 100, contactless | **emitted** |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `presentation` 34, `hold` 100 |

## The order of the tests

### F17. Route, open account, presentation

Account 1 is not open, and its issuer is 2. In time the issuer says first that there is no account. Late, the network cannot know that. A request without a route is asked of nobody.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 09:30 | request: account 1, request 0, 100, chip with a wrong value | dropped |
| 1 Jan 09:31 | request: account 1, request 1, 100, chip with a wrong value, `answer_ms` never | dropped |
| 1 Jan 09:32 | request: account 1, request 2, 100, chip with a wrong value, issuer 1 | dropped |
| 1 Jan 09:33 | request: account 1, request 3, 100, chip with a wrong value, `answer_ms` never, issuer 1 | dropped |
| 1 Jan 09:34 | request: account 1, request 4, 100, chip | dropped |
| **1 Jan 09:34** | **state** | AUTH 2: `decision_log` `0x34483`, `standin_count` 0, `network_next` 5; egress so far: nothing |
| **1 Jan 10:00** | **state** | APPROVAL 27: `state` 3, `response` 3, `presentation` 97; APPROVAL 28: `state` 3, `response` 8, `presentation` 97; APPROVAL 29: `response` 4, `presentation` 97; APPROVAL 31: `response` 3, `presentation` 33 |

### F18. Presentation, request limit, funds

The limit is one request. Request 1 is refused by three tests: its value is wrong, the limit is used up, and 100,001 is above the credit. The presentation comes first. Request 2 fails the last two.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 1 request | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100,001, chip with a wrong value | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100,001, chip | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x581`, `cycle_requests` 1, `limit_next` 3; egress so far: request 0 |

### F19. A forged request is counted by the request limit

Two forged requests, one in time and one late, use up a limit of two. The cardholder is declined.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 2 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip with a wrong value | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, chip with a wrong value, `answer_ms` never | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x88`, `cycle_requests` 2, `limit_next` 2 |
| 1 Jan 09:32 | request: account 0, request 2, 100, chip | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x588`, `cycle_requests` 2, `limit_next` 3; egress so far: nothing |

### F20. Claimed requests above the credit use the limit up as well

Nothing is won by leaving forged requests out of the count: someone who says "keyed" and asks for too much has the same effect, and version 5 has it without any presentation.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 2 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100,001, keyed | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100,001, keyed | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, chip | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x522`, `cycle_requests` 2, `limit_next` 3; egress so far: nothing |

### F21. Overtaken and forged

Request 5 comes first. Requests 3 and 4 are late and overtaken. The network looks at the presentation before the number.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 5, 100, chip, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 3, 100, chip with a wrong value, `answer_ms` never | dropped |
| 1 Jan 09:32 | request: account 0, request 4, 100, chip, `answer_ms` never | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x678000`, `standin_sum` 100, `standin_count` 1, `network_next` 6; egress so far: request 5 |

### F22. The genuine message with a number that was refused

The number is taken. The right value comes too late, in the window of the refusal and after it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip with a wrong value | dropped |
| 1 Jan 09:31 | request: account 0, request 0, 100, chip | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x8`, `holds_window` 0; egress so far: nothing |
| 1 Jan 10:30 | request: account 0, request 0, 100, chip | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 3, `response` 8, `presentation` 97; AUTH 1: `open_to_buy` 100,000; egress so far: nothing |

### F23. Beyond the log

Requests 16 and 17 find no free entry. The network has counted request 17, which it would have approved, and nothing of request 16.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | sixteen requests, 0 to 15: account 0, 100 each, chip, `answer_ms` 0 | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 16, 100, chip with a wrong value, `answer_ms` never | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `network_next` 17, `window_next` 17 |
| 1 Jan 09:32 | request: account 0, request 17, 100, chip, `answer_ms` never | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `standin_sum` 100, `standin_count` 1, `network_next` 18, `window_next` 18; egress so far: requests 0 to 15 of account 0 |
| **1 Jan 10:00** | **state** | APPROVAL 23: `state` 3, `response` 15, `presentation` 97; APPROVAL 24: `state` 3, `response` 15, `presentation` 33; AUTH 1: `open_to_buy` 98,400 |

## After the answer

### F24. An advice for a refused request

No well-formed stream has one. Its bit is set, and no hold follows.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip with a wrong value, `answer_ms` never | dropped |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 100 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `legs` 5, `state` 3, `response` 8, `hold` 0, `presentation` 97; LEDGER 3: `confirmed_holds` 0; AUTH 1: `open_to_buy` 100,000 |

### F25. A clearing for a refused request

No well-formed stream has one either. It is posted in full and flagged, as for every decline.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, chip with a wrong value | dropped |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 5,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `legs` 3, `state` 3, `response` 8, `flags` 1, `posted` 5,000, `presentation` 97; LEDGER 3: `posted_balance` 5,000, `cycle_purchases` 5,000, `cycle_purchase_count` 1; AUTH 1: `open_to_buy` 95,000 |

### F26. A hold that ends

The hold is placed at 10:00 on 1 January. The step at midnight after 2 January is the first that closes a day at least one day later. `presentation` stays.

Parameters that differ: `HOLD_DAYS = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, contactless | **emitted** |
| **2 Jan 23:00** | **state** | APPROVAL 7: `state` 1, `hold` 5,000, `presentation` 34; AUTH 1: `open_to_buy` 95,000 |
| **3 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `hold` 0, `presentation` 34, `response` 1; AUTH 1: `open_to_buy` 100,000 |

### F27. A stop between the legs of a refused request

The image holds the refusal and no record leg. The run that goes on from it refuses the genuine message with the same number, and stores the presentation that comes.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 5,000, chip with a wrong value | dropped |
| 1 Jan 09:30 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x8`, `window_next` 1, `network_next` 1; APPROVAL 7: `legs` 0, `presentation` 0; egress so far: nothing |
| — | the process is killed and resumed from the image | — |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 5,000, chip with a wrong value | dropped |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 0, 5,000, chip | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `legs` 1, `state` 3, `response` 8, `presentation` 97; AUTH 1: `open_to_buy` 100,000; egress so far: nothing |

## Versions, parameters and bytes

### F28. A leg that says nothing

In a stream of an earlier version record bytes 84 to 95 are zero. Version 10 takes no such leg.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100, no presentation | dead letter, reason 11 |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 100, no presentation | dead letter, reason 11 |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x0`, `window_next` 0, `network_next` 0; APPROVAL 7: `legs` 0; egress so far: nothing |

### F29. A presentation in a version 6 run

There it is the other way round.

Parameters that differ: `R = 6`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100, chip | dead letter, reason 11 |
| 1 Jan 09:31 | request: account 0, request 1, 100, no presentation | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `legs` 0; APPROVAL 8: `state` 1, `response` 1, `hold` 100, `legs` 1; AUTH 1: `open_to_buy` 99,900 |

### F30. Known bytes

`EVIDENCE_KEY` is `6e616e6f637269636b2063617264207965617220 65766964656e6365206b6579`, the ASCII bytes of "nanocrick card year evidence key".

**A chip.** `AUTH_DECIDE` of account 0, request 0, 15,000 cents, `answer_ms` 0, chip, `sequence_id` 1,008, 1 January 09:30 (`timestamp_ns` 1,830,331,800,000,000,000), merchant 77, category 5411, issuer 1. `record_crc32` is `0x1079BB34`.

```
f00300000000000000f0191813a56619
01000000020001a0983a000000000000
000000000000000034bb791001000000
00000000000000000000000000000000
01000000070000004d00000023150100
0000000001010000395cc5d8acf99a8f
00000000000000000000000000000000   (twice)
```

Its message, 40 bytes, and the whole HMAC-SHA-256, of which the first eight bytes are the value:

```
43415244000000000101000001000000070000004d000000983a0000000000000000000000000000
395cc5d8acf99a8f8384b9d5831694d85075e69c2ef10e821701ef3893ab83a5
```

**A confirmed online checkout.** `AUTH_DECIDE` of account 1, request 3, 4,250 cents, `answer_ms` 4,294,967,295, `sequence_id` 1,010, 1 January 09:45 (`timestamp_ns` 1,830,332,700,000,000,000), merchant 901, category 5942, issuer 2. `record_crc32` is `0xFA6784E8`.

```
f203000000000000001848a4e4a56619
02000000020001a09a10000000000000
0000000000000000e88467fa01000000
00000000000000000000000000000000
020000001e0000008503000036170200
ffffffff06050000cd1a9eaafc021e36
00000000000000000000000000000000   (twice)
```

```
4f4e4c494e45000006050000020000001e000000850300009a100000000000000000000000000000
cd1a9eaafc021e3658b178718e1acaa0a0d816a57adfbcabe9e251d1b45647bb
```


### F31. Run parameters

With the other parameters of this file:

| Value | Run |
|---|---|
| `R = 10` | accepted |
| `R = 0` | refused |
| `R = 11` | refused |
| `STANDIN_TIMER_MS = 4,294,967,295` | refused |
| `STANDIN_DAY_COUNT = 256` | refused |
| `HOLD_DAYS = 0` | refused |

