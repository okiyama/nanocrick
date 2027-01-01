# stand-in completed — Worked Examples (rules version 17)

Rules: `stand-in-complete-design.md`. Requirement lines: `stand-in-complete-specs.md`. The numbers of the examples go on from those of `stand-in-examples.md`, and the conventions of that file hold here: "request:" stands for the two authorization legs, "dropped" means accepted without output, a **state** row gives fields after every record above it and every TICK up to its time. Two models of the rules (`gym/card-year/third-model/stand-in-complete/`) give every value below, and a script raises each number of a result by one and sees that the example then disagrees.

**Common to all examples**, unless one says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `R = 17`, `RUN_TAG = 1`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY2_SUM = 75,000`, `STANDIN_DAY3_SUM = 75,000`, `STANDIN_DAY4_SUM = 75,000`, `STANDIN_DAY_COUNT = 5`, `STANDIN_DAY2_COUNT = 8`, `STANDIN_DAY3_COUNT = 8`, `STANDIN_DAY4_COUNT = 8`, `F = 0`, `D = 0`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 6`, `PLACES = 53` and `OFFERS = 0`.
- Every account opens with a rate of 0. No example has a clearing in more than one part, a reversal, a refund or a `CREDENTIAL`, no request carries a number, and a clearing has `part` 0 and `more` 0. Every request at version 17 reads the chip and carries the correct value for it (`front-of-path-examples.md`), without which version 10 and later ones refuse it. The fields of versions 7 to 12 are not stated, but for `legs`, where 8 is the final part that such a clearing is.
- The slots are WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6; APPROVAL 7 to 26 for account 0 and 27 to 46 for account 1; PAYOUT 47 to 62, which stay zero; PAYMENT 63 to 116 and 117 to 170, the place of payment number `m` of account 0 being `63 + m`; HISTORY 171 to 218, whose bytes are not stated; so that `slot_count = 219`. Request `n` of account 0 has slot `7 + n`, of account 1 slot `27 + n`.
- A TICK stands at 1 January 00:00 and at every full hour after it, before any other record of that instant. The TICKs are not listed.
- A `LATE_ANSWER` carries the payload of its request, with `answer_ms` 9,000 where the row names no other. "`answer_ms` 9,000" on a request means that the issuer takes nine seconds, seven more than the timer allows; "never" is 4,294,967,295.
- `standin_block` is 0 without a block, 1 to 4 for its day, and 5, 6, 7 for day 1, 2, 3 with the mark of an answer in time. `block_first` is 0, or one more than a request number. In `flags`, 32 is `UNREPORTED`.
- Stored seconds: 00:00 on the `n`-th of January is second `n × 86,400`.

## Every pairing of the two answers

Unless an example says otherwise the account has 50,000 left, the late request is for 20,000, and the network approves it.

### S73. Yes from both: the credit is reserved at once

`50,000 − 20,000 = 30,000` is left after the late yes, so request 1 for 40,000 is refused. The step opens the hold without a report. The report that comes later sets its bit and no more.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0, `standin_sum` 20,000, `standin_count` 1, `standin_block` 1 |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 20,000, `standin_sum` 20,000, `standin_count` 1, `standin_block` 1, `network_next` 1, `window_next` 1; egress so far: request 0 |
| 1 Jan 09:40 | request: account 0, request 1, 40,000, `answer_ms` 0 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `decision_log` `0x2c`, `holds_window` 20,000, `standin_count` 1, `standin_block` 5 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `legs` 1, `hold` 20,000, `flags` 0, `settled_s` 122,400; APPROVAL 8: `state` 3, `response` 2; LEDGER 3: `confirmed_holds` 20,000, `block_first` 1; AUTH 1: `open_to_buy` 30,000, `holds_window` 0; WORLD 0: `recon_breaks` 0 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `legs` 5, `hold` 20,000, `settled_s` 122,400; LEDGER 3: `confirmed_holds` 20,000 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0; LEDGER 3: `block_first` 0; WORLD 0: `standin_breaks` 0; APPROVAL 7: `flags` 0 |

### S74. Yes from the network, never an answer from the issuer

The same requests without the late answer. Request 1 is approved from the whole 50,000. The report then takes the account `50,000 − 40,000 − 20,000 = −10,000` over.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | request: account 0, request 1, 40,000, `answer_ms` 0 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `hold` 0; APPROVAL 8: `state` 1, `hold` 40,000; AUTH 1: `open_to_buy` 10,000 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 20,000, `settled_s` 126,000; AUTH 1: `open_to_buy` −10,000 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_block` 0; WORLD 0: `standin_breaks` 0 |

### S75. Yes from the network, a late no

10,000 is left and 20,000 is asked. The late no changes nothing: the issuer reserves nothing, approves 8,000 more, and stands at `10,000 − 8,000 − 20,000 = −18,000` once the report has come.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 10,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0; egress so far: request 0 |
| 1 Jan 09:40 | request: account 0, request 1, 8,000, `answer_ms` 0 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `hold` 0; AUTH 1: `open_to_buy` 2,000; WORLD 0: `recon_breaks` 0 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 20,000; AUTH 1: `open_to_buy` −18,000 |

### S76. Yes from the network, a late yes for another amount

The late answer names 15,000, and that is reserved until the step. The hold is the recorded 20,000. The step finds 15,000 reserved beside 20,000 recorded and counts one break.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 15,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 15,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `request_amount` 20,000, `hold` 20,000; AUTH 1: `open_to_buy` 30,000; WORLD 0: `recon_breaks` 1 |

### S77. Yes from the network, a late no for another amount

The late answer names 60,000, more than the 50,000 left.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 60,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `hold` 0; AUTH 1: `open_to_buy` 50,000; WORLD 0: `recon_breaks` 0 |

### S78. Refused by the network, a late yes

25,000 is above the network's 20,000 for one approval. The issuer would have said yes and is told that the shop has a no. Nothing is reserved, so request 1 has the whole 50,000 before it. No block opens.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 25,000, `answer_ms` 9,000 | dropped |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 25,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0x7`, `holds_window` 0, `standin_block` 0; egress so far: nothing |
| 1 Jan 09:40 | request: account 0, request 1, 50,000, `answer_ms` 0 | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 7, `hold` 0; AUTH 1: `open_to_buy` 0; LEDGER 3: `block_first` 0 |

### S79. Refused by the network, a late answer for another amount, and a late no

Both accounts have 5,000 left. The late answer on account 0 names 1 cent, which the issuer could grant; the one on account 1 names the 25,000 asked, which it could not. Neither has an effect.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 5,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 5,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 25,000, `answer_ms` 9,000 | dropped |
| 1 Jan 09:30 | request: account 1, request 0, 25,000, `answer_ms` 9,000 | dropped |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 1 | dropped |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 1, request 0, 25,000 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0x7`, `holds_window` 0; AUTH 2: `decision_log` `0x7`, `holds_window` 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 3, `response` 7; APPROVAL 27: `state` 3, `response` 7; AUTH 1: `open_to_buy` 5,000; AUTH 2: `open_to_buy` 5,000; WORLD 0: `recon_breaks` 0 |

### S80. A late answer that comes twice

On account 0 the first copy is a yes and the second finds the entry changed: 20,000 is reserved once. Account 1 has 10,000 left. Its first two copies are a no each. A third names 10,000 and is a yes, because a no leaves the entry as it was; the step then finds 10,000 beside 20,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 10,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30 | request: account 1, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:30:10 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:30:11 | `LATE_ANSWER` account 1, request 0, 20,000 | dropped |
| 1 Jan 09:30:12 | `LATE_ANSWER` account 1, request 0, 20,000 | dropped |
| **1 Jan 09:30:12** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 20,000; AUTH 2: `decision_log` `0x6`, `holds_window` 0 |
| 1 Jan 09:30:13 | `LATE_ANSWER` account 1, request 0, 10,000 | dropped |
| **1 Jan 09:30:13** | **state** | AUTH 2: `decision_log` `0xc`, `holds_window` 10,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `hold` 20,000, `response` 12; APPROVAL 27: `hold` 20,000, `response` 12; AUTH 1: `open_to_buy` 30,000; AUTH 2: `open_to_buy` −10,000; WORLD 0: `recon_breaks` 1 |

### S81. A late no that a second copy turns into a yes

The network approves for two accounts that are not open. The first late answer for account 0 finds it closed. Then it opens, and the second finds 50,000. Account 1 is never opened, but 50,000 was paid to it on 1 January, 69 days before. That money is no longer held (`payments-design.md` §9.2), so `0 − (−50,000) = 50,000` is left there. The late answer is still a no: an account that is not open has no late yes, whatever is left on it.

Parameters that differ: `DAYS = 80`. So there are three statements for each account, and the APPROVAL slots begin with 11 and 31.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 08:10 | `PAYMENT` account 1, number 0, 50,000 | dropped |
| 10 Mar 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 10 Mar 09:30 | request: account 1, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 10 Mar 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 10 Mar 09:30:09 | `LATE_ANSWER` account 1, request 0, 20,000 | dropped |
| **10 Mar 09:30:09** | **state** | AUTH 1: `status` 0, `decision_log` `0x6`, `holds_window` 0; AUTH 2: `status` 0, `open_to_buy` 50,000, `decision_log` `0x6`, `holds_window` 0 |
| 10 Mar 09:35 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 10 Mar 09:36 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **10 Mar 09:36** | **state** | AUTH 1: `status` 1, `decision_log` `0xc`, `holds_window` 20,000 |
| **10 Mar 10:00** | **state** | APPROVAL 11: `state` 1, `response` 12, `hold` 20,000; AUTH 1: `open_to_buy` 30,000; APPROVAL 31: `state` 0, `response` 6, `hold` 0; AUTH 2: `open_to_buy` 50,000 |

### S82. A late answer that has nothing to answer

For a request that was never sent; before its own request; for one that the issuer answered in time; for one that had no route. None has an effect, on the log, on the reserved sum or on the numbers seen.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `LATE_ANSWER` account 0, request 5, 1,000 | dropped |
| 1 Jan 09:31 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x0`, `holds_window` 0, `window_next` 0, `network_next` 0, `standin_block` 0 |
| 1 Jan 09:32 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 1, 1,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:34 | `LATE_ANSWER` account 0, request 1, 1,000 | dropped |
| 1 Jan 09:35 | request: account 0, request 2, 1,000, `answer_ms` never, issuer 2 | dropped |
| 1 Jan 09:36 | `LATE_ANSWER` account 0, request 2, 1,000 | dropped |
| **1 Jan 09:36** | **state** | AUTH 1: `decision_log` `0x416`, `holds_window` 1,000, `window_next` 3; egress so far: requests 0, 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6; APPROVAL 8: `state` 1, `response` 1, `hold` 1,000; APPROVAL 9: `state` 3, `response` 4; AUTH 1: `open_to_buy` 49,000; WORLD 0: `recon_breaks` 0 |

### S83. A late answer that is not the issuer's

The first names issuer 2; account 0 belongs to issuer 1, so it has no effect. The second names issuer 1, although the request says that this issuer never answers. No rule compares the two, and nothing in the record shows who wrote it: it is taken.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `LATE_ANSWER` account 0, request 0, 20,000, issuer 2 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0 |
| 1 Jan 09:32 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 20,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `hold` 20,000 |

### S84. Approved beyond the log, and a late answer

Sixteen answers in time fill the log. The network approves request 16, opens a block with it, and the shop hears nothing. The late answer finds no entry. The sixteen answers came before the block opened, so they do not mark it: it runs to its fourth day. At its end the network has one approval of 100 and the issuer knows of none.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | sixteen requests, 0 to 15: account 0, 100 each, `answer_ms` 0 | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 16, 100, `answer_ms` 9,000 | dropped |
| 1 Jan 09:31:09 | `LATE_ANSWER` account 0, request 16, 100 | dropped |
| **1 Jan 09:31:09** | **state** | AUTH 1: `decision_log` `0x1111111111111111`, `holds_window` 1,600, `standin_sum` 100, `standin_count` 1, `standin_block` 1 |
| **1 Jan 10:00** | **state** | APPROVAL 23: `state` 3, `response` 15, `flags` 0; LEDGER 3: `block_first` 1 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 100, `standin_count` 1, `standin_block` 2; WORLD 0: `standin_breaks` 0 |
| **5 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0; LEDGER 3: `block_first` 0; WORLD 0: `standin_breaks` 1; APPROVAL 23: `flags` 0 |

## The next settlement step, and a stop between the two answers

### S85. A late answer on each side of the step

Both requests stand in the last ten seconds of a window and both answers take nine seconds. The one that arrives at 09:59:59 reserves 10,000. The one that arrives at 10:00:04 finds the window closed, and the approval waits for its report as if no answer had come.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:59:50 | request: account 0, request 0, 10,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:59:55 | request: account 0, request 1, 5,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:59:59 | `LATE_ANSWER` account 0, request 0, 10,000 | dropped |
| **1 Jan 09:59:59** | **state** | AUTH 1: `decision_log` `0x6c`, `holds_window` 10,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `hold` 10,000; APPROVAL 8: `state` 0, `response` 6; AUTH 1: `open_to_buy` 40,000 |
| 1 Jan 10:00:04 | `LATE_ANSWER` account 0, request 1, 5,000 | dropped |
| **1 Jan 10:00:04** | **state** | AUTH 1: `decision_log` `0x0`, `holds_window` 0, `window_base` 2 |
| 1 Jan 10:05 | request: account 0, request 2, 40,000, `answer_ms` 0 | **emitted** |
| **1 Jan 11:00** | **state** | APPROVAL 8: `state` 0, `response` 6, `legs` 1, `hold` 0; AUTH 1: `open_to_buy` 0; WORLD 0: `recon_breaks` 0 |
| 1 Jan 11:30 | `ADVICE` account 0, request 1, 5,000 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 8: `state` 1, `response` 6, `hold` 5,000; AUTH 1: `open_to_buy` −5,000 |

### S86. A stop between the network's answer and the issuer's

The CHECKPOINT stands five seconds after the request. The image must bring back the entry 6, or the late answer has nothing to change, and the counters with the block. Request 1 is refused only if the late yes found its entry.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:05 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:30:05** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0, `standin_sum` 20,000, `standin_count` 1, `standin_block` 1 |
| — | the process is killed and resumed from the image | — |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:40 | request: account 0, request 1, 40,000, `answer_ms` 0 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `decision_log` `0x2c`, `holds_window` 20,000, `standin_block` 5; egress so far: request 0 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |

### S87. The issuer's record first, a stop, then the request

In the other order the first record leaves no trace, and the stop has nothing of it to bring back. The network answers alone. A second copy of the late answer, behind the request, is taken.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:30:05 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:30:05** | **state** | AUTH 1: `decision_log` `0x0`, `holds_window` 0, `window_next` 0 |
| — | the process is killed and resumed from the image | — |
| 1 Jan 09:31 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0 |
| 1 Jan 09:31:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 09:31:09** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 20,000 |

### S88. A stop after the late yes

The image holds an entry 12 and 20,000 reserved. After the resumption a repeat of the late answer changes nothing, `30,001` is one cent more than what is left, and `30,000` is exactly that. Then 50,000 is reserved in the window, and `open_to_buy` is still 50,000 until the step. The late answer for request 3 finds `50,000 − 50,000 = 0` left: a no.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:31 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 20,000, `standin_sum` 20,000, `standin_count` 1, `standin_block` 1 |
| — | the process is killed and resumed from the image | — |
| 1 Jan 09:32 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 09:40 | request: account 0, request 1, 30,001, `answer_ms` 0 | dropped |
| 1 Jan 09:41 | request: account 0, request 2, 30,000, `answer_ms` 0 | **emitted** |
| **1 Jan 09:41** | **state** | AUTH 1: `decision_log` `0x12c`, `holds_window` 50,000; egress so far: requests 0, 2 |
| 1 Jan 09:42 | request: account 0, request 3, 10,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:42:09 | `LATE_ANSWER` account 0, request 3, 10,000 | dropped |
| **1 Jan 09:42:09** | **state** | AUTH 1: `decision_log` `0x612c`, `holds_window` 50,000, `open_to_buy` 50,000 |
| **1 Jan 10:00** | **state** | LEDGER 3: `confirmed_holds` 50,000; AUTH 1: `open_to_buy` 0; APPROVAL 10: `state` 0, `response` 6, `hold` 0; WORLD 0: `recon_breaks` 0 |

## The limits over a block of days

### S89. Four silent days and a fifth

Each day brings three requests for 20,000. Day 1: 20,000 and 40,000 fit under 50,000, 60,000 does not. Day 2: 60,000 fits under 75,000, 80,000 does not. Days 3 and 4 have no room. The step of 5 January ends the block, and the count begins again although the issuer is still silent. Version 6 would have approved 40,000 on every one of these days.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 20,000, `answer_ms` never | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `decision_log` `0x766`, `standin_sum` 40,000, `standin_count` 2, `standin_block` 1 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `standin_block` 2, `network_next` 3; LEDGER 3: `block_first` 1 |
| 2 Jan 09:30 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 09:31 | request: account 0, request 4, 20,000, `answer_ms` never | dropped |
| 2 Jan 09:32 | request: account 0, request 5, 20,000, `answer_ms` never | dropped |
| **2 Jan 09:32** | **state** | AUTH 1: `standin_sum` 60,000, `standin_count` 3, `standin_block` 2 |
| 3 Jan 09:30 | request: account 0, request 6, 20,000, `answer_ms` never | dropped |
| 3 Jan 09:31 | request: account 0, request 7, 20,000, `answer_ms` never | dropped |
| 3 Jan 09:32 | request: account 0, request 8, 20,000, `answer_ms` never | dropped |
| **3 Jan 09:32** | **state** | AUTH 1: `standin_sum` 60,000, `standin_count` 3, `standin_block` 3 |
| 4 Jan 09:30 | request: account 0, request 9, 20,000, `answer_ms` never | dropped |
| 4 Jan 09:31 | request: account 0, request 10, 20,000, `answer_ms` never | dropped |
| 4 Jan 09:32 | request: account 0, request 11, 20,000, `answer_ms` never | dropped |
| **4 Jan 09:32** | **state** | AUTH 1: `standin_sum` 60,000, `standin_count` 3, `standin_block` 4; LEDGER 3: `block_first` 1; WORLD 0: `standin_breaks` 0; APPROVAL 7: `flags` 0; egress so far: requests 0, 1, 3 |
| **5 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0; LEDGER 3: `block_first` 0; WORLD 0: `standin_breaks` 1; APPROVAL 7: `state` 0, `flags` 32; APPROVAL 8: `state` 0, `flags` 32; APPROVAL 9: `state` 3, `flags` 0; APPROVAL 10: `state` 0, `flags` 32 |
| 5 Jan 09:30 | request: account 0, request 12, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 09:31 | request: account 0, request 13, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 09:32 | request: account 0, request 14, 20,000, `answer_ms` never | dropped |
| **5 Jan 10:00** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `standin_block` 1; LEDGER 3: `block_first` 13 |

### S90. The number of approvals over the days

Five on the first day, `8 − 5 = 3` more on the second, none on the third and the fourth.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 1,000, `answer_ms` never | dropped |
| 2 Jan 09:30 | request: account 0, request 6, 1,000, `answer_ms` never | **emitted** |
| 2 Jan 09:31 | request: account 0, request 7, 1,000, `answer_ms` never | **emitted** |
| 2 Jan 09:32 | request: account 0, request 8, 1,000, `answer_ms` never | **emitted** |
| 2 Jan 09:33 | request: account 0, request 9, 1,000, `answer_ms` never | dropped |
| **2 Jan 09:33** | **state** | AUTH 1: `standin_sum` 8,000, `standin_count` 8, `standin_block` 2 |
| 3 Jan 09:30 | request: account 0, request 10, 1,000, `answer_ms` never | dropped |
| 4 Jan 09:30 | request: account 0, request 11, 1,000, `answer_ms` never | dropped |
| **4 Jan 09:30** | **state** | AUTH 1: `standin_sum` 8,000, `standin_count` 8, `standin_block` 4 |

### S91. An issuer that is slow, and not down

Every late answer is followed by one in time. The block stays on its first day until midnight, so four requests for 20,000 get `20,000 + 20,000` and no more. An answer in time that ended the count at once would let the network approve all four.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, `answer_ms` 0 | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1, `standin_block` 5 |
| 1 Jan 09:32 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 20,000, `answer_ms` never | dropped |
| 1 Jan 09:35 | request: account 0, request 5, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 09:36 | request: account 0, request 6, 20,000, `answer_ms` never | dropped |
| **1 Jan 09:36** | **state** | AUTH 1: `decision_log` `0x7171616`, `standin_sum` 40,000, `standin_count` 2, `standin_block` 5 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0 |

### S92. One slow day does not use up the outage that follows

Saturday the issuer is slow twice and then answers. From Sunday on it is silent. Because the answer in time ends the count at midnight, Sunday has a first day of its own: 40,000, then `60,000 − 40,000 = 20,000` on Monday. If the count ran on, the three silent days would have 20,000 between them.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0; WORLD 0: `standin_breaks` 1 |
| 2 Jan 09:30 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 09:31 | request: account 0, request 4, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 09:32 | request: account 0, request 5, 20,000, `answer_ms` never | dropped |
| 3 Jan 09:30 | request: account 0, request 6, 20,000, `answer_ms` never | **emitted** |
| 3 Jan 09:31 | request: account 0, request 7, 20,000, `answer_ms` never | dropped |
| 4 Jan 09:30 | request: account 0, request 8, 20,000, `answer_ms` never | dropped |
| **4 Jan 09:30** | **state** | AUTH 1: `standin_sum` 60,000, `standin_count` 3, `standin_block` 3; LEDGER 3: `block_first` 4; egress so far: requests 0, 1, 2, 3, 4, 6 |

### S93. An answer in time before the block opens, right after midnight and right before it

On account 0 the answer of 09:00 comes before any block, so it marks nothing and the block of 09:30 goes on past midnight. The answer in the first instant of 2 January marks day 2; a late request in the last second of that day still counts in the same block. On account 1 the answer in the last second of 1 January ends the block one second later.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:00 | request: account 0, request 0, 100, `answer_ms` 0 | **emitted** |
| **1 Jan 09:00** | **state** | AUTH 1: `standin_block` 0 |
| 1 Jan 09:30 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:30 | request: account 1, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 23:59:59 | request: account 1, request 1, 100, `answer_ms` 0 | **emitted** |
| **1 Jan 23:59:59** | **state** | AUTH 1: `standin_block` 1; AUTH 2: `standin_block` 5 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1, `standin_block` 2; AUTH 2: `standin_sum` 0, `standin_count` 0, `standin_block` 0 |
| 2 Jan 00:00 | request: account 0, request 2, 100, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_block` 6 |
| 2 Jan 23:59:59 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| **2 Jan 23:59:59** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `standin_block` 6 |
| **3 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0 |

### S94. Which answers in time mark a block

A repeat of request 0 does not: it asks nobody. Request 2 has no route, so no issuer answered. Request 1 is overtaken; the issuer answers it, but the network, which knows one number and no list, takes it for a repeat. Request 3 is refused for lack of credit, and a refusal is an answer. So is the refusal on account 1, which is not open, after exactly the 2,000 ms of the timer. The answer after 2,001 ms, just before it, was late: the network has refused 25,000, and its refusal marks nothing.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 0, 1,000, `answer_ms` 0 | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 1,000, `answer_ms` 0, issuer 2 | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `standin_block` 1, `network_next` 3 |
| 1 Jan 09:33 | request: account 0, request 1, 1,000, `answer_ms` 0 | **emitted** |
| **1 Jan 09:33** | **state** | AUTH 1: `standin_block` 1, `holds_window` 1,000 |
| 1 Jan 09:34 | request: account 0, request 3, 200,000, `answer_ms` 0 | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `decision_log` `0x2416`, `standin_block` 5, `standin_count` 1 |
| 1 Jan 09:35 | request: account 1, request 0, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:36 | request: account 1, request 1, 25,000, `answer_ms` 2,001 | dropped |
| **1 Jan 09:36** | **state** | AUTH 2: `decision_log` `0x76`, `standin_block` 1, `standin_count` 1 |
| 1 Jan 09:37 | request: account 1, request 2, 1,000, `answer_ms` 2,000 | dropped |
| **1 Jan 09:37** | **state** | AUTH 2: `decision_log` `0x376`, `standin_block` 5, `standin_count` 1 |

### S95. What quiet days leave for the fourth

One cent opens the block. Nothing more is asked until 4 January, so `75,000 − 1 = 74,999` is left for that day, and the day after has a first day of 50,000: `74,999 + 50,000 = 124,999` in two days, where version 6 gives at most 100,000. An answer in time on day 4 changes nothing: the block ends at that midnight anyway.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1, `answer_ms` never | **emitted** |
| 4 Jan 09:30 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 4 Jan 09:31 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 4 Jan 09:32 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| 4 Jan 09:33 | request: account 0, request 4, 15,000, `answer_ms` never | dropped |
| 4 Jan 09:34 | request: account 0, request 5, 14,999, `answer_ms` never | **emitted** |
| **4 Jan 09:34** | **state** | AUTH 1: `standin_sum` 75,000, `standin_count` 5, `standin_block` 4 |
| 4 Jan 09:35 | request: account 0, request 6, 100, `answer_ms` 0 | **emitted** |
| **4 Jan 09:35** | **state** | AUTH 1: `standin_sum` 75,000, `standin_count` 5, `standin_block` 4 |
| 5 Jan 09:30 | request: account 0, request 7, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 09:31 | request: account 0, request 8, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 09:32 | request: account 0, request 9, 10,001, `answer_ms` never | dropped |
| 5 Jan 09:33 | request: account 0, request 10, 10,000, `answer_ms` never | **emitted** |
| **5 Jan 09:33** | **state** | AUTH 1: `standin_sum` 50,000, `standin_count` 3, `standin_block` 1; egress so far: requests 0, 1, 2, 3, 5, 6, 7, 8, 10 |

### S96. No step at the midnight that ends a block

The block of one cent is on its fourth day, and the step of 5 January 00:00 is missing. Until the late step at 01:00 the requests of 5 January use what day 4 has left, 74,999; after it they use a first day, 50,000. One UTC day has 124,999. That is the most that a missing midnight step can allow: one block's fourth day less one cent, and one first day.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 09:30 | request: account 0, request 0, 1, `answer_ms` never | **emitted** |
| 2 Jan 00:00 | TICK | effective |
| 3 Jan 00:00 | TICK | effective |
| 4 Jan 00:00 | TICK | effective |
| 5 Jan 00:10 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 00:11 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 00:12 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 00:13 | request: account 0, request 4, 14,999, `answer_ms` never | **emitted** |
| **5 Jan 00:13** | **state** | AUTH 1: `standin_sum` 75,000, `standin_count` 5, `standin_block` 4 |
| 5 Jan 01:00 | TICK | effective |
| **5 Jan 01:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0; WORLD 0: `days_closed` 4, `standin_breaks` 1 |
| 5 Jan 01:10 | request: account 0, request 5, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 01:11 | request: account 0, request 6, 20,000, `answer_ms` never | **emitted** |
| 5 Jan 01:12 | request: account 0, request 7, 10,000, `answer_ms` never | **emitted** |
| **5 Jan 01:12** | **state** | AUTH 1: `standin_sum` 50,000, `standin_count` 3, `standin_block` 1 |

### S97. No step at a midnight inside a block

The requests before the late step are judged by day 1, so `60,000 > 50,000` is refused. After it day 2 has 75,000. The two UTC days have 60,000 between them, as with the step in its place.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 22:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 22:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 00:10 | request: account 0, request 2, 20,000, `answer_ms` never | dropped |
| 2 Jan 01:00 | TICK | effective |
| **2 Jan 01:00** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `standin_block` 2 |
| 2 Jan 01:10 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 01:11 | request: account 0, request 4, 20,000, `answer_ms` never | dropped |
| **2 Jan 01:11** | **state** | AUTH 1: `standin_sum` 60,000, `standin_count` 3, `standin_block` 2 |

### S98. One step that closes two days

The first moves the block from day 1 to day 3. The second would move it to day 5, which is past the fourth: the block ends once, with one comparison.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 3 Jan 00:00 | TICK | effective |
| **3 Jan 00:00** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1, `standin_block` 3; WORLD 0: `days_closed` 2, `standin_breaks` 0 |
| 5 Jan 00:00 | TICK | effective |
| **5 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0; WORLD 0: `days_closed` 4, `standin_breaks` 1; APPROVAL 7: `flags` 32 |

### S99. An answer in time, and no step at midnight

The block is marked on 1 January and still open after midnight. Request 2 is judged by day 1, `40,000 <= 50,000`, and request 3 as well, `60,000 > 50,000`. The late step ends the block.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, `answer_ms` 0 | **emitted** |
| 2 Jan 00:10 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 00:11 | request: account 0, request 3, 20,000, `answer_ms` never | dropped |
| **2 Jan 00:11** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `standin_block` 5 |
| 2 Jan 01:00 | TICK | effective |
| **2 Jan 01:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0, `standin_block` 0 |

### S100. The limits of the second day, met exactly and passed by one

Account 0 stands at `20,000 + 20,000 + 10,000 = 50,000` after day 1. On day 2 it reaches 70,000; 5,001 would end one cent above, 5,000 ends on 75,000, and then one cent is too much. Account 1 has five approvals on day 1 and three on day 2, and the ninth is refused.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 1, `answer_ms` never | dropped |
| 1 Jan 10:30 | request: account 1, request 0, 100, `answer_ms` never | **emitted** |
| 1 Jan 10:31 | request: account 1, request 1, 100, `answer_ms` never | **emitted** |
| 1 Jan 10:32 | request: account 1, request 2, 100, `answer_ms` never | **emitted** |
| 1 Jan 10:33 | request: account 1, request 3, 100, `answer_ms` never | **emitted** |
| 1 Jan 10:34 | request: account 1, request 4, 100, `answer_ms` never | **emitted** |
| 1 Jan 10:35 | request: account 1, request 5, 100, `answer_ms` never | dropped |
| 2 Jan 09:30 | request: account 0, request 4, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 09:31 | request: account 0, request 5, 5,001, `answer_ms` never | dropped |
| 2 Jan 09:32 | request: account 0, request 6, 5,000, `answer_ms` never | **emitted** |
| 2 Jan 09:33 | request: account 0, request 7, 1, `answer_ms` never | dropped |
| 2 Jan 10:30 | request: account 1, request 6, 100, `answer_ms` never | **emitted** |
| 2 Jan 10:31 | request: account 1, request 7, 100, `answer_ms` never | **emitted** |
| 2 Jan 10:32 | request: account 1, request 8, 100, `answer_ms` never | **emitted** |
| 2 Jan 10:33 | request: account 1, request 9, 100, `answer_ms` never | dropped |
| **2 Jan 10:33** | **state** | AUTH 1: `standin_sum` 75,000, `standin_count` 5, `standin_block` 2; AUTH 2: `standin_sum` 800, `standin_count` 8, `standin_block` 2 |

### S101. A block that opens on the day before the range

The step at the start of the range closes no day, so 31 December and 1 January are the block's first day together. It ends with the step of 5 January like one that opens on 1 January.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 00:00** | **state** | AUTH 1: `standin_sum` 20,000, `standin_count` 1, `standin_block` 1; LEDGER 3: `block_first` 1; WORLD 0: `days_closed` 0 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_block` 2, `standin_count` 1 |
| **4 Jan 00:00** | **state** | AUTH 1: `standin_block` 4, `standin_count` 1; WORLD 0: `standin_breaks` 0 |
| **5 Jan 00:00** | **state** | AUTH 1: `standin_block` 0, `standin_count` 0; WORLD 0: `standin_breaks` 1 |

### S102. A stop at an ordinary midnight, on the third day of a block

The CHECKPOINT follows the TICK of 3 January. The image holds 60,000, three approvals and day 3. After the resumption 15,001 is refused, `75,001 > 75,000`, and 15,000 is approved. A program that lost the day would judge both by day 1 or open a new block.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 2 Jan 09:30 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 3 Jan 00:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **3 Jan 00:00** | **state** | AUTH 1: `standin_sum` 60,000, `standin_count` 3, `standin_block` 3, `decision_log` `0x0`; LEDGER 3: `block_first` 1 |
| — | the process is killed and resumed from the image | — |
| 3 Jan 09:30 | request: account 0, request 3, 15,001, `answer_ms` never | dropped |
| 3 Jan 09:31 | request: account 0, request 4, 15,000, `answer_ms` never | **emitted** |
| **3 Jan 09:31** | **state** | AUTH 1: `standin_sum` 75,000, `standin_count` 4, `standin_block` 3; egress so far: requests 0, 1, 2, 4 |
| **5 Jan 00:00** | **state** | AUTH 1: `standin_block` 0; WORLD 0: `standin_breaks` 1; APPROVAL 7: `flags` 32; APPROVAL 11: `flags` 32 |

## The comparison when a block ends

### S103. Every report arrived, and one lost

Both accounts have 20,000 and 10,000 approved by the network, and an answer in time that ends the block at midnight. For account 0 the figures are 2 and 30,000 on both sides. For account 1 the report of the 20,000 is lost: the issuer knows of 1 and 10,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 1, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 1, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:31 | `ADVICE` account 0, request 1, 10,000 | dropped |
| 1 Jan 10:32 | `ADVICE` account 1, request 1, 10,000 | dropped |
| 1 Jan 11:30 | request: account 0, request 2, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 11:31 | request: account 1, request 2, 100, `answer_ms` 0 | **emitted** |
| **1 Jan 23:00** | **state** | WORLD 0: `standin_breaks` 0; APPROVAL 27: `state` 0, `flags` 0 |
| **2 Jan 00:00** | **state** | WORLD 0: `standin_breaks` 1, `recon_breaks` 0; APPROVAL 7: `state` 1, `flags` 0; APPROVAL 8: `state` 1, `flags` 0; APPROVAL 27: `state` 0, `flags` 32, `hold` 0; APPROVAL 28: `state` 1, `flags` 0; APPROVAL 29: `flags` 0 |

### S104. A report after the end of the block, and what follows the mark

Three approvals of 10,000 are marked at 2 January 00:00. Then the reports of requests 0 and 1 come, and both holds open with the mark. Request 0 is cleared one cent higher: `32 + 2 = 34`. Request 2 is cleared without ever being reported: `32 + 1 = 33`. The hold of request 1 opened on 2 January 10:00, its two days end on 4 January 10:00, and the step of 5 January ends it; its clearing comes after that: `32 + 4 = 36`. The mark never goes away and the count of breaks does not move again.

Parameters that differ: `HOLD_DAYS = 2`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | request: account 0, request 3, 100, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | WORLD 0: `standin_breaks` 1; APPROVAL 7: `flags` 32; APPROVAL 8: `flags` 32; APPROVAL 9: `flags` 32; APPROVAL 10: `flags` 0 |
| 2 Jan 09:30 | `ADVICE` account 0, request 0, 10,000 | dropped |
| 2 Jan 09:31 | `ADVICE` account 0, request 1, 10,000 | dropped |
| **2 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `legs` 5, `flags` 32, `hold` 10,000, `settled_s` 208,800; APPROVAL 8: `state` 1, `flags` 32; APPROVAL 9: `state` 0, `flags` 32; LEDGER 3: `confirmed_holds` 20,100; AUTH 1: `open_to_buy` 79,900 |
| 3 Jan 12:30 | `CLEARING` account 0, request 0, 10,001 | dropped |
| 3 Jan 12:31 | `CLEARING` account 0, request 2, 10,000 | dropped |
| **3 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `flags` 34, `posted` 10,001; APPROVAL 9: `state` 2, `flags` 33, `posted` 10,000; LEDGER 3: `posted_balance` 20,001, `confirmed_holds` 10,100; AUTH 1: `open_to_buy` 69,899 |
| **5 Jan 00:00** | **state** | APPROVAL 8: `state` 4, `flags` 32, `hold` 0, `settled_s` 432,000; LEDGER 3: `confirmed_holds` 0; AUTH 1: `open_to_buy` 79,999 |
| 6 Jan 12:30 | `CLEARING` account 0, request 1, 10,000 | dropped |
| **6 Jan 13:00** | **state** | APPROVAL 8: `state` 4, `flags` 36, `posted` 10,000; AUTH 1: `open_to_buy` 69,999; WORLD 0: `standin_breaks` 1 |

### S105. Yes from both, and the report lost

The issuer knows of the approval by its own late yes. Both sides have 1 and 20,000: no break and no mark.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| 1 Jan 11:30 | request: account 0, request 1, 100, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_block` 0; WORLD 0: `standin_breaks` 0; APPROVAL 7: `state` 1, `response` 12, `legs` 1, `flags` 0 |

### S106. The numbers agree and the sums do not

On account 0 the record leg of request 1 is lost. Its report came and sets the bit, so the issuer knows of 2; but no amount is recorded for it, and the sums are 30,000 and 20,000. On account 1 the two legs disagree, 10,000 asked and 10,001 recorded. The report names the 10,000 that the network approved, differs from the record and has no effect, so the approval is marked. Each account counts one break.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `AUTH_DECIDE` account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | `AUTH_DECIDE` account 1, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | `AUTH_RECORD` account 1, request 0, 10,001, `answer_ms` never | dropped |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:31 | `ADVICE` account 0, request 1, 10,000 | dropped |
| 1 Jan 10:32 | `ADVICE` account 1, request 0, 10,000 | dropped |
| 1 Jan 11:30 | request: account 0, request 2, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 11:31 | request: account 1, request 1, 100, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | WORLD 0: `standin_breaks` 2; APPROVAL 7: `state` 1, `flags` 0; APPROVAL 8: `state` 0, `response` 6, `legs` 4, `flags` 0; APPROVAL 27: `state` 0, `legs` 1, `flags` 32 |

### S107. The network reports its refusals too

Requests 0 and 2 are above the greatest amount. The report of the first arrives, that of the second is lost. A report of a refusal sets the bit and makes no hold; one that is missing is seen by the clear bit alone. The comparison is about approvals: one of 10,000 on both sides.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 25,000, `answer_ms` never | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 25,000, `answer_ms` never | dropped |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 25,000 | dropped |
| 1 Jan 10:31 | `ADVICE` account 0, request 1, 10,000 | dropped |
| 1 Jan 11:30 | request: account 0, request 3, 100, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | WORLD 0: `standin_breaks` 0; APPROVAL 7: `state` 3, `response` 7, `legs` 5, `flags` 0, `hold` 0; APPROVAL 8: `state` 1, `legs` 5, `flags` 0; APPROVAL 9: `state` 3, `response` 7, `legs` 1, `flags` 0; AUTH 1: `open_to_buy` 89,900 |

### S108. The last report before the end of a block and the first after it

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | request: account 0, request 2, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 23:59:59 | `ADVICE` account 0, request 0, 10,000 | dropped |
| **2 Jan 00:00** | **state** | WORLD 0: `standin_breaks` 1; APPROVAL 7: `state` 1, `flags` 0; APPROVAL 8: `state` 0, `flags` 32 |
| 2 Jan 00:00 | `ADVICE` account 0, request 1, 10,000 | dropped |
| **2 Jan 01:00** | **state** | APPROVAL 8: `state` 1, `flags` 32, `hold` 10,000, `settled_s` 176,400; WORLD 0: `standin_breaks` 1 |

### S109. Cleared inside the block

Requests 0 and 1 are cleared before any report, so both have `NO_APPROVAL`. The report of request 1 comes after its clearing and still counts: the issuer knows. Request 2 is cleared in the window that ends the block, and one step gives it both marks: `1 + 32 = 33`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 10,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | request: account 0, request 3, 100, `answer_ms` 0 | **emitted** |
| 1 Jan 12:30 | `CLEARING` account 0, request 0, 10,000 | dropped |
| 1 Jan 12:31 | `CLEARING` account 0, request 1, 10,000 | dropped |
| **1 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `flags` 1; APPROVAL 8: `state` 2, `flags` 1 |
| 1 Jan 14:30 | `ADVICE` account 0, request 1, 10,000 | dropped |
| 1 Jan 23:30 | `CLEARING` account 0, request 2, 10,000 | dropped |
| **2 Jan 00:00** | **state** | APPROVAL 7: `state` 2, `flags` 33; APPROVAL 8: `state` 2, `legs` 15, `flags` 1; APPROVAL 9: `state` 2, `flags` 33; WORLD 0: `standin_breaks` 1; LEDGER 3: `posted_balance` 30,000 |

## The amount in a report

### S110. A report that names another amount

The report of request 0 names 15,000 instead of 20,000 and has no effect; the right one follows and does. The two reports of request 1 are one cent too low and one cent too high. No other comes, so the approval is marked when the block ends.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, `answer_ms` never | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 09:41 | `ADVICE` account 0, request 1, 4,999 | dropped |
| 1 Jan 09:42 | `ADVICE` account 0, request 1, 5,001 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `legs` 1, `hold` 0; APPROVAL 8: `state` 0, `legs` 1, `hold` 0; AUTH 1: `open_to_buy` 100,000 |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 20,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `legs` 5, `hold` 20,000; AUTH 1: `open_to_buy` 80,000 |
| 1 Jan 11:30 | request: account 0, request 2, 100, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | APPROVAL 7: `flags` 0; APPROVAL 8: `state` 0, `legs` 1, `flags` 32; WORLD 0: `standin_breaks` 1 |

### S111. A wrong report before the record leg

There is no recorded amount yet, so the report has nothing to differ from. It counts, and the hold is the recorded amount. No well-formed stream has this order.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:20 | `ADVICE` account 0, request 0, 15,000 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `legs` 5, `request_amount` 20,000, `hold` 20,000 |

## With the rules of versions 1 to 5

### S112. A late answer and the request limit

Account 0 may ask once and has done so before request 1. The network approves, the issuer stands at its limit: a late no. Account 1 may ask once, and its one request is late. The count does not say which request used it up, so the issuer answers no here too, although it would have approved in time. Account 2 may ask twice, and its late request gets a yes. No late answer is a request: the counts do not move.

With three accounts the slots are AUTH 1 to 3, LEDGER 4 to 6, STATEMENT 7 to 9 and APPROVAL from 10 on.

Parameters that differ: `A = 3`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 2, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 1 request | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 1, 1 request | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 2, 2 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` 0 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 1,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 1,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:31 | request: account 2, request 0, 1,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:31:09 | `LATE_ANSWER` account 0, request 1, 1,000 | dropped |
| 1 Jan 09:31:09 | `LATE_ANSWER` account 1, request 0, 1,000 | dropped |
| 1 Jan 09:31:09 | `LATE_ANSWER` account 2, request 0, 1,000 | dropped |
| **1 Jan 09:31:09** | **state** | AUTH 1: `decision_log` `0x61`, `holds_window` 1,000, `cycle_requests` 1, `limit_next` 2; AUTH 2: `decision_log` `0x6`, `holds_window` 0, `cycle_requests` 1, `limit_next` 1; AUTH 3: `decision_log` `0xc`, `holds_window` 1,000, `cycle_requests` 1, `limit_next` 1 |

### S113. Two holds of one window with two terms

The late yes makes a hold at the step that ends its window, 1 January 10:00; two days later is 3 January 10:00, and the step of 4 January ends it. The report of request 1 makes a hold on 2 January 10:00, which ends with the step of 5 January. That step also ends the block, after both approvals are known. A report for the hold that has ended sets its bit and brings nothing back.

Parameters that differ: `HOLD_DAYS = 2`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 5,000 | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, `answer_ms` never | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `settled_s` 122,400; APPROVAL 8: `state` 0, `response` 6 |
| 2 Jan 09:30 | `ADVICE` account 0, request 1, 5,000 | dropped |
| **2 Jan 10:00** | **state** | APPROVAL 8: `state` 1, `settled_s` 208,800; AUTH 1: `open_to_buy` 90,000 |
| **4 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `response` 12, `hold` 0, `flags` 0, `settled_s` 345,600; APPROVAL 8: `state` 1, `hold` 5,000; AUTH 1: `open_to_buy` 95,000 |
| **5 Jan 00:00** | **state** | APPROVAL 8: `state` 4, `flags` 0, `settled_s` 432,000; AUTH 1: `open_to_buy` 100,000, `standin_block` 0; WORLD 0: `standin_breaks` 0 |
| 5 Jan 09:30 | `ADVICE` account 0, request 0, 5,000 | dropped |
| **5 Jan 10:00** | **state** | APPROVAL 7: `state` 4, `legs` 5, `hold` 0, `settled_s` 345,600 |

### S114. A clearing after each of the three outcomes

Known by a late yes: no mark. Not yet reported: posted in full, `NO_APPROVAL`. Refused by the network: posted in full on an approval that stays `DECLINED`, `NO_APPROVAL`. The account owes `5,000 + 5,000 + 25,000 = 35,000`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 5,000 | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 25,000, `answer_ms` 9,000 | dropped |
| 1 Jan 09:32:09 | `LATE_ANSWER` account 0, request 2, 25,000 | dropped |
| 1 Jan 12:30 | `CLEARING` account 0, request 0, 5,000 | dropped |
| 1 Jan 12:31 | `CLEARING` account 0, request 1, 5,000 | dropped |
| 1 Jan 12:32 | `CLEARING` account 0, request 2, 25,000 | dropped |
| **1 Jan 13:00** | **state** | APPROVAL 7: `state` 2, `response` 12, `flags` 0, `hold` 0; APPROVAL 8: `state` 2, `response` 6, `flags` 1; APPROVAL 9: `state` 3, `response` 7, `flags` 1, `posted` 25,000; LEDGER 3: `posted_balance` 35,000, `confirmed_holds` 0; AUTH 1: `open_to_buy` 65,000 |

### S115. A late yes whose record leg is missing

10,000 is reserved in the window. At the step no amount is recorded, so the comparison of the window finds 10,000 beside 0, and the approval waits as any approval without its record leg does. When the leg comes the hold opens, with a term from that step.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 10,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 10,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 12, `legs` 0, `hold` 0; AUTH 1: `open_to_buy` 100,000; WORLD 0: `recon_breaks` 1 |
| 1 Jan 10:30 | `AUTH_RECORD` account 0, request 0, 10,000, `answer_ms` 9,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `hold` 10,000, `settled_s` 126,000; AUTH 1: `open_to_buy` 90,000 |

### S116. An answer in time beyond the log marks the block

Request 16 finds no entry, so the shop hears nothing. The network sees an answer in time to a number it had not seen, and the block ends at midnight.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 1,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | request: account 0, request 16, 1,000, `answer_ms` 0 | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `decision_log` `0x6`, `standin_block` 5, `standin_count` 1, `network_next` 17 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_block` 0, `standin_count` 0 |

## Records and parameters that are refused

### S117. Malformed late answers

Merchant, category and issuer are 0 in this example. Each row after the first changes one thing in a good record.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `LATE_ANSWER`, `domain_id` 1, `account_slot` 1, `approval_slot` 7, amount 100 | dropped |
| 1 Jan 09:30 | record byte 80 is 1 | dropped |
| 1 Jan 09:30 | `domain_id` 7, an APPROVAL slot | dead letter, reason 11 |
| 1 Jan 09:30 | `domain_id` 3, a LEDGER slot | dead letter, reason 11 |
| 1 Jan 09:30 | `domain_id` 2, another account | dead letter, reason 11 |
| 1 Jan 09:30 | `account_slot` 2, another account | dead letter, reason 11 |
| 1 Jan 09:30 | `approval_slot` 27, another account | dead letter, reason 11 |
| 1 Jan 09:30 | `approval_slot` 6, a STATEMENT slot | dead letter, reason 11 |
| 1 Jan 09:30 | amount 0, as the answer to an extension for 0 has it (`LIFE-218`) | dropped |
| 1 Jan 09:30 | amount 100,000,000 | dead letter, reason 11 |
| 1 Jan 09:30 | record byte 32 is 1 | dead letter, reason 11 |
| 1 Jan 09:30 | record byte 84 is 1 | dead letter, reason 11 |
| 1 Jan 09:30 | record byte 127 is 1 | dead letter, reason 11 |
| 1 Jan 09:30 | without `CRC_PRESENT` | dead letter, reason 11 |
| 1 Jan 09:30 | stamped `END_NS` | dead letter, reason 11 |
| 1 Jan 09:30 | `domain_id` 219, which is `slot_count` | dead letter, reason 8 |
| 1 Jan 09:30 | `category_code` 8 | dead letter, reason 11 |
| 1 Jan 09:30 | `category_code` 16 | dead letter, reason 11 |
| 1 Jan 09:30 | `category_code` 18 | dead letter, reason 11 |
| **1 Jan 09:30** | **state** | AUTH 1: `decision_log` `0x0`, `holds_window` 0, `window_next` 0; egress so far: nothing |

### S118. A late answer under rules version 6

Parameters that differ: `R = 6`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000 | dead letter, reason 11 |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 15,000 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 20,000 |
| **2 Jan 00:00** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0; WORLD 0: `standin_breaks` 0; LEDGER 3: `block_first` 0 |

### S119. Run parameters

With the other parameters of this file:

| Value | Run |
|---|---|
| `STANDIN_DAY_COUNT = 0` | accepted |
| `STANDIN_DAY_COUNT = 9` | refused |
| `STANDIN_DAY2_COUNT = 5` | accepted |
| `STANDIN_DAY2_COUNT = 4` | refused |
| `STANDIN_DAY2_COUNT = 9` | refused |
| `STANDIN_DAY4_COUNT = 31` | accepted |
| `STANDIN_DAY4_COUNT = 32` | refused |
| `STANDIN_DAY_COUNT = 31`, `STANDIN_DAY2_COUNT = 31`, `STANDIN_DAY3_COUNT = 31`, `STANDIN_DAY4_COUNT = 31` | accepted |
| `STANDIN_DAY_COUNT = 32`, `STANDIN_DAY2_COUNT = 32`, `STANDIN_DAY3_COUNT = 32`, `STANDIN_DAY4_COUNT = 32` | refused |
| `STANDIN_DAY_SUM = 75,000` | accepted |
| `STANDIN_DAY_SUM = 75,001` | refused |
| `STANDIN_DAY2_SUM = 49,999` | refused |
| `STANDIN_DAY3_SUM = 74,999` | refused |
| `STANDIN_DAY4_SUM = 74,999` | refused |
| `STANDIN_DAY4_SUM = 99,999,999` | accepted |
| `STANDIN_DAY4_SUM = 100,000,000` | refused |
| `R = 25` | refused |
| `R = 19` | refused |
| `R = 6`, `STANDIN_DAY_COUNT = 255`, `STANDIN_DAY2_COUNT = 1`, `STANDIN_DAY4_SUM = 0`, the last two handed over other than by a manifest | accepted; the values of days 2 to 4 are not read |

### S120. Known bytes

`LATE_ANSWER` of account 0, request 0, 20,000 cents, `answer_ms` 9,000, `sequence_id` 1,010, 1 January 09:30:09 (`timestamp_ns` 1,830,331,809,000,000,000), merchant 77, category 5411, issuer 1. `record_crc32` is `0x40B0FD5C`.

```
f203000000000000000a8b3015a56619
01000000110001a0204e000000000000
00000000000000005cfdb04001000000
00000000000000000000000000000000
01000000070000004d00000023150100
28230000000000000000000000000000
00000000000000000000000000000000   (twice)
```

### S121. Lines of a version 17 manifest

With the default values, the thirteen lines that version 12 does not have, each group directly after the line named first:

```
standin_day_count = 5
standin_day2_sum = 75000
standin_day3_sum = 75000
standin_day4_sum = 75000
standin_day2_count = 8
standin_day3_count = 8
standin_day4_count = 8

advice_delay_max_s = 3600
late_answer_lost_permille = 50
advice_lost_permille = 50

records_advice = 0
records_late_answer = 0

advices_beyond_range = 0
advices_lost = 0
late_answers = 0
late_answers_beyond_range = 0
late_answers_lost = 0
```

The blank lines stand for the lines between; a manifest has none. The counts are those of a stream with no late request.

| Manifest | Reader |
|---|---|
| `rules_version = 17`, the lines of version 12 and these thirteen | accepted |
| the same with `standin_day4_count = 31` | accepted |
| the same with `standin_day4_count = 32` | refused, exit code 65 |
| the same with `standin_day_count = 9` | refused, exit code 65 |
| the same with `standin_day2_sum = 49999` | refused, exit code 65 |
| the same with `outage_max_s = 432000` | accepted |
| the same with `outage_max_s = 432001` | refused, exit code 65 |
| the same with `advice_lost_permille = 1001` | refused, exit code 65 |
| the same without `standin_day3_sum` | refused, exit code 65 |
| the same without `records_late_answer` | refused, exit code 65 |
| the same with `late_answers` before `advices_lost` | refused, exit code 65 |
| `rules_version = 17` and the lines of version 12 only | refused, exit code 65 |
| `rules_version = 12`, the lines of version 12 and `records_late_answer = 0` at its place | refused, exit code 65 |
| `rules_version = 12` and the lines of version 12 | accepted |

## A late answer at the edges, and a record leg after the end of a block

### S122. A late answer on an account over its limit

The first purchase is known by its report and takes the account 10,000 over its limit at 10:00: `10,000 − 20,000 = −10,000` is left. The late answer to request 1 asks for 5,000 of that, and a second one for 1 cent. Both are a no. A program that reads the credit left without its sign finds a very large number and says yes.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 10,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 10:30 | request: account 0, request 1, 5,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 10:30:09 | `LATE_ANSWER` account 0, request 1, 5,000 | dropped |
| 1 Jan 10:30:10 | `LATE_ANSWER` account 0, request 1, 1 | dropped |
| **1 Jan 10:30:10** | **state** | AUTH 1: `open_to_buy` −10,000, `decision_log` `0x6`, `holds_window` 0, `standin_sum` 25,000, `standin_count` 2, `standin_block` 1 |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `hold` 20,000; APPROVAL 8: `state` 0, `response` 6, `hold` 0; WORLD 0: `recon_breaks` 0 |

### S123. The last entry of the log, and the first request beyond it

Request 0 is late, requests 1 to 14 are answered in time, requests 15 and 16 are late. The log holds sixteen entries, so request 15 has the last one and request 16 has none. The late answer to request 16 changes nothing. It must not reach entry `16 − 16 = 0`, which is a 6 and belongs to request 0. The late answer to request 15 is a yes, and `14 × 100 + 100 = 1,500` is reserved.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:31 | fourteen requests, 1 to 14: account 0, 100 each, `answer_ms` 0 | **emitted**, each |
| 1 Jan 09:32 | request: account 0, request 15, 100, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:33 | request: account 0, request 16, 5,000, `answer_ms` 9,000 | dropped |
| 1 Jan 09:34 | `LATE_ANSWER` account 0, request 16, 5,000 | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `decision_log` `0x6111111111111116`, `holds_window` 1,400, `standin_sum` 5,200, `standin_count` 3, `standin_block` 5 |
| 1 Jan 09:35 | `LATE_ANSWER` account 0, request 15, 100 | dropped |
| **1 Jan 09:35** | **state** | AUTH 1: `decision_log` `0xc111111111111116`, `holds_window` 1,500 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 6; APPROVAL 22: `state` 1, `response` 12, `hold` 100; APPROVAL 23: `state` 3, `response` 15, `hold` 0; AUTH 1: `open_to_buy` 98,500; WORLD 0: `recon_breaks` 0 |

### S124. A late answer that states an answer time of 0

`answer_ms` of a late answer is not read (`STANDIN-111`). It is a yes like any other.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 20,000, `answer_ms` 0 | dropped |
| **1 Jan 09:30:09** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 20,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |

### S125. A late answer stamped before the last step

The record stands behind the request in the stream and carries a time of before the TICK of 10:00. Its place counts and its timestamp does not: the entry of request 0 is in the open window, and the late answer is a yes.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 10:06 | request: account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:54 | `LATE_ANSWER` account 0, request 0, 20,000 | dropped |
| **1 Jan 10:06** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 20,000 |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `hold` 20,000; AUTH 1: `open_to_buy` 30,000 |

### S126. A late yes above the request and above the network's greatest amount

The network approved 5,000. The late answer names 25,000, which is more than the request and more than the 20,000 that the network may approve at once. Neither is a bound on the issuer, which has 50,000 left: a yes, and 25,000 is reserved. So 25,001 for the next request is one cent too much. The step makes the hold of the recorded 5,000 and counts one break.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:30:09 | `LATE_ANSWER` account 0, request 0, 25,000 | dropped |
| 1 Jan 09:40 | request: account 0, request 1, 25,001, `answer_ms` 0 | dropped |
| **1 Jan 09:40** | **state** | AUTH 1: `decision_log` `0x2c`, `holds_window` 25,000 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 12, `hold` 5,000; AUTH 1: `open_to_buy` 45,000; WORLD 0: `recon_breaks` 1 |

### S127. A record leg that comes after the end of the block

The report reaches the issuer, the record leg does not. The answer in time at 12:30 marks the block, and the step of midnight ends it. The issuer knows of the approval, and its recorded amount is 0 at that step: one approval on each side, 20,000 and 0, one break. The record leg comes at 01:30 on the next day. It mends the approval, whose hold opens at 02:00, and not the break. A judge of `standin_breaks` has to take the amounts as they stood at midnight (`STANDIN-162`): with the 20,000 that are recorded later the two sides would seem to agree.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` 9,000 | **emitted** |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 20,000 | dropped |
| 1 Jan 12:30 | request: account 0, request 1, 1, `answer_ms` 0 | **emitted** |
| **2 Jan 00:00** | **state** | APPROVAL 7: `state` 0, `response` 6, `legs` 4, `request_amount` 0, `flags` 0; AUTH 1: `standin_sum` 0, `standin_block` 0; WORLD 0: `standin_breaks` 1 |
| 2 Jan 01:30 | `AUTH_RECORD` account 0, request 0, 20,000, `answer_ms` 9,000 | dropped |
| **2 Jan 01:30** | **state** | APPROVAL 7: `state` 0, `legs` 5, `request_amount` 20,000; WORLD 0: `standin_breaks` 1 |
| **2 Jan 02:00** | **state** | APPROVAL 7: `state` 1, `hold` 20,000, `flags` 0; AUTH 1: `open_to_buy` 29,999; WORLD 0: `standin_breaks` 1 |

## The examples of version 6 at version 17

The streams of `stand-in-examples.md` that name no version, S01 to S42, S46 to S65 and S67 to S72, played with `R = 17` and the parameters of this file, their own differing parameters kept. Where S42 names slot 47 as `slot_count`, the slot is 219 here. A `PAYMENT` is addressed to the place of its number. Every record has the outcome printed there and every state row holds as printed, except for what this table and the one after it name. Fields that a row there does not list, among them `standin_block`, are not compared.

| Example | When | Outcome or state at version 17 | Why |
|---|---|---|---|
| S11 | 2 Jan 00:00 | AUTH 1: `standin_sum` 40,000, `standin_count` 2 | day 2 of the block |
| S11 | 2 Jan 00:00, second | AUTH 1: `standin_sum` 60,000, `standin_count` 3 | `40,000 + 20,000 <= 75,000` |
| S12 | 2 Jan 00:00 | AUTH 1: `standin_sum` 40,000, `standin_count` 2 | day 2 of the block |
| S13 | 2 Jan 01:00 | AUTH 1: `standin_sum` 40,000, `standin_count` 2 | the late step moves the block to day 2 |
| S13 | 2 Jan 01:30 | AUTH 1: `standin_sum` 60,000, `standin_count` 3 | `40,000 + 20,000 <= 75,000` |
| S25 | 2 Jan 00:00 | AUTH 1: `standin_sum` 15,000, `standin_count` 1 | day 2 of the block |
| S35 | 1 Jan 10:00 | APPROVAL 7: `state` 0, `hold` 0; LEDGER 3: `confirmed_holds` 0 | the report names 99,999,999 and 15,000 is recorded |
| S39 | 1 Jan 10:00 | APPROVAL 7: `state` 0, `hold` 0 | the report names 15,000 and 16,000 is recorded |
| S40 | 2 Jan 00:00 | AUTH 1: `standin_sum` 35,000, `standin_count` 2 | day 2 of the block; the cycle close does not end it |
| S46 | 2 Jan 01:00 | AUTH 1: `standin_sum` 1,000, `standin_count` 1 | the late step moves the block to day 2 |
| S46 | 2 Jan 02:00 | AUTH 1: `standin_sum` 2,000, `standin_count` 2 | day 2 allows eight |
| S47 | 2 Jan 00:00 | AUTH 1: `standin_count` 1 | day 2 of the block |
| S47 | 2 Jan 01:00 | AUTH 1: `standin_sum` 2,000, `standin_count` 2 | day 2 allows eight |
| S59 | 4 Jan 00:00 | APPROVAL 7: `flags` 32 | the answer in time ended the block on 2 January, and no report had come |
| S59 | 10 Jan 13:00 | APPROVAL 7: `flags` 33 | `32 + 1` |
| S60 | 9 Jan 00:00 | APPROVAL 7: `flags` 32 | the block ended on 5 January, and the report came on the 6th |
| S62 | 2 Feb 00:00 | APPROVAL 10: `flags` 32 | the block ended on 5 January without a report |
| S67 | 2 Jan 00:00 | AUTH 1: `standin_sum` 1,000, `standin_count` 1 | day 2 of the block |
| S68 | 2 Jan 00:00 | AUTH 1: `standin_sum` 20,000, `standin_count` 1; AUTH 2: `standin_sum` 15,000, `standin_count` 1; AUTH 3: `standin_sum` 10,000, `standin_count` 1 | day 2 of three blocks |
| S71 | 2 Jan 00:00 | AUTH 1: `standin_sum` 15,000 | day 2 of the block |

**What version 10 asks for.** Each request of the older examples reads the chip here too and carries the correct value for it, but for those that S42 leaves malformed.

**What version 7 adds.** A clearing of these examples is one final part, so bit 3 of `legs` stands beside bit 1. These values are larger by 8, and two records of S42 are accepted:

| Example | When | Outcome or state at version 17 |
|---|---|---|
| S27, S71 | after the clearing | APPROVAL 7: `legs` 11 |
| S29, S30, S61, S63, S69, S72 | after the clearing | APPROVAL 7: `legs` 15 |
| S49 | 1 Jan 11:00 | APPROVAL 23: `legs` 15 |
| S52 | 1 Jan 10:00 | APPROVAL 7: `legs` 14 |
| S42 | 1 Jan 09:30, `category_code` 8 | dropped: a `REVERSAL` with the same fields |
| S42 | 1 Jan 09:30, a `CLEARING` with record byte 80 = 1 | dropped: part 1 |
| S42 | 1 Jan 09:30, the state | APPROVAL 7: `legs` `4 + 32 + 2 + 8 = 46` |

**What version 13 adds.** An `ADVICE` can have the amount 0 (`LIFE-217`). The one of S42, 1 Jan 09:30, is dropped and not dead-lettered. It names APPROVAL 7, whose bit 2 of `legs` is set already.

**What version 8 adds.** Bit 1 of a statement's `flags` is `NO_GRACE`, at a rate of 0 too:

| Example | When | State at version 17 |
|---|---|---|
| S62 | 2 Feb 00:00 | STATEMENT 6: `flags` 3 |

**What version 15 adds.** A payment stands in the place of its number, and bytes 32 to 39 of LEDGER hold interest that returned payments added, 0 here. So `payments_window`, `payments_owed` and `payment_next` of S63 and S64 are not there, and what was paid is read at its places:

| Example | At the end |
|---|---|
| S63 | PAYMENT 63: `legs` 1, `amount` 3,000, `held` 0, `state` 1, `credited_day` 21,184; PAYMENT 64: `legs` 1, `amount` 4,000, `held` 0, `state` 1, `credited_day` 21,184 |
| S64 | PAYMENT 63: `legs` 1, `amount` 3,000, `held` 0, `state` 1, `credited_day` 21,184; PAYMENT 64: `legs` 1, `amount` 4,000, `held` 0, `state` 1, `credited_day` 21,184 |

S43 to S45 and S66 are about version 5, parameters, bytes and manifest lines; S118 to S121 are their counterparts here.
