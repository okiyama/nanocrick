# card numbers — Worked Examples (rules version 21)

Rules: `card-numbers-design.md`. Requirement lines: `card-numbers-specs.md`. Every number here follows from those lines and from the lines of the versions before. Two models of the rules (`gym/card-year/third-model/card-numbers/`) give every value below, and a script raises each number of a result by one and sees that the example then disagrees.

**Common to all examples**, unless one says otherwise:

- The parameters are those of `entry-limits-examples.md` with `R = 21` and without limits by entry method: `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `RUN_TAG = 1`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`; `STANDIN_DAY2_SUM` to `STANDIN_DAY4_SUM` are 75,000 and `STANDIN_DAY2_COUNT` to `STANDIN_DAY4_COUNT` 8; and `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE`, `ENTRY_MAX_ONLINE`, `ENTRY_POINTS`, `F`, `D` and `OFFERS` are 0, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 6` and `PLACES = 53`, so that the table has 219 slots. AUTH has the slots 1 and 2, and request `n` of account `a` the APPROVAL slot `7 + 20a + n`.
- The rows are read as in `tokens-examples.md`. "account 0" on a request says whose card it is and for whom its value is made. The record itself names no account: it carries a number, `domain_id` 0, `account_slot` 0 and the request number.
- These are the numbers that were drawn. A request without another word carries the account's own number, an `ACCOUNT_OPEN` carries it too, and the words "first token", "second token" and "virtual card" stand for the others. "number …" on a row puts another one in the place.

| Account | Issuer | Own number | First token | Second token | Virtual card |
|---|---|---|---|---|---|
| 0 | 1 | 9000001482139077 | 9100001705518346 | 9200001166204955 | 9300001933071421 |
| 1 | 2 | 9000002059188265 | 9100002314760501 | 9200002880024133 | 9300002276493719 |
| 4 | 1 | 9000001600944184 | 9100001118753266 | — | — |
| 7 | 8 | 9000008240623615 | — | — | — |
| 8 | 9 | 9000009047238995 | — | — | — |
| 100 | 101 | 9000101394419839 | — | — | — |

- A **file** row gives `numbers.bin` as it lies on disk: its entries in order, and how many of them the last commit covers. An entry "without a number" settles its place and binds nothing. "record …" behind an entry is the index of its creation in the input: every record of the example counts from 0, both legs of a request, each hourly TICK and each CHECKPOINT among them.
- "Dead letter" on a request means both legs.

*A check digit by hand.* The own number of account 0 has the digits 9 0 0 0 0 0 1 4 8 2 1 3 9 0 7 before the last. The 1st, 3rd, … 15th are 9, 0, 0, 1, 8, 1, 9, 7; doubled, with the digits of each product added, they give 9 + 0 + 0 + 2 + 7 + 2 + 9 + 5 = 34. The others are 0, 0, 0, 4, 2, 3, 0 and give 9. 34 + 9 = 43, and 7 is missing to 50.

## A number and its account

### N01. A number finds its account

Three requests name nobody. The first digits after the class say the issuer, and the list says the rest.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 1, limit 50,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, keyed | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 7,500, chip | **emitted** |
| 1 Jan 09:32 | request: account 0, request 1, 2,000, contactless, first token | **emitted** |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x11`, `holds_window` 7,000; AUTH 2: `decision_log` `0x1`, `holds_window` 7,500; egress so far: request 0, request 0 of account 1, request 1 |
| 1 Jan 09:33 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:33** | **file** | 3 entries: account 0 own; account 1 own; account 0 first token; 3 committed |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `presentation` 68, `hold` 5,000; APPROVAL 8: `state` 1, `hold` 2,000; APPROVAL 27: `state` 1, `presentation` 33, `hold` 7,500 |

### N02. Before the number exists

A request that comes before the opening, or before the issue, finds nobody. It leaves nothing on the account, so its request number is still free.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 22:59 | request: account 0, request 0, 100, keyed | dead letter, reason 11 |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless, first token | dead letter, reason 11 |
| 1 Jan 09:32 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:33 | request: account 0, request 1, 100, contactless, first token | **emitted** |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x11`, `window_next` 2, `network_next` 2; egress so far: requests 0, 1 |

### N03. An account that is not open

Its token exists before it does, and leads to it. In time the issuer says that the account is not open; late, the network cannot know that. Its own number comes with the opening.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 1, request 0, 100, contactless, first token | dropped |
| 1 Jan 09:31 | request: account 1, request 1, 100, keyed | dead letter, reason 11 |
| 1 Jan 09:32 | request: account 1, request 1, 100, contactless, first token, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | `ACCOUNT_OPEN` account 1, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:34 | request: account 1, request 2, 100, keyed | **emitted** |
| **1 Jan 09:34** | **state** | AUTH 2: `status` 1, `token_1` `0x69`, `decision_log` `0x163`, `standin_sum` 100; egress so far: requests 1 to 2 of account 1 |

### N04. Ended is not unknown

A number that has ended still leads to its account and is refused there with 9, and the refusal counts toward the request limit of 2. One that nobody has reaches no account and counts nowhere.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:05 | `LIMIT_SET` account 0, 2 requests | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, end first token | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless, second token | dead letter, reason 11 |
| 1 Jan 09:32 | request: account 0, request 1, 100, contactless, second token, `answer_ms` never | dead letter, reason 11 |
| 1 Jan 09:33 | request: account 0, request 1, 100, keyed | **emitted** |
| 1 Jan 09:34 | request: account 0, request 2, 100, keyed | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `token_1` `0x71`, `decision_log` `0x519`, `cycle_requests` 2, `standin_count` 0; egress so far: request 1 |

## Who settles a place

### N05. An end that comes first

It settles the place and binds nothing. The issue finds the place settled, so its number leads nowhere.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, end first token | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dead letter, reason 11 |
| 1 Jan 09:31 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:31** | **file** | 2 entries: account 0 own; account 0 first token without a number; 2 committed |
| **1 Jan 09:31** | **state** | AUTH 1: `token_1` `0x10`, `decision_log` `0x0`, `window_next` 0; egress so far: nothing |

### N06. A second number for one place

The first stays, and the second leads nowhere. An end speaks of the place: naming the other number, it ends the one that is there.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 20, number 9000001123456781 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue first token, device wallet, last month 5, number 9100001121212128 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless, number 9100001121212128 | dead letter, reason 11 |
| 1 Jan 09:32 | request: account 0, request 1, 100, keyed, number 9000001123456781 | dead letter, reason 11 |
| 1 Jan 09:33 | request: account 0, request 1, 100, keyed | **emitted** |
| 1 Jan 09:34 | `CREDENTIAL` account 0, end first token, number 9100001121212128 | dropped |
| 1 Jan 09:35 | request: account 0, request 2, 100, contactless, first token | dropped |
| 1 Jan 09:36 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:36** | **file** | 2 entries: account 0 own; account 0 first token; 2 committed |
| **1 Jan 09:36** | **state** | AUTH 1: `credit_limit` 100,000, `token_1` `0x71`, `decision_log` `0x911`; egress so far: requests 0, 1 |

### N07. One number for two accounts

Accounts 0 and 4 have the same issuer. The second token of account 0 is issued to account 4 as well. The number stays with account 0, which pays for a purchase that the holder of account 4 believes to be his. Account 4 has a token that is active and that nobody can use.

Parameters that differ: `A = 5`. AUTH has the slots 1 to 5, and request `n` of account `a` has slot `16 + 20a + n`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 4, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue second token, online checkout, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 4, issue second token, online checkout, last month 3, number 9200001166204955 | dropped |
| 1 Jan 09:30 | request: account 4, request 0, 2,000, online, number 9200001166204955 | **emitted** |
| 1 Jan 09:31 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:31** | **file** | 4 entries: account 0 own; account 4 own; account 0 second token; account 4 second token without a number; 4 committed |
| **1 Jan 09:31** | **state** | AUTH 1: `token_2` `0x6b`, `decision_log` `0x1`, `holds_window` 2,000; AUTH 5: `token_2` `0x6b`, `decision_log` `0x0`, `holds_window` 0; egress so far: request 0 |

### N08. A record that is rejected settles nothing

The first opening has a cycle day that no account may have. `card.edge` rejects it, and the resolver judges by the same test.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 29 | dead letter, reason 11 |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15, number 9000001123456781 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | dead letter, reason 11 |
| 1 Jan 09:31 | request: account 0, request 0, 100, keyed, number 9000001123456781 | **emitted** |
| 1 Jan 09:32 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:32** | **file** | 1 entry: account 0 own; 1 committed |
| **1 Jan 09:32** | **state** | AUTH 1: `status` 1, `decision_log` `0x1`; egress so far: request 0 |

## What a request says and does not say

### N09. The wrong number, by chip, typed, and of another issuer

The holder of account 4 sends the number of account 0, which has the same issuer. The chip's value was made for account 4, so the first request is a dead letter, with account 0 in it and nothing left on that account. Typed in, nothing contradicts the number, and account 0 is charged. The third request comes from account 1, whose issuer is 2: the record names that issuer, the account belongs to issuer 1, and the network finds no route. The last request is the first once more, while the issuer is silent: the network does not look at it either.

Parameters that differ: `A = 5`. AUTH has the slots 1 to 5, and request `n` of account `a` has slot `16 + 20a + n`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 1, limit 50,000, cycle day 15 | dropped |
| 31 Dec 23:02 | `ACCOUNT_OPEN` account 4, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 4, request 0, 8,000, chip, number 9000001482139077 | dead letter, reason 11 |
| 1 Jan 09:31 | request: account 4, request 1, 8,000, keyed, number 9000001482139077 | **emitted** |
| 1 Jan 09:32 | request: account 1, request 2, 8,000, keyed, number 9000001482139077 | dropped |
| 1 Jan 09:33 | request: account 4, request 3, 8,000, chip, number 9000001482139077, `answer_ms` never | dead letter, reason 11 |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x410`, `holds_window` 8,000; AUTH 2: `window_next` 0; AUTH 5: `decision_log` `0x0`, `window_next` 0; egress so far: request 1 |

### N10. The number is left out

The controls of the virtual card stand in the way, so its number is left out. That is no longer a request by the card itself: nobody has the number 0, and the virtual card's digits do not give away the card's own.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, merchant 77, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 50,000, keyed, virtual card, merchant 78 | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 50,000, keyed, merchant 78, number 0 | dead letter, reason 11 |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0xa`, `card_word` `0x4d06f`, `card_left` 10,000, `window_next` 1; egress so far: nothing |

### N11. Two legs with different numbers

The decision leg of request 0 finds its account, the record leg finds nobody. The purchase is approved, and no approval confirms it: settlement counts a break and lets the hold go. Of request 1 the record leg carries the number of another account and is stored there, where no decision answers it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 1, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 100, keyed, second token | dead letter, reason 11 |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 1, 300, keyed | **emitted** |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 1, 300, keyed, number 9000002059188265 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `holds_window` 400; APPROVAL 8: `legs` 0; APPROVAL 28: `legs` 1, `request_amount` 300 |
| **1 Jan 10:00** | **state** | WORLD 0: `recon_breaks` 1; AUTH 1: `open_to_buy` 100,000, `holds_window` 0; APPROVAL 7: `state` 0, `response` 1, `legs` 0; APPROVAL 28: `state` 0, `response` 0 |

### N12. What still names the account

A clearing and a payment name the account by slot. Nothing asks for a number, and one that is given makes the record malformed.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, keyed | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 5,000 | dropped |
| 1 Jan 10:31 | `CLEARING` account 0, request 1, 700 | dropped |
| 1 Jan 10:32 | `CLEARING` account 0, request 2, 700, number 9000001482139077 | dead letter, reason 11 |
| 1 Jan 10:33 | `PAYMENT` account 0, number 0, 1,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 2, `posted` 5,000, `flags` 0; APPROVAL 8: `posted` 700, `flags` 1; LEDGER 3: `posted_balance` 4,700; AUTH 1: `open_to_buy` 95,300 |

### N13. A flood of numbers that nobody has

Three late requests and one in time. They reach no account, use nothing of the network's limits, and add nothing to the file.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, keyed, number 9000001123456781, `answer_ms` never | dead letter, reason 11 |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, keyed, number 9100001121212128, `answer_ms` never | dead letter, reason 11 |
| 1 Jan 09:32 | request: account 0, request 2, 20,000, online, virtual card, `answer_ms` never | dead letter, reason 11 |
| 1 Jan 09:33 | request: account 0, request 3, 20,000, keyed, number 9000001123456781 | dead letter, reason 11 |
| 1 Jan 09:34 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:34** | **file** | 1 entry: account 0 own; 1 committed |
| **1 Jan 09:34** | **state** | AUTH 1: `decision_log` `0x0`, `network_next` 0, `standin_sum` 0, `standin_count` 0, `window_next` 0; egress so far: nothing |

### N14. The last request number

`N` is 20, so request 19 has a place and request 20 has none. Request 10 moves the window on, since the log has sixteen entries.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 1, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 10, 100, keyed | **emitted** |
| 1 Jan 10:30 | request: account 0, request 19, 200, keyed | **emitted** |
| 1 Jan 10:31 | request: account 0, request 20, 400, keyed | dead letter, reason 11 |
| **1 Jan 11:00** | **state** | APPROVAL 26: `state` 1, `hold` 200; APPROVAL 27: `state` 0, `legs` 0; AUTH 1: `window_base` 20, `open_to_buy` 99,700; AUTH 2: `window_next` 0; egress so far: request 10, request 19 |

## Kills and the file

### N15. A number used before it exists, and a kill between its entry and the commit

The entry of the token is on disk, and the commit that would count it is not. The restart cuts it off. Without the cut the list would hold a number that is only created later in the stream, and the request before its creation would be approved.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:29 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:29** | **file** | 1 entry: account 0 own; 1 committed |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dead letter, reason 11 |
| 1 Jan 09:31 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:32 | CHECKPOINT, `sequence_id` 2 | its entries are written, and the process is killed before it commits |
| **1 Jan 09:32** | **file** | 2 entries: account 0 own; account 0 first token; 1 committed |
| — | the process is resumed from the image | — |
| **1 Jan 09:32** | **file** | 1 entry: account 0 own; 1 committed |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | dead letter, reason 11 |
| 1 Jan 09:31 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 1 Jan 09:32 | CHECKPOINT, `sequence_id` 2 | commits |
| **1 Jan 09:32** | **file** | 2 entries: account 0 own; account 0 first token; 2 committed |
| 1 Jan 09:33 | request: account 0, request 0, 100, contactless, first token | **emitted** |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x1`, `token_1` `0x69`, `holds_window` 100; egress so far: request 0 |

### N16. The whole list comes back

After the commit the file alone knows whose the numbers are. The last entry counts like the first. Places are settled across the kill: another number for one of them still leads nowhere.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, end second token | dropped |
| 31 Dec 23:12 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:29 | CHECKPOINT, `sequence_id` 1 | commits |
| — | the process is killed and resumed from the image | — |
| **1 Jan 09:29** | **file** | 4 entries: account 0 own; account 0 first token; account 0 second token without a number; account 0 virtual card; 4 committed |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, contactless, first token | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100, contactless, second token | dead letter, reason 11 |
| 1 Jan 09:33 | request: account 0, request 2, 100, online, virtual card | **emitted** |
| 1 Jan 09:34 | `CREDENTIAL` account 0, issue first token, device wallet, last month 5, number 9100001121212128 | dropped |
| 1 Jan 09:35 | request: account 0, request 3, 100, contactless, number 9100001121212128 | dead letter, reason 11 |
| 1 Jan 09:36 | `ACCOUNT_OPEN` account 1, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:37 | request: account 1, request 0, 100, keyed | **emitted** |
| 1 Jan 09:38 | CHECKPOINT, `sequence_id` 2 | commits |
| **1 Jan 09:38** | **file** | 5 entries: account 0 own; account 0 first token; account 0 second token without a number; account 0 virtual card; account 1 own, record 26; 5 committed |
| **1 Jan 09:38** | **state** | AUTH 1: `decision_log` `0x111`, `card_left` 9,900; AUTH 2: `decision_log` `0x1`; egress so far: requests 0 to 2 of account 0, request 0 of account 1 |

### N17. What a restart finds

A run has committed three entries, 96 bytes: the own numbers of accounts 0 and 1 and the first token of account 0. Before the restart the file is changed.

| The file | The start |
|---|---|
| as it was left | resumes |
| one entry longer | resumes, and cuts it to 96 bytes |
| 17 bytes longer | resumes, and cuts it to 96 bytes |
| one entry shorter | refused |
| one byte shorter | refused |
| missing | refused |
| the lowest bit of byte 0 changed | refused |
| the lowest bit of byte 40 changed | refused |
| the lowest bit of byte 95 changed | refused |
| the first two entries exchanged | refused |
| written by a run with `RUN_TAG` 2 | refused |

## Records, versions, parameters and bytes

### N18. A request that names, or numbers, what it may not

The good request is that of account 0, request 3, 100 cents, contactless, its own number, with the correct value. The accounts 0 and 1 are open and the first token of account 0 is issued. Each row changes the good record, on each leg. *With its account* means the account that the number of the row belongs to, and its approval. The value is made anew for the changed number, but for account 0 and request 3, so it is wrong where the row leads to another account or request. 9000048726779333 is a well-formed number of issuer 48 that agrees with the good one in its low 32 bits.

| Record | Outcome of both legs |
|---|---|
| the good request | accepted |
| `secondary_value` 0 | dead letter, reason 11, as it came |
| `secondary_value` 9000001482139078 | dead letter, reason 11, as it came |
| `secondary_value` 19000001482139077 | dead letter, reason 11, as it came |
| `secondary_value` 9100001705518346 | accepted |
| `secondary_value` 9200001166204955 | dead letter, reason 11, as it came |
| `secondary_value` 9000002059188265 | dead letter, reason 11, with its account |
| `secondary_value` 9000002059188265, with the value that is right there | accepted, for account 1 |
| `secondary_value` 9000048726779333 | dead letter, reason 11, as it came |
| `domain_id` 1 | dead letter, reason 11, with `domain_id` 0 |
| `domain_id` 10 | dead letter, reason 11, with `domain_id` 0 |
| `domain_id` 219 | dead letter, reason 8, as it came |
| `account_slot` 1 | dead letter, reason 11, as it came |
| `approval_slot` 19 | dead letter, reason 11, with its account |
| `approval_slot` 19, with the value that is right there | accepted |
| `approval_slot` 20 | dead letter, reason 11, as it came |
| record byte 84 is 0 | dead letter, reason 11, with its account |
| the lowest bit of record byte 88 changed | dead letter, reason 11, with its account |
| record byte 45 is 1 | dead letter, reason 5, as it came |
| the last CRC byte changed | dead letter, reason 4, as it came |
| without `CRC_PRESENT` | dead letter, reason 11, as it came |

### N19. Records that create a number

Each row changes a good record of account 1, whose issuer is 2, in a run of its own. 9000102059188263 names issuer 102. The year ends at `timestamp_ns` 1832976000000000000, 1 February 2028.

| Record | Outcome |
|---|---|
| the good opening | accepted, one entry |
| the good opening, number 0 | dead letter, reason 11 |
| the good opening, number 9000002059188266 | dead letter, reason 11 |
| the good opening, number 9000001482139077 | dead letter, reason 11 |
| the good opening, number 9000102059188263 | dead letter, reason 11 |
| the good opening, number 9100002314760501 | dead letter, reason 11 |
| the good opening, number 9000002000000007 | accepted, one entry |
| the good opening, byte 64 is 29 | dead letter, reason 11 |
| the good opening, byte 65 is 1 | dead letter, reason 11 |
| the good opening, `timestamp_ns` 0 | dead letter, reason 11 |
| the good issue | accepted, one entry |
| the good issue, number 0 | dead letter, reason 11 |
| the good issue, number 9000002059188265 | dead letter, reason 11 |
| the good issue, number 9100002314760502 | dead letter, reason 11 |
| the good issue, number 9200002880024133 | accepted, one entry |
| the good issue, number 9300002276493719 | dead letter, reason 11 |
| the good issue, number 9100001705518346 | dead letter, reason 11 |
| the good issue, number 9100002000000006 | accepted, one entry |
| the good issue, byte 65 is 0 | dead letter, reason 11 |
| the good issue, `timestamp_ns` 1832976000000000000 | dead letter, reason 11 |
| the good issue, `domain_id` 1 | dead letter, reason 11 |
| the good issue, `domain_id` 4 | dead letter, reason 11 |
| the good end | accepted, one entry |
| the good end, number 9100002000000006 | accepted, one entry |
| the good end, byte 65 is 1 | dead letter, reason 11 |

### N20. The same records at version 12

There an account has no number of its own, and a request has to name its account.

Parameters that differ: `R = 12`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dead letter, reason 11 |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dead letter, reason 11 |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | dead letter, reason 11 |
| **1 Jan 09:30** | **state** | AUTH 1: `status` 0, `token_1` `0x0`, `window_next` 0; egress so far: nothing |

### N21. Run parameters

With the other parameters of this file:

| Value | Run |
|---|---|
| `R = 21` | accepted |
| `R = 19` | refused |
| `R = 22` | refused |
| `A = 100,000,001`, `I = 1` | refused |
| `I = 0` | refused |
| `HOLD_DAYS = 0` | refused |

### N22. Known bytes

**An opening.** `ACCOUNT_OPEN` of account 0, limit 100,000 cents, cycle day 15, own number 9000001482139077, `sequence_id` 2,100, 31 December 2027 23:00 (`timestamp_ns` 1,830,294,000,000,000,000).

```
34080000 00000000 00608718 b2826619
01000000 010001a0 a0860100 00000000
c5255223 74f91f00 728c8c7c 01000000
00000000 00000000 00000000 00000000
0f000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
```

Its CRC is `0x7C8C8C72`.

**A request, as it comes.** `AUTH_DECIDE` for request 3 of that account, 15,000 cents, contactless, `answer_ms` 0, `sequence_id` 2,101, 1 January 09:30 (`timestamp_ns` 1,830,331,800,000,000,000), merchant 77, category 5411, issuer 1. The value is made for account slot 1 and approval slot 10, which the record does not name.

```
35080000 00000000 00f01918 13a56619
00000000 020001a0 983a0000 00000000
c5255223 74f91f00 4380511d 01000000
00000000 00000000 00000000 00000000
00000000 03000000 4d000000 23150100
00000000 02010000 d9173a0f 23918589
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
```

Its CRC is `0x1D518043`.

**The same request behind the resolver.** Four fields differ: `domain_id`, the CRC, `account_slot` and `approval_slot`.

```
35080000 00000000 00f01918 13a56619
01000000 020001a0 983a0000 00000000
c5255223 74f91f00 5b786689 01000000
00000000 00000000 00000000 00000000
01000000 0a000000 4d000000 23150100
00000000 02010000 d9173a0f 23918589
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
```

Its CRC is `0x8966785B`. It is approved, and the egress record is this one with `status_flag` `0x02` and the CRC that belongs to that.

**The entry** that the opening leaves when it is record 0 of the input: number, account slot 1, place 0, bound, record index 0, checksum.

```
c5255223 74f91f00 01000000 00010000
00000000 00000000 48f992f7 00000000
```

Its checksum is `0xF792F948`, over sixteen bytes that hold `RUN_TAG` 1 and the entry's position 0, and the first 24 bytes above.

### N23. Many accounts and many banks

Accounts 7 and 8 stand next to each other, account 7 stands seven behind account 0, and account 100 belongs to issuer 101. Each has a place of its own, and the whole of the issuer's five digits counts.

Parameters that differ: `A = 160`, `I = 150`. AUTH has the slots 1 to 160, and request `n` of account `a` has slot `481 + 20a + n`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:01 | `ACCOUNT_OPEN` account 7, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:02 | `ACCOUNT_OPEN` account 8, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:03 | `ACCOUNT_OPEN` account 100, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 7, request 0, 200, keyed | **emitted** |
| 1 Jan 09:32 | request: account 8, request 0, 300, keyed | **emitted** |
| 1 Jan 09:33 | request: account 100, request 0, 400, keyed | **emitted** |
| 1 Jan 09:34 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:34** | **file** | 4 entries: account 0 own; account 7 own; account 8 own; account 100 own; 4 committed |
| **1 Jan 09:34** | **state** | AUTH 1: `holds_window` 100; AUTH 8: `holds_window` 200; AUTH 9: `holds_window` 300; AUTH 101: `holds_window` 400; egress so far: request 0, request 0 of account 7, request 0 of account 8, request 0 of account 100 |
