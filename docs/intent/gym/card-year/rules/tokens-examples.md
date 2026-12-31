# tokens — Worked Examples (rules version 12)

Rules: `tokens-design.md`. Requirement lines: `tokens-specs.md`. Every number here follows from those lines and from the lines of the versions before. Two models of the rules (`gym/card-year/third-model/tokens/`) give every value below, and a script raises each number of a result by one and sees that the example then disagrees.

**Common to all examples**, unless one says otherwise:

- The parameters are those of `front-of-path-examples.md` with `R = 12`: `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `RUN_TAG = 1`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`.
- Slots, TICKs, "request:", "dropped", presentations and rows marked **state** are used as in `front-of-path-examples.md`. Where `DAYS` is 60 or more there are two or three STATEMENT slots for each account, and the example names its slots.
- Authorizations and clearings carry merchant 77, category 5411 and the account's own issuer, where nothing else is said.
- "first token", "second token" and "virtual card" on a request mean that both legs carry that number of the account in `secondary_value`. Without one of these words they carry 0. A value is made for the record as it is, its number included.
- "refused" as the outcome of a request means that each of its two legs is a dead letter with reason 11 and operator index 0. It then has no code, no log entry and no approval.
- A `CREDENTIAL` says *issue* or *end*, the number, and for an issue the kind, the merchant, the limit of a virtual card in cents, and the last good month. Month 0 is January 2028.
- `token_1`, `token_2` and `card_word` are given in hexadecimal. The digits are read from the right: the last two hold kind, state and month, and those from the fourth on hold the merchant. `0x69` is a device wallet token, active, good through month 3; `0x71` is the same, ended.

## Tokens

### T01. A token in its wallet

The number is good for a contactless presentation. The issuer answers request 0, the network requests 1 and 2, and the third is above what the network may lend.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, contactless, first token | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, contactless, first token, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 20,001, contactless, first token, `answer_ms` never | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `token_1` `0x69`, `token_2` `0x0`, `decision_log` `0x761`, `holds_window` 5,000, `standin_sum` 5,000, `standin_count` 1; egress so far: requests 0, 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `presentation` 34, `hold` 5,000; APPROVAL 8: `state` 0, `response` 6; AUTH 1: `open_to_buy` 95,000, `token_1` `0x69` |

### T02. The wrong way to present it

The first token belongs to a wallet, the second to the file of merchant 77. Merchant 1,048,653 is 77 + 2^20, and no token can be bound to it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue second token, merchant's file, merchant 77, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip, first token | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, online confirmed, first token | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, on file, first token | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, on file, second token | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 100, contactless, second token | dropped |
| 1 Jan 09:35 | request: account 0, request 5, 100, on file, second token, merchant 78 | dropped |
| 1 Jan 09:36 | request: account 0, request 6, 100, on file, second token, merchant 1,048,653 | dropped |
| 1 Jan 09:37 | request: account 0, request 7, 100, on file, merchant 78 | **emitted** |
| **1 Jan 09:37** | **state** | AUTH 1: `token_2` `0x4d06a`, `decision_log` `0x19991999`, `holds_window` 200; egress so far: request 3, request 7 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 9, `presentation` 33, `hold` 0; APPROVAL 10: `state` 1, `response` 1, `presentation` 69 |

### T03. A token for online checkouts

It is good whatever came of the authentication, and only there.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue second token, online checkout, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, online, second token | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, online without a result, second token | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100, online confirmed, second token, merchant 78 | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 100, on file, second token | dropped |
| 1 Jan 09:34 | request: account 0, request 4, 100, keyed, second token | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `token_2` `0x6b`, `decision_log` `0x99111`; egress so far: requests 0 to 2 of account 0 |

### T04. Before the issue and after the end

Position in the stream decides. Request 0 comes too early, and its number is spent.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dropped |
| 1 Jan 09:31 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:32 | request: account 0, request 0, 100, contactless, first token | dropped |
| 1 Jan 09:33 | request: account 0, request 1, 100, contactless, first token | **emitted** |
| 1 Jan 09:34 | `CREDENTIAL` account 0, end first token | dropped |
| 1 Jan 09:35 | request: account 0, request 2, 100, contactless, first token | dropped |
| 1 Jan 09:36 | request: account 0, request 3, 100, contactless | **emitted** |
| **1 Jan 09:36** | **state** | AUTH 1: `token_1` `0x71`, `decision_log` `0x1919`, `window_next` 4, `network_next` 4; egress so far: request 1, request 3 |

### T05. Ended before it was issued

The end takes the place for good. An issue that comes later finds it taken.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, end first token | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, end virtual card | dropped |
| 31 Dec 23:12 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:13 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, online, virtual card | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `token_1` `0x10`, `card_word` `0x10`, `card_left` 0, `decision_log` `0x99`; egress so far: nothing |

### T06. Issued and ended more than once

The second issue names another kind and month and changes nothing. After the end no issue revives the number, and a second end changes nothing.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue first token, online checkout, last month 5 | dropped |
| 31 Dec 23:12 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 31 Dec 23:13 | `CREDENTIAL` account 0, issue virtual card, reusable, 50,000, last month 5 | dropped |
| **31 Dec 23:14** | **state** | AUTH 1: `token_1` `0x69`, `card_word` `0x6c`, `card_left` 10,000 |
| 1 Jan 09:30 | request: account 0, request 0, 4,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:32 | `CREDENTIAL` account 0, end virtual card | dropped |
| 1 Jan 09:33 | `CREDENTIAL` account 0, end virtual card | dropped |
| 1 Jan 09:34 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `card_word` `0x74`, `card_left` 6,000, `token_1` `0x69` |

### T07. Bad tokens use nothing of the network's limits

The second token was never issued. Three late requests with it come first. If the network had counted them, requests 3 to 5 would be declined.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, contactless, second token, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, contactless, second token, `answer_ms` never | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 20,000, chip, first token, `answer_ms` never | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x999`, `standin_sum` 0, `standin_count` 0, `network_next` 3 |
| 1 Jan 09:33 | request: account 0, request 3, 20,000, contactless, first token, `answer_ms` never | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 20,000, contactless, first token, `answer_ms` never | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 10,000, contactless, first token, `answer_ms` never | **emitted** |
| **1 Jan 09:35** | **state** | AUTH 1: `decision_log` `0x666999`, `standin_sum` 50,000, `standin_count` 3; egress so far: requests 3 to 5 of account 0 |

## The keyed value of a token

### T08. The value covers the number

Both tokens are in wallets. Every request but the last carries a value that was made for a request with one thing different, and none of them arrives. The third is the first token's place taken by the value of the second.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue second token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless with the value for the card itself, first token | refused |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless with the value for the first token | refused |
| 1 Jan 09:32 | request: account 0, request 2, 100, contactless with the value for the second token, first token | refused |
| 1 Jan 09:33 | request: account 0, request 3, 100, contactless with the value for 101 cents, first token | refused |
| 1 Jan 09:34 | request: account 0, request 4, 100, contactless with the value for merchant 78, first token | refused |
| 1 Jan 09:35 | request: account 0, request 5, 100, contactless with the value for approval slot 13, first token | refused |
| 1 Jan 09:36 | request: account 0, request 6, 100, contactless, first token | **emitted** |
| **1 Jan 09:36** | **state** | AUTH 1: `decision_log` `0x1000000`, `holds_window` 100; egress so far: request 6 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `legs` 0, `presentation` 0, `response` 15; APPROVAL 13: `presentation` 34, `response` 1 |

### T09. A bad token and a bad value

A wrong value ends a request at the door, whether its number is good or not, in time or late. Only the last two requests arrive. The network refuses their number, whether the issuer is late or not.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless with a wrong value, first token, `answer_ms` never | refused |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless with a wrong value, second token, `answer_ms` never | refused |
| 1 Jan 09:32 | request: account 0, request 2, 100, contactless with a wrong value, first token | refused |
| 1 Jan 09:33 | request: account 0, request 3, 100, contactless with a wrong value, second token | refused |
| 1 Jan 09:34 | request: account 0, request 4, 100, contactless, second token, `answer_ms` never | dropped |
| 1 Jan 09:35 | request: account 0, request 5, 100, contactless, second token | dropped |
| **1 Jan 09:35** | **state** | AUTH 1: `decision_log` `0x990000`, `network_next` 6, `standin_sum` 0; egress so far: nothing |

## The money of a virtual card

### T10. Up to the last cent

One cent above is refused and uses nothing. After the last cent the number stays active and refuses everything.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,001, online, virtual card | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 10,000, `card_word` `0x6c`, `holds_window` 0 |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, online, virtual card | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 1, online, virtual card | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `card_left` 0, `card_word` `0x6c`, `decision_log` `0xa1a`, `holds_window` 10,000; egress so far: request 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 10, `hold` 0; APPROVAL 8: `state` 1, `response` 1, `hold` 10,000; APPROVAL 9: `state` 3, `response` 10 |

### T11. Two requests in one step

The amount falls when a request is approved, and not at the step.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 6,000, online, virtual card | **emitted** |
| 1 Jan 09:30 | request: account 0, request 1, 6,000, online, virtual card | dropped |
| 1 Jan 09:30 | request: account 0, request 2, 4,000, online, virtual card | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 0, `decision_log` `0x1a1`, `holds_window` 10,000; egress so far: request 0, request 2 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 0, `open_to_buy` 90,000 |

### T12. Single use

The first approval ends the number. What was left of its limit is not spent and cannot be.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, online, virtual card | **emitted** |
| 1 Jan 09:30 | request: account 0, request 1, 100, online, virtual card | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `card_word` `0x75`, `card_left` 9,900, `decision_log` `0x91`; egress so far: request 0 |

### T13. A decline for credit uses nothing up

The credit limit is 1,000. The single-use card outlives a decline.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, online, virtual card | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `card_word` `0x6d`, `card_left` 10,000, `decision_log` `0x2` |
| 1 Jan 09:31 | request: account 0, request 1, 500, online, virtual card | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `card_word` `0x75`, `card_left` 9,500, `decision_log` `0x12`; egress so far: request 1 |

### T14. A forged request and a request limit use nothing up

One request is allowed. The forged one never arrives and is not counted. After request 1 the limit answers, before anybody asks for the merchant or the amount.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:05 | `LIMIT_SET` account 0, 1 request | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, online confirmed with a wrong value, virtual card | refused |
| 1 Jan 09:31 | request: account 0, request 1, 100, chip | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100, online confirmed, virtual card | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 10,001, online confirmed, virtual card | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `card_word` `0x6d`, `card_left` 10,000, `decision_log` `0x5510`, `cycle_requests` 1; egress so far: request 1 |

### T15. Locked to a merchant

All 32 bits of the merchant are compared. The refusals use nothing up.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, merchant 77, 10,000, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 1, issue virtual card, single use, merchant 77, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, online, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, online, virtual card, merchant 78 | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, online, virtual card, merchant 1,048,653 | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, on file, virtual card | **emitted** |
| 1 Jan 09:34 | request: account 1, request 0, 100, online, virtual card, merchant 78 | dropped |
| 1 Jan 09:35 | request: account 1, request 1, 100, online, virtual card | **emitted** |
| 1 Jan 09:36 | request: account 1, request 2, 100, online, virtual card | dropped |
| **1 Jan 09:36** | **state** | AUTH 1: `card_word` `0x4d06e`, `card_left` 9,800, `decision_log` `0x1aa1`; AUTH 2: `card_word` `0x4d077`, `card_left` 9,900, `decision_log` `0x91a` |

### T16. A repeat

The same request comes three times, once in a later window. It is paid once.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 4,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 0, request 0, 4,000, online, virtual card | dropped |
| 1 Jan 10:01 | request: account 0, request 0, 4,000, online, virtual card | dropped |
| **1 Jan 10:01** | **state** | AUTH 1: `card_left` 6,000, `window_base` 1, `decision_log` `0x0`; egress so far: request 0 |

### T17. A request that is overtaken

Within a window the order of arrival decides, not the number. After the step, request 2 is too old to be answered and uses nothing.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 1, 6,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 0, request 0, 6,000, online, virtual card | dropped |
| 1 Jan 09:32 | request: account 0, request 3, 1,000, online, virtual card | **emitted** |
| **1 Jan 09:32** | **state** | AUTH 1: `card_left` 3,000, `decision_log` `0x101a`; egress so far: request 1, request 3 |
| 1 Jan 10:01 | request: account 0, request 2, 1,000, online, virtual card | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 3,000; APPROVAL 9: `state` 3, `response` 15 |

### T18. Beyond the log

Nobody answers a seventeenth request of a window. It uses nothing of the virtual card, and a bad token uses nothing of the network's limits.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | sixteen requests, 0 to 15: account 0, 100 each, chip, `answer_ms` 0 | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 16, 100, online, virtual card | dropped |
| 1 Jan 09:32 | request: account 0, request 17, 100, contactless, first token, `answer_ms` never | dropped |
| 1 Jan 09:33 | request: account 0, request 18, 100, online, virtual card, `answer_ms` never | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `card_word` `0x6d`, `card_left` 10,000, `standin_sum` 0, `standin_count` 0, `network_next` 19, `window_next` 19; egress so far: requests 0 to 15 of account 0 |
| **1 Jan 10:00** | **state** | APPROVAL 23: `state` 3, `response` 15; APPROVAL 24: `state` 3, `response` 15 |

### T19. Kills around an approval

The first kill loses the approval of request 1 together with the 4,000 it used up. The restore cuts the egress file back to the image, and the run makes both again, once. The second comes after the commit, and the used-up card stays used up.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 6,000, online, virtual card | **emitted** |
| 1 Jan 09:30 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 09:31 | request: account 0, request 1, 4,000, online, virtual card | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `card_left` 0; egress so far: requests 0, 1 |
| — | the process is killed and resumed from the image | — |
| **1 Jan 09:31** | **state** | AUTH 1: `card_left` 4,000, `decision_log` `0x1` |
| 1 Jan 09:31 | request: account 0, request 1, 4,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | CHECKPOINT, `sequence_id` 2 | commits |
| — | the process is killed and resumed from the image | — |
| 1 Jan 09:32 | request: account 0, request 2, 1, online, virtual card | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `card_left` 0, `decision_log` `0xa11` |

### T20. Kills between issue, use and second use

The image after the issue holds a number nobody has used. The one after the use holds a single-use card that is ended.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:29 | CHECKPOINT, `sequence_id` 1 | commits |
| — | the process is killed and resumed from the image | — |
| 1 Jan 09:30 | request: account 0, request 0, 100, online, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless, first token | **emitted** |
| 1 Jan 09:31 | `CREDENTIAL` account 0, end first token | dropped |
| 1 Jan 09:31 | CHECKPOINT, `sequence_id` 2 | commits |
| — | the process is killed and resumed from the image | — |
| 1 Jan 09:32 | request: account 0, request 2, 100, online, virtual card | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, contactless, first token | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `card_word` `0x75`, `card_left` 9,900, `token_1` `0x71`, `decision_log` `0x9911`; egress so far: requests 0, 1 |

## What was approved is gone

### T21. A lower charge

6,000 were approved and 1,000 are charged. The account has the rest of its credit back, the virtual card has not.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 6,000, online, virtual card | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 1,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 2, `posted` 1,000, `hold` 0, `flags` 0; AUTH 1: `open_to_buy` 99,000, `card_left` 4,000 |
| 1 Jan 11:30 | request: account 0, request 1, 5,000, online, virtual card | dropped |
| **1 Jan 11:30** | **state** | AUTH 1: `decision_log` `0xa`, `card_left` 4,000 |

### T22. A hold that ends without a charge

The account has all its credit back on 3 January. The single-use card stays ended, and its limit stays lower.

Parameters that differ: `HOLD_DAYS = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 6,000, online, virtual card | **emitted** |
| **3 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `hold` 0; AUTH 1: `open_to_buy` 100,000, `card_word` `0x75`, `card_left` 4,000 |
| 3 Jan 09:30 | request: account 0, request 1, 100, online, virtual card | dropped |
| **3 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x9` |

### T23. A charge above the limit of the card

A clearing carries no number and is posted in full, as in every version. The limit of a virtual card binds what is approved and not what is charged.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, online, virtual card | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 25,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 2, `posted` 25,000, `flags` 2; AUTH 1: `open_to_buy` 75,000, `card_left` 0 |

### T24. The number ends between approval and clearing

The clearing names the approval. What has become of the number is of no matter to it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, contactless, first token | **emitted** |
| 1 Jan 10:10 | `CREDENTIAL` account 0, end first token | dropped |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 5,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 2, `posted` 5,000, `flags` 0; AUTH 1: `token_1` `0x71`, `open_to_buy` 95,000; LEDGER 3: `posted_balance` 5,000 |

## Who refuses

### T25. A virtual card and a late issuer

The network cannot see what the card may still do, and declines it. Request 2 comes after the end, and the network does not know that either. Request 4 is forged and never arrives. Request 6 is above the network's own limit: its code is the same as that of request 0.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, online, virtual card, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, online, virtual card | **emitted** |
| 1 Jan 09:32 | `CREDENTIAL` account 0, end virtual card | dropped |
| 1 Jan 09:33 | request: account 0, request 2, 100, online, virtual card, `answer_ms` never | dropped |
| 1 Jan 09:34 | request: account 0, request 3, 100, online, virtual card | dropped |
| 1 Jan 09:35 | request: account 0, request 4, 100, online confirmed with a wrong value, virtual card, `answer_ms` never | refused |
| 1 Jan 09:36 | request: account 0, request 5, 100, chip, virtual card, `answer_ms` never | dropped |
| 1 Jan 09:37 | request: account 0, request 6, 20,001, chip, `answer_ms` never | dropped |
| **1 Jan 09:37** | **state** | AUTH 1: `decision_log` `0x7709717`, `standin_sum` 0, `standin_count` 0, `network_next` 7, `card_left` 9,900; egress so far: request 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 7; APPROVAL 13: `state` 3, `response` 7 |

### T26. How a virtual card can be presented

There is no plastic and no wallet behind it, so nothing can read it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, chip, virtual card | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless, virtual card | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, swipe, virtual card | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, keyed, virtual card | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 100, on file, virtual card | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 100, online, virtual card | **emitted** |
| **1 Jan 09:35** | **state** | AUTH 1: `decision_log` `0x111999`, `card_left` 9,700; egress so far: requests 3 to 5 of account 0 |

### T27. An account that is not open

Its numbers can be issued, and wait for the opening like a request limit. In time the issuer says that there is no account. Late, the network cannot know that.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 1, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 1, request 0, 100, contactless, first token | dropped |
| 1 Jan 09:31 | request: account 1, request 1, 100, contactless, first token, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 1, request 2, 100, online, virtual card | dropped |
| 1 Jan 09:33 | request: account 1, request 3, 100, contactless, second token | dropped |
| 1 Jan 09:34 | request: account 1, request 4, 100, chip, virtual card | dropped |
| 1 Jan 09:35 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:36 | request: account 1, request 5, 100, online, virtual card | **emitted** |
| **1 Jan 09:36** | **state** | AUTH 2: `status` 1, `token_1` `0x69`, `card_word` `0x6c`, `card_left` 9,900, `decision_log` `0x199363`, `standin_sum` 100; egress so far: request 1 of account 1, request 5 of account 1 |

### T28. Refused numbers and the request limit

A request by a token that has ended, two with a number that was never issued, and one by a virtual card that the network declines because the issuer is late, use up a limit of four.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:05 | `LIMIT_SET` account 0, 4 requests | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, end first token | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, online, virtual card | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, contactless, second token, `answer_ms` never | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, online, virtual card, `answer_ms` never | dropped |
| 1 Jan 09:34 | request: account 0, request 4, 100, chip | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `token_1` `0x71`, `token_2` `0x0`, `decision_log` `0x57999`, `cycle_requests` 4, `limit_next` 5; egress so far: nothing |

### T29. Every pair of reasons

Each cell is one request to which the reason of its row and that of its column both apply, and the code it gets. On the diagonal there is one reason alone. The credit limit is 100,000.

- *route*: another issuer than the account's.
- *token*: the first token, never issued. *card number*: the virtual card, ended.
- *not open*: the account is not open.
- *presentation*: the value is wrong, and the mode is one that the number is good for. The request is a dead letter then, whatever else applies to it, and gets no code: *dead*.
- *request limit*: a limit of 1 that is used up.
- *control*: a virtual card with 50 cents left.
- *funds*: the amount is 100,001. Otherwise it is 100.
- *virtual*: a virtual card in order. *overtaken*: the network has seen a higher request number. *network limit*: the amount is 20,001.

In time:

| | route | token | card number | not open | presentation | request limit | control | funds |
|---|---|---|---|---|---|---|---|---|
| route | 4 | 4 | 4 | 4 | dead | 4 | 4 | 4 |
| token | 4 | 9 | — | 9 | dead | 9 | — | 9 |
| card number | 4 | — | 9 | 9 | dead | 9 | 9 | 9 |
| not open | 4 | 9 | 9 | 3 | dead | 3 | 3 | 3 |
| presentation | dead | dead | dead | dead | dead | dead | dead | dead |
| request limit | 4 | 9 | 9 | 3 | dead | 5 | 5 | 5 |
| control | 4 | — | 9 | 3 | dead | 5 | 10 | 10 |
| funds | 4 | 9 | 9 | 3 | dead | 5 | 10 | 2 |

Late, with an issuer that never answers:

| | route | token | presentation | virtual | overtaken | network limit | card number | not open | request limit | control |
|---|---|---|---|---|---|---|---|---|---|---|
| route | 4 | 4 | dead | 4 | 4 | 4 | 4 | 4 | 4 | 4 |
| token | 4 | 9 | dead | — | 9 | 9 | — | 9 | 9 | — |
| presentation | dead | dead | dead | dead | dead | dead | dead | dead | dead | dead |
| virtual | 4 | — | dead | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| overtaken | 4 | 9 | dead | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| network limit | 4 | 9 | dead | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| card number | 4 | — | dead | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| not open | 4 | 9 | dead | 7 | 7 | 7 | 7 | 6 | 6 | 7 |
| request limit | 4 | 9 | dead | 7 | 7 | 7 | 7 | 6 | 6 | 7 |
| control | 4 | — | dead | 7 | 7 | 7 | 7 | 7 | 7 | 7 |

The four cells with 6 are approvals: the network sees neither reason.

## The last good month

### T30. The turn of a month

Month 0 is January. The step at 23:00 on 31 January leaves the numbers alone, and the one at midnight ends them. The second token is good through February. Account 1 never opens, and its token ends as well.

Parameters that differ: `DAYS = 60`. STATEMENT has slots 5 to 8, and request `n` of account 0 has slot `9 + n`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 0 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue second token, device wallet, last month 1 | dropped |
| 31 Dec 23:12 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 0 | dropped |
| 31 Dec 23:13 | `CREDENTIAL` account 1, issue first token, device wallet, last month 0 | dropped |
| 31 Jan 23:30 | request: account 0, request 0, 100, contactless, first token | **emitted** |
| **31 Jan 23:30** | **state** | AUTH 1: `token_1` `0x9`, `token_2` `0x29`, `card_word` `0xc`, `card_left` 10,000; AUTH 2: `token_1` `0x9` |
| **1 Feb 00:00** | **state** | AUTH 1: `token_1` `0x11`, `token_2` `0x29`, `card_word` `0x14`, `card_left` 10,000; AUTH 2: `status` 0, `token_1` `0x11` |
| 1 Feb 00:10 | request: account 0, request 1, 100, contactless, first token | dropped |
| 1 Feb 00:11 | request: account 0, request 2, 100, online, virtual card | dropped |
| 1 Feb 00:12 | request: account 0, request 3, 100, contactless, second token | **emitted** |
| **1 Feb 00:12** | **state** | AUTH 1: `decision_log` `0x199`; egress so far: request 0, request 3 |

### T31. A step that is missing

No TICK comes at the turn of the month. The token is good until the next one, on 1 February at 10:00. The TICK of 31 January 22:00 comes out of turn, is ignored and ends nothing.

Parameters that differ: `DAYS = 60`. Only the TICKs listed are in the stream. STATEMENT has slots 5 to 8, and request `n` of account 0 has slot `9 + n`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 0 | dropped |
| 31 Jan 23:00 | TICK | effective |
| 1 Feb 09:30 | request: account 0, request 0, 100, contactless, first token | **emitted** |
| 31 Jan 22:00 | TICK | ignored |
| 1 Feb 09:31 | request: account 0, request 1, 100, contactless, first token | **emitted** |
| **1 Feb 09:31** | **state** | AUTH 1: `token_1` `0x9`, `decision_log` `0x11` |
| 1 Feb 10:00 | TICK | effective |
| 1 Feb 10:30 | request: account 0, request 2, 100, contactless, first token | dropped |
| **1 Feb 10:30** | **state** | AUTH 1: `token_1` `0x11`, `decision_log` `0x9`; egress so far: requests 0, 1 |

### T32. Issued when its month is over

The issue does not look at the date. The next effective TICK does. The one of 09:00 comes a second time after the issue, is ignored and ends nothing.

Parameters that differ: `DAYS = 60`. STATEMENT has slots 5 to 8, and request `n` of account 0 has slot `9 + n`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 2 Feb 09:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 0 | dropped |
| 2 Feb 09:20 | request: account 0, request 0, 100, contactless, first token | **emitted** |
| 2 Feb 09:00 | TICK | ignored |
| **2 Feb 09:20** | **state** | AUTH 1: `token_1` `0x9` |
| **2 Feb 10:00** | **state** | AUTH 1: `token_1` `0x11` |
| 2 Feb 10:10 | request: account 0, request 1, 100, contactless, first token | dropped |
| **2 Feb 10:10** | **state** | AUTH 1: `decision_log` `0x9`; egress so far: request 0 |

### T33. The turn of the year and 29 February

The year starts on 15 December 2027. Month 0 is what is left of December, month 1 January, month 2 February, which has 29 days in 2028.

Parameters that differ: `START_DAY = 21,167`, `DAYS = 78`. Only the TICKs listed are in the stream.

| When | Record | Outcome |
|---|---|---|
| 14 Dec 09:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 14 Dec 09:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 0 | dropped |
| 14 Dec 09:11 | `CREDENTIAL` account 0, issue second token, online checkout, last month 1 | dropped |
| 14 Dec 09:12 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 2 | dropped |
| 31 Dec 23:00 | TICK | effective |
| **31 Dec 23:00** | **state** | AUTH 1: `token_1` `0x9`, `token_2` `0x2b`, `card_word` `0x4c` |
| 1 Jan 00:00 | TICK | effective |
| **1 Jan 00:00** | **state** | AUTH 1: `token_1` `0x11`, `token_2` `0x2b`, `card_word` `0x4c` |
| 1 Feb 00:00 | TICK | effective |
| **1 Feb 00:00** | **state** | AUTH 1: `token_2` `0x33`, `card_word` `0x4c` |
| 29 Feb 00:00 | TICK | effective |
| **29 Feb 00:00** | **state** | AUTH 1: `card_word` `0x4c`, `card_left` 10,000 |
| 1 Mar 00:00 | TICK | effective |
| **1 Mar 00:00** | **state** | AUTH 1: `card_word` `0x54`, `card_left` 10,000 |

## What the numbers do not do

### T34. The number is left out

Someone reads the virtual card's number, takes the account from it, and asks as the card itself, typed in. No control applies.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, merchant 77, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 50,000, keyed, virtual card, merchant 78 | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 50,000, keyed, merchant 78 | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x1a`, `card_word` `0x4d06f`, `card_left` 10,000, `holds_window` 50,000; egress so far: request 1 |

### T35. Two legs with different numbers

The decision leg carries the first token, the record leg none. The approval keeps no number, so nothing shows.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100, contactless, first token | **emitted** |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 100, contactless | dropped |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 1, 100, contactless, second token | dropped |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 1, 100, contactless, first token | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `presentation` 34; APPROVAL 8: `state` 3, `response` 9, `presentation` 34 |

## Records, versions, parameters and bytes

### T36. Numbers on an authorization leg

Each row is one `AUTH_DECIDE` and one `AUTH_RECORD` of account 0, request 0, by contactless card with the correct value for the record as it is.

| `secondary_value` | Outcome of both legs |
|---|---|
| 0 | accepted |
| 9100001000000008, the first token | accepted |
| 9200001000000007, the second token | accepted |
| 9300001000000006, the virtual card | accepted |
| 9100001000000009, a wrong check digit | dead letter, reason 11 |
| 8100001000000000, a first digit of 8 | dead letter, reason 11 |
| 9000001000000009, class 0 | dead letter, reason 11 |
| 9400001000000005, class 4 | dead letter, reason 11 |
| 9100002000000006, the first token of account 1 | dead letter, reason 11 |
| 9100005000000009, an issuer that does not exist | dead letter, reason 11 |
| 9100001000000016, the first token of account 4 | dead letter, reason 11 |
| 19100001000000008, a seventeenth digit | dead letter, reason 11 |
| 1 | dead letter, reason 11 |

### T37. `CREDENTIAL` records

Each row changes a good record of account 0. The good issue is the first token, device wallet, last month 3; the good card is the virtual card, reusable, 10,000, last month 3; the good end is that of the first token.

| Record | Outcome |
|---|---|
| the good issue | accepted |
| the good card | accepted |
| the good end | accepted |
| the good issue, number 0 | dead letter, reason 11 |
| the good issue, number 9000001000000009 | dead letter, reason 11 |
| the good issue, number 9100002000000006 | dead letter, reason 11 |
| the good issue, byte 64 is 0 | dead letter, reason 11 |
| the good issue, byte 64 is 3 | dead letter, reason 11 |
| the good issue, byte 65 is 0 | dead letter, reason 11 |
| the good issue, byte 65 is 2 | accepted |
| the good issue, byte 65 is 4 | dead letter, reason 11 |
| the good card, byte 65 is 3 | dead letter, reason 11 |
| the good issue, byte 66 is 127 | accepted |
| the good issue, byte 66 is 128 | dead letter, reason 11 |
| the good issue, byte 67 is 1 | dead letter, reason 11 |
| the good issue, merchant 77 | dead letter, reason 11 |
| the good issue, byte 65 is 2, merchant 1,048,575 | accepted |
| the good issue, byte 65 is 2, merchant 1,048,576 | dead letter, reason 11 |
| the good card, byte 65 is 7, merchant 77 | accepted |
| the good issue, byte 72 is 1 | dead letter, reason 11 |
| the good issue, byte 127 is 1 | dead letter, reason 11 |
| the good issue, amount 99,999,998 | dead letter, reason 11 |
| the good card, amount 1 | accepted |
| the good card, amount 0 | dead letter, reason 11 |
| the good card, amount 100,000,000 | dead letter, reason 11 |
| the good end, amount 99,999,998 | dead letter, reason 11 |
| the good end, byte 65 is 1 | dead letter, reason 11 |
| the good end, byte 66 is 3 | dead letter, reason 11 |
| the good end, merchant 77 | dead letter, reason 11 |
| the good issue, `domain_id` 2 | dead letter, reason 11 |
| the good issue, `domain_id` 3 | dead letter, reason 11 |

### T38. The same records at version 10

There is no kind 12 there, and no number.

Parameters that differ: `R = 10`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dead letter, reason 11 |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dead letter, reason 11 |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x10`, `token_1` `0x0`, `card_word` `0x0`; egress so far: request 1 |

### T39. Run parameters

With the other parameters of this file:

| Value | Run |
|---|---|
| `R = 12` | accepted |
| `R = 11` | refused |
| `R = 13` | refused |
| `A = 100,000,001`, `I = 1` | refused |
| `A = 200,000,001`, `I = 2` | refused |
| `HOLD_DAYS = 0` | refused |
| `STANDIN_DAY_COUNT = 256` | refused |

### T40. Known bytes

**An issue.** `CREDENTIAL` of account 1, virtual card, single use at merchant 901, limit 25,000, last good month 11, `sequence_id` 1,020, 31 December 2027 23:10 (`timestamp_ns` 1,830,294,600,000,000,000). The number is 9300002000000004.

```
fc030000 00000000 00d050cb 3d836619
02000000 0c0001a0 a8610000 00000000
04d49e73 4d0a2100 0af65f20 01000000
00000000 00000000 00000000 00000000
01070b00 85030000 00000000 00000000
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
```

Its CRC is `0x205FF60A`.

It leaves `card_word` `0x38516f` and `card_left` 25,000.

**A token in a wallet.** `AUTH_DECIDE` of account 0, request 0, 15,000 cents, contactless, first token, `answer_ms` 0, `sequence_id` 1,021, 1 January 09:30 (`timestamp_ns` 1,830,331,800,000,000,000), merchant 77, category 5411, issuer 1.

```
fd030000 00000000 00f01918 13a56619
01000000 020001a0 983a0000 00000000
088a0f17 67542000 7baa3ac0 01000000
00000000 00000000 00000000 00000000
01000000 07000000 4d000000 23150100
00000000 02010000 4ff3642b 1c02df7a
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
```

Its CRC is `0xC03AAA7B`.

Its message, 40 bytes, of which the last eight are the number, and the whole HMAC-SHA-256, of which the first eight bytes are the value:

```
43415244 00000000 02010000 01000000
07000000 4d000000 983a0000 00000000
088a0f17 67542000 4ff3642b 1c02df7a
808e8b95 1825e60a b408da39 3935498b
b7b27c18 d99545f6
```

With the account open and the token issued through month 3 the request is approved. The egress record carries the token as the request did, `secondary_value` 9100001000000008, and no card number in its place.
