---
parent: card-year
prefix: NC-GYM-CARD-ENGINE
---

# engine — The Card Year on nanocrick (`NC-GYM-CARD-ENGINE`)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Depends on: `NC-GYM-CARD-RULES` (records, slots, rules), `NC-GYM-CARD-WORLD` (stream and manifest), `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT`
Specs: `engine-specs.md`
Targets: `gym/card-year/src/ops/`, `gym/card-year/src/settle/`, `gym/card-year/src/run/`, `gym/card-year/src/limits.rs` (modules `ops`, `settle`, `run`, `limits` of package `nc-gym-card`)

## 1. Context and Design Philosophy

This leaf runs the rules of `../rules/rules-design.md` as one nanocrick pipeline. It decides which operator performs which part of intake, which slot bytes each one owns, how settlement runs inside the engine's tick handler, how the pipeline is assembled, how a run is tied to its stream so that a savepoint is never resumed over another one, and what a finished run must show. What a record means is the rules leaf's; when this document and the rules differ, the rules hold.

- **Public API only.** The card year uses the published interface of the nanocrick crates and changes nothing in `crates/`. What it lacks is listed in §8.
- **The contract, not the implementation.** The engine lets a release build reach other slots through `apply_batch(&StateTable)`, read bytes an operator does not own and rewrite a record. The operators do none of these (`NC-CORE-RT-013`, `NC-CORE-RT-038`; purity contract, `abi-design.md` §9).
- **Nothing outside the table matters.** Operators and the handler hold run constants. Any other memory is scratch that a restart may lose. Version 21 has one exception, the list of card numbers, and a savepoint counts it as it counts the sinks (§25.1).

## 2. Pipeline

```
FileSource ─► host validation ─► card.edge ─► card.network ─► (card.limit) ─► card.issuer ─► egress.bin
 ingress.bin        │                │                                 │
                    └── dlq.bin ◄────┘                        slot table ◄──► settlement (TickHandler)
                                                                   │
                                                              CHECKPOINT ─► sp.a / sp.b
```

| Builder call | Value |
|---|---|
| `layout`, `profile` | `0xA0`, `0x8020` |
| `slot_count` | the id plan's (`rules-design.md` §2.4) |
| `operators` | at `R <= 4` `[card.edge, card.network, card.issuer]`, at chain indexes 0, 1, 2; at `R >= 5` `[card.edge, card.network, card.limit, card.issuer]`, at 0 to 3 |
| `partition` | any composition of the number of operators: of 3 `3`, `2,1`, `1,2`, `1,1,1`; of 4 `4`, `3,1`, `2,2`, `1,3`, `2,1,1`, `1,2,1`, `1,1,2`, `1,1,1,1` (`NC-GYM-CARD-ENGINE-RUN-210`); default one stage, `3` or `4` |
| `batch_size`, `ring_capacity`, `verify_ownership` | the caller's; the engine's defaults otherwise, which leave ownership verification off |
| `tick_handler` | `Settlement` (§4) |
| `source` | the caller's (§5.1), inside a wrapper that notes the approval slots its records address (§4.1); at `R >= 21` the resolver of §25 stands between the two |
| `sink`, `dlq`, `storage` | the caller's (§5.1) |
| `savepoint` | the caller's base path; `<dir>/sp` in a run directory (§5.3) |
| `stop_at_epoch` | the caller's; none otherwise |

`card.limit` is in the chain from version 5 on and in no other. Slot 0 is the WORLD slot (`rules-design.md` §2.4). Only settlement writes it.

**Rules versions.** One program runs every version of the rules (`rules-design.md` §1). The run parameter `R` selects one; it is a run constant like the others and comes from the manifest (§5.1). One process can be told to apply version 4 to a stream whose manifest names version 5; `R` then is 4 for everything in this section and in §3 and §4 (§5.7). Each version contains the ones before it, so "at `R >= 2`" below means in a run of version 2 or of a later one. What names no version holds for all.

| | `R = 1` | `R = 2` | `R = 3` | `R = 4` | `R = 5` | `R = 6` | `R = 7` | `R = 8` | `R = 9` | `R = 10` |
|---|---|---|---|---|---|---|---|---|---|---|
| Chain, names, masks, scratch, builder calls | three operators, by the tables of this section and of §3 | the same | the same | the same | `card.limit` stands between `card.network` and `card.issuer`; the others keep names, masks and scratch | as at 5 | as at 5 | as at 5 | as at 5 | as at 5, and `card.edge` has a scratch byte (§14.1) |
| `card.edge` | rejects `category_code` 5 and 6 | checks 5 as a `PAYMENT`, rejects 6 | as at 2 | as at 2 | as at 2, and checks 6 as a `LIMIT_SET` | as at 5, and checks 7 as an `ADVICE` and lets an answer time stand on the authorization legs | as at 6, and checks 8 as a `REVERSAL` and lets a clearing name its part (§11.1) | as at 7, and lets an opening bring a rate (§12.1) | as at 8, and checks 11 as a `REFUND` (§13.1) | as at 9, and judges how the card was presented (§14.1) |
| `card.network` | writes no slot byte | takes payments into LEDGER `32..40` | as at 2, and also takes a payment out of turn (§3.2) | as at 3 | as at 3 | as at 3, and answers a late request within limits it counts on AUTH `32..39` (§3.2) | as at 6 | as at 6 | as at 6 | as at 6 |
| `card.limit` | not in the chain | the same | the same | the same | sets limits, makes the limit test and notes its result for the issuer (§3.5) | as at 5 | as at 6 | as at 6 | as at 6 | as at 6 |
| `card.issuer` | drops `category_code` 5 and 6 and writes nothing | the same | the same | the same | the same, and declines what `card.limit` refuses | as at 5, and logs the answer of the network where there is one, and takes the advice | as at 6, and takes parts and reversals (§11.1) | as at 7, and keeps the rate of an opening (§12.1) | as at 8, and takes refunds (§13.1) | as at 9, and keeps the presentation (§14.2) |
| Settlement | neither writes a field of a later version nor lets one influence what it writes | credits payments, makes the due tests, fills the version 2 fields of a statement (§4); a version 3 field is neither written nor of influence | as at 2, but `payments_window` is 43 bits wide and the five bits above it stay as they are (§4.3); and charges the late fee when a due test fails, counts it in the minimum payment and shows it on the statement (§4.1) | as at 3, and ends the holds whose term has run out (§4.1) | as at 4, and sets `cycle_requests` to 0 at a cycle close (§4.3) | as at 5, but an approval by the network waits for its advice, and a step that closes a day sets two counters on AUTH to 0 (§4.3) | as at 6, but posts part by part and releases what is left or taken back (§11.2) | as at 7, and adds up the balance of each closed day and charges interest at a cycle close (§12.2) | as at 8, and credits the refunds that wait and notes the cycle of each posting (§13.2) | as at 9 |

At `R = 1` a run is therefore the run of a program that knows version 1 alone: the same images, sinks and export. Two groups of lines hold this; the ids have the prefix `NC-GYM-CARD-ENGINE-`. Lines that name no version, or only one below which they hold, bind a version 1 run as they bind any other: `OPS-001` to `OPS-037` for the declarations and the kinds 1 to 4, `TICK-001` to `TICK-009` and `TICK-011` to `TICK-017` for settlement, and the `RUN` lines on assembly and constants. Lines that keep version 2 out are `OPS-038`, `OPS-040`, `OPS-042` and `OPS-043` for `category_code` 5, `TICK-010` and `TICK-019` for the version 2 fields, and `RUN-143`, which gives the run its version. In the same way `TICK-018` and `TICK-025` keep version 3 out of a version 2 run. The proof leaf compares the printed output of the fixture `golden` at `R = 1`, and of the fixture `payments` at `R = 2`, with committed files (`NC-GYM-CARD-PROOF-638`). `RUN_TAG` is taken from a hash of the manifest's lines and stands in every tagged image, so the manifest of a version 1 stream has to keep its bytes as well, which is the world leaf's to hold.

A run of version 3 differs from one of version 2 in two places: in settlement, and in what `card.network` writes for a `PAYMENT` whose number is not the next one or a lower one that the account has had. No record kind, operator, mask, scratch byte, builder call or start check is added for it.

A run of version 4 differs from one of version 3 in settlement alone. The operators do the same at both, byte for byte, and the term of a hold reaches none of them (`NC-GYM-CARD-ENGINE-OPS-055`). Nothing is asked of the engine for it.

A run of version 5 differs from one of version 4 in all four places: one operator more, one record kind more at `card.edge`, one test more at `card.issuer`, and one field more that settlement writes (`NC-GYM-CARD-ENGINE-OPS-056`, `NC-GYM-CARD-ENGINE-OPS-057`, `NC-GYM-CARD-ENGINE-TICK-035`). `card.network` does the same at both, and `card.edge` for every other kind (`NC-GYM-CARD-ENGINE-OPS-071`, `NC-GYM-CARD-ENGINE-OPS-077`). A run whose manifest names version 4 or a lower one has the chain, the images and the sinks it has without version 5 (`NC-GYM-CARD-ENGINE-OPS-001`). Of the engine it needs one thing, that a savepoint restores under another chain, which the engine already does (§6).

A run of version 6 has the chain of version 5 (`NC-GYM-CARD-ENGINE-OPS-079`). It differs in what `card.network` does with an `AUTH_DECIDE`, in one record kind and one field that `card.edge` lets pass (`NC-GYM-CARD-ENGINE-OPS-096`, `NC-GYM-CARD-ENGINE-OPS-097`), in what `card.issuer` does with the note of the network, and in the confirm rule and the reset of settlement. `card.limit` does the same at both (`NC-GYM-CARD-ENGINE-OPS-095`). It needs nothing of the engine that version 5 does not.

A run of version 7 has the chain, names, masks and scratch of version 6. `card.edge`, `card.issuer` and settlement do more in it; §11 has all of it. The same holds of a run of version 8 beside one of version 7, with §12, of a run of version 9 beside one of version 8, with §13, and of a run of version 10 beside one of version 9, with §14.

A run of version 10 is as one of version 9, but for what §14 says: `card.edge` finds out what an authorization leg proves, rejects one that is refused and owns a scratch byte for the others, and `card.issuer` fills one byte more of an approval.

A run of version 11 is as one of version 10, but for what §15 says: two record kinds bring claims and verdicts, `card.issuer` writes them into slots of their own, and settlement credits and charges back what they decide.

A run of version 12 is as one of version 11, but for what §16 says: `card.network` and `card.issuer` own eight bytes more each, a record kind issues and ends numbers, and settlement ends those whose last month is over.

A run of version 17 is as one of version 12, but for what §21 says: a record kind brings the late answer of an issuer, `card.network` keeps the day of a block in the three high bits of a byte it owns, and settlement moves the block on and compares it at its end.

A run of version 20 is as one of version 17, but for what §24 says: `card.network` makes one test more, and settlement sets one byte of the network's and gives amounts back to a virtual card.

A run of version 21 is as one of version 12, but for what §25 says: a second wrapper around the source gives each request its account, and keeps the list it needs in a file of its own. The operators and settlement are those of version 12, but for the form that `card.edge` asks of a number.

## 3. Operators

Each operator declares ABI version 1, layout `0xA0` and profile `0x8020`. It holds only read-only run constants.

| Index | Operator | Owned slot bytes | Mask | Scratch | Verdicts |
|---|---|---|---|---|---|
| 0 | `card.edge` | none | `0x0000_0000_0000_0000` | none; at `R >= 10` byte 0 | `REJECT`, `PASS` |
| 1 | `card.network` | `32..40`; at `R >= 12` also `48..56` | `0x0000_00FF_0000_0000`; at `R >= 12` `0x00FF_00FF_0000_0000` | byte 1 | `PASS`; at `R >= 20` also `DROP` (§24.1) |
| 2, at `R >= 5` | `card.limit` | `40..48` | `0x0000_FF00_0000_0000` | byte 2 | `PASS` |
| 2; at `R >= 5` 3 | `card.issuer` | `0..32`; at `R >= 12` also `56..64` | `0x0000_0000_FFFF_FFFF`; at `R >= 12` `0xFF00_0000_FFFF_FFFF` | none | `EMIT`, `DROP` |

A mask holds for every slot of the table, whatever the slot's kind, so the masks follow the zoning that AUTH, APPROVAL and LEDGER share (`rules-design.md` §4.1). They are pairwise disjoint, which pipeline construction checks (`NC-CORE-RT-001`). At `R <= 11` bytes `48..64` belong to no operator: they are settlement's in APPROVAL and LEDGER and reserved in AUTH. Nor do `40..48` in a chain without `card.limit`. Ownership verification therefore reports any operator that writes to such bytes. At `R >= 12` the network and the issuer own eight of them each, for AUTH alone, and lines and a test hold them to that (§16.1). Bytes `0..32` of a LEDGER slot lie in the mask of `card.issuer`, which never writes them; there the guard is `NC-GYM-CARD-ENGINE-OPS-043`, not the engine's check. At version 15 no accepted record addresses a LEDGER slot, and `card.issuer` writes `0..32` of a PAYMENT slot (`NC-GYM-CARD-ENGINE-OPS-302`). In the same way bytes `40..48` of APPROVAL and LEDGER slots lie in the mask of `card.limit`, which writes on AUTH alone. Ownership verification cannot see a write to the wrong kind of slot, so a line of its own forbids it, `NC-GYM-CARD-ENGINE-OPS-064`, and the proof leaf has a test for it (`../proof/proof-design.md` §9.6).

### 3.1 `card.edge`

Applies the application checks that `rules-design.md` §3.4 lists for the run's `R` and nothing else. It returns `REJECT` when one fails and `PASS` otherwise. It reads the record and the run constants, never a slot, and at `R <= 9` it writes nothing; at `R >= 10` it writes one scratch byte, on an authorization leg that passes (§14.1). That satisfies the rule that a rejection precedes every write (`NC-CORE-ABI-053`), and it means the later operators see only well addressed legs.

The checks need no division: the block of account `a = account_slot − 1` starts at `approval(a, 0)`, and the leg is well addressed when `approval_slot` lies in the `N` slots from there.

The address of a `PAYMENT` takes two conditions, in the places the rules give them:

1. `domain_id` is a LEDGER slot, `1 + A ..= 2A` (test 4 of `rules-design.md` §3.4);
2. `account_slot + A = domain_id`, computed exactly (test 9 there), in a width that holds the sum for any `u32`. The difference `domain_id − A` is not used, since it underflows for a slot below `A`.

They are two tests in the code as well, and `card.edge` has no third one on `account_slot` alone: together the two already make it the AUTH slot of the same account. A third would hide a missing first, because it rejects whatever the first is there to reject. Each failure is a `REJECT` at index 0, so the dead letter has reason 11 and `dlq_op_index = 0`, as for every other test of §3.4.

### 3.2 `card.network`

On `AUTH_DECIDE` it compares `issuer` with the account's issuer and writes the result to `op_scratch[1]`: 1 when they agree, 2 when they do not. At `R >= 6` it does more, below. On every other record, also one of no known kind, it writes nothing. It always returns `PASS`.

At `R >= 2`, up to version 14 (§19.1), it also takes payments in. On a `PAYMENT` it does what `rules-design.md` §5.6 prescribes to `payments_window` and `payment_next` of the addressed LEDGER slot, which fill its eight bytes. Whether a payment is taken depends on these bytes and the record alone, so it reads nothing outside its mask; in a debug build a field accessor that did would panic (`NC-CORE-RT-038`). The sum of a window can exceed `2^32`, which 43 payments of the greatest amount do, so it is formed in at least the 48 bits of the field and in nothing narrower. `payments_window` wraps modulo `2^48` and `payment_next` modulo `2^16`. The second can happen only on a direct call with payment number 65,535, which `card.edge` rejects. `R >= 3` changes the first of these (below). The chain delivers only a `PAYMENT` that has passed every application check. For a direct call with another one it is specified only that the operator does not panic and writes nothing outside its mask, not what it writes inside.

At `R >= 3` the same eight bytes also hold `payments_owed`, in the bits 43 to 47 of the integer at 32, and `rules-design.md` §4.4 and §5.6 say what each payment does to them. Everything needed for that is in these bytes and the record, so the mask stays as it is and the operator keeps no state of its own. With `s = m + 1 − payment_next`, taken before `payment_next` is written:

- a payment that is taken moves the five bits up by `s` places. The place `s − 1` belongs to the number that was the highest until now and gets 0, and every place below it belongs to a number just passed over and gets 1. What leaves the five bits is gone. `s` is 65,535 at most, and from 6 on all five bits are 1 whatever they were, so the shift has to be bounded before it is made. No place stands for a number below 0 after this, because the numbers passed over start at `payment_next`;
- a payment below `payment_next` is looked up at place `payment_next − 2 − m`. Where that is 0 to 4 and its bit is 1, the amount is added and the bit cleared. For `m = payment_next − 1` there is no such place: it is always a repeat;
- `payments_window` is the low 43 bits and wraps modulo `2^43`. No stream brings it there, and a sum formed over the whole integer would carry into `payments_owed` on a damaged slot, so the two are taken apart before the sum and put together after it.

A CHECKPOINT may fall between two payments of one window. The image then holds both fields as the operator left them, and a resumed run takes the lower number out of turn as the uninterrupted one does.

It writes no slot byte on any other record, and none at all at `R = 1`, also when it is called directly with `category_code` 5. On APPROVAL it never writes any.

**The network's answer (`R >= 6`).** On `AUTH_DECIDE` it decides who answers, by `../rules/stand-in-design.md` §5.1, and leaves the result in its scratch byte:

| `op_scratch[1]` | Meaning | Lines |
|---|---|---|
| 1 | routed and in time: the issuer decides | `NC-GYM-CARD-ENGINE-OPS-080` |
| 2 | not routed | `NC-GYM-CARD-ENGINE-OPS-011` |
| 3 | the network approves | `NC-GYM-CARD-ENGINE-OPS-081` |
| 4 | the network declines | `NC-GYM-CARD-ENGINE-OPS-081` |

It writes `standin_sum`, `network_next` and `standin_count` on the AUTH slot (`NC-GYM-CARD-ENGINE-OPS-082`) and on nothing else (`NC-GYM-CARD-ENGINE-OPS-083`). It compares `domain_id` with `1 ..= A` before it writes, as `card.limit` does, because its mask covers the payments of a LEDGER slot as well (`NC-GYM-CARD-ENGINE-OPS-084`). It reads its own eight bytes and the record (`NC-GYM-CARD-ENGINE-OPS-085`), so it cannot know whether the account is open, what it may spend or whether it has a request limit. Counters above their limits, which no stream brings about, end in a decline (`NC-GYM-CARD-ENGINE-OPS-086`); the sums are formed in 64 bits. Request number 65,535, which `card.edge` rejects, would wrap `network_next` to 0 on a direct call (`NC-GYM-CARD-ENGINE-OPS-087`). Payments and every other kind are handled as at `R = 5` (`NC-GYM-CARD-ENGINE-OPS-088`).

Nothing is remembered outside the slot. The counters are in the image also when no TICK stood between the request and the CHECKPOINT (`NC-GYM-CARD-ENGINE-OPS-098`), and the first late request after a restart is answered from them (`NC-GYM-CARD-ENGINE-OPS-099`).

### 3.3 `card.issuer`

Performs all slot writes of intake on AUTH and APPROVAL.

| Kind | Does | Verdict |
|---|---|---|
| `ACCOUNT_OPEN` | `rules-design.md` §5.1 | `DROP` |
| `AUTH_DECIDE` | §5.2 and §5.3 there, taking test 1 of the decision from `op_scratch[1]` | `EMIT` when approved, else `DROP` |
| `AUTH_RECORD` | §5.4 there | `DROP` |
| `CLEARING` | §5.5 there; at `R >= 7` `../rules/approval-parts-design.md` §6 | `DROP` |
| `ADVICE` at `R >= 6` | `../rules/stand-in-design.md` §5.4 (`NC-GYM-CARD-ENGINE-OPS-092`) | `DROP` (`NC-GYM-CARD-ENGINE-OPS-093`) |
| `REVERSAL` at `R >= 7` | `../rules/approval-parts-design.md` §6 (§11.1) | `DROP` |
| `category_code` 5, `PAYMENT` at `R >= 2` | nothing | `DROP` |
| any other `category_code` | nothing | `DROP` |

Test 1 passes when `op_scratch[1]` is 1 and fails on any other value. The issuer does not look at the `issuer` field itself.

At `R >= 6` the byte says who answered (`NC-GYM-CARD-ENGINE-OPS-089`, `NC-GYM-CARD-ENGINE-OPS-090`). On 1 the issuer takes its credit decision; on 3 it logs code 6 and returns `EMIT` (`NC-GYM-CARD-ENGINE-OPS-091`); on 4 it logs code 7; on any other value it logs code 4. It looks at the byte only for a request that it logs: a number that is repeated, below `window_base` or beyond the log is dropped first. It does not look at `answer_ms` (`NC-GYM-CARD-ENGINE-OPS-094`), and it adds nothing to `holds_window` for code 6.

It reads only bytes `0..32` of the slot. A `PAYMENT` has had its whole effect in `card.network`; it ends here because `card.network` always passes a `PAYMENT` on. The row for it is the same at every version, so nothing the issuer does depends on `R`. In the pipeline `card.edge` has already rejected a record of any other kind; the last row holds for a direct call. The rules place every input of the credit decision in these bytes, including `open_to_buy`, which an opening raises by the limit and settlement sets. The issuer never needs a byte of the settlement zone, which is why a repeated leg is recognised from `legs`, `decision_log` and `window_base` alone. `window_base` is needed for a leg repeated in a later window, when the log has already been cleared.

At `R >= 5` the credit decision has the limit as its test 3 (`../rules/mid-year-rule-design.md` §5.3). The issuer takes it from `op_scratch[2]` as it takes the route from byte 1: the test passes when the byte is 1 and fails on any other value (`NC-GYM-CARD-ENGINE-OPS-069`, `NC-GYM-CARD-ENGINE-OPS-070`). A chain at `R >= 5` that lacks `card.limit` therefore declines every request it decides with code 5, and does not run on as if all were well. At `R <= 4` the issuer does not look at the byte (`NC-GYM-CARD-ENGINE-OPS-076`). It drops a `LIMIT_SET` and writes nothing for it (`NC-GYM-CARD-ENGINE-OPS-072`, `NC-GYM-CARD-ENGINE-OPS-073`).

It is the last operator, the only one that may emit. An operator added later goes between the network and the issuer, as `card.limit` does, so that index 0 keeps the right to reject, the last index the right to emit, and the network its scratch byte 1.

### 3.4 Obligations of all operators

`card.limit` has the same obligations as the other three (`NC-GYM-CARD-ENGINE-OPS-067`, `NC-GYM-CARD-ENGINE-OPS-068`).

- **No use of `OpCtx.epoch_id`.** It would make a decision depend on where CHECKPOINTs stand.
- **Record bytes are read-only** except the owned scratch byte. The egress record is the approved leg itself (`rules-design.md` §3.5).
- **`apply` only.** The default `apply_batch` is not overridden.
- **Wrapping arithmetic** (`NC-CORE-RT-030`). Every sum, difference and product that is stored in a slot field wraps in two's complement at the width of that field, in every operator. Comparisons and the bounds of range conditions are another matter: they are evaluated on exact integers, in a width that cannot overflow, as the rules require (`rules-design.md` §2.3), so a bound such as `window_base + 16` never wraps. The bounds of `rules-design.md` §2.3 keep the sums of a real run clear of a wrap; the explicit operations keep debug and release builds alike if a bound is ever wrong.
- **No panic**, whatever the slot holds and whatever record that passed the host checks arrives.
- **Nothing remembered.** What an operator does with a record depends on the record, its slot and the run constants, never on records it handled before. A restart loses nothing.
- **No allocation** per record (`NC-CORE-RT-033`), in `card.limit` neither (`NC-GYM-CARD-ENGINE-OPS-078`).

### 3.5 `card.limit`

It is in the chain at `R >= 5`. It owns bytes `40..48` and scratch byte 2, reads nothing else of a slot (`NC-GYM-CARD-ENGINE-OPS-065`), and always returns `PASS` (`NC-GYM-CARD-ENGINE-OPS-058`).

| Kind | Slot | `op_scratch[2]` |
|---|---|---|
| `LIMIT_SET` | `../rules/mid-year-rule-design.md` §4 (`NC-GYM-CARD-ENGINE-OPS-059`) | unchanged |
| `AUTH_DECIDE` | §5.2 there (`NC-GYM-CARD-ENGINE-OPS-060`) | 1 when the request is within the limit, an account without one included; 2 when it is refused (`NC-GYM-CARD-ENGINE-OPS-061`) |
| `ACCOUNT_OPEN` at `R >= 18` | `stated_day` (§22.1) | unchanged |
| any other `category_code` | nothing (`NC-GYM-CARD-ENGINE-OPS-063`) | unchanged (`NC-GYM-CARD-ENGINE-OPS-062`) |

- **AUTH alone.** The kinds that make it write are addressed to AUTH slots, which `card.edge` has checked. The operator compares `domain_id` with `1 ..= A` once more before it writes and leaves a slot of any other kind as it is, also on a direct call (`NC-GYM-CARD-ENGINE-OPS-064`). The comparison costs one branch and is the only guard that does not rest on another operator.
- **It counts requests and not approvals**, because the issuer decides after it and its bytes are not to be read. It knows a repeated leg by `limit_next`.
- **A table no stream produces.** When `cycle_requests` is above `request_limit`, the count is not below the limit, so the request is refused. Request number 65,535, which `card.edge` rejects, would wrap `limit_next` to 0 on a direct call (`NC-GYM-CARD-ENGINE-OPS-066`).
- **Nothing remembered.** A restart between two requests of a cycle loses nothing: the count is in the image also when no TICK stood between the request and the CHECKPOINT (`NC-GYM-CARD-ENGINE-OPS-074`).

At `R <= 4` a record with `category_code` 6 never comes this far. `card.edge` rejects it like any unknown kind (`NC-GYM-CARD-ENGINE-OPS-075`).

## 4. Settlement

`Settlement` implements `TickHandler`. The runtime calls it once per valid TICK, after every earlier record has passed every operator and before any later one is processed (`NC-CORE-RT-027`). It performs `rules-design.md` §6 in the order written there.

### 4.1 Finding the work

At an effective TICK the handler visits the accounts in ascending order. For each it closes the window, applies the confirm and post rules to the approvals that can be due, accumulating into the account's LEDGER slot, at `R >= 4` ends the holds whose term has run out when the step closes a day (below), and at `R >= 2` credits what `payments_window` holds. The closed days and the open-to-buy pass follow. For each closed day the due tests of all accounts come first, at `R >= 2`, each with the late fee it brings at `R >= 3`, and the cycle closes after them, in the order of `rules-design.md` §6.1. A due test reads the account's LEDGER slot and the STATEMENT slot of its last statement, and no other statement; only a failed one at `R >= 3` reads more (below). Which one is last follows from `cycles_closed` as it stands when the day is processed. A statement cut in the step becomes the last one. Its due day is at least 21 days after its cut, which is the day of the step, so no closed day of the step is its due day and no due test of the step can mark the account for it. The bounds of §4.3 are checked in a pass of their own before the first write. An ignored TICK touches slot 0 only.

**The late fee (`R >= 3`).** It is computed inside the failed due test, directly after `past_due` is set, so before any cycle close of the day and before the open-to-buy pass (`rules-design.md` §6.6). With `v` the account's `cycles_closed`, at least 1 here, the charge

- reads `minimum_due` of `statement(a, v − 1)`, which the test has just compared, and `late_fee` of `statement(a, j)` for `j` from `max(0, v − 6)` to `v − 1`. The statement that failed is the last of these, so a charge visits at most six STATEMENT slots, all cut and all of the same account, and none of them is written;
- takes the two amounts from the run constants;
- writes `cycle_late_fee` and `posted_balance` of the account's LEDGER slot. It writes no AUTH slot: the pass at the end of the step derives `open_to_buy` from the new balance.

What the requirement lines bound is the influence of the slots (`NC-GYM-CARD-ENGINE-SETTLE-080` to `NC-GYM-CARD-ENGINE-SETTLE-083`, at version 15 `NC-GYM-CARD-ENGINE-SETTLE-234` in place of the last): the fee is the same whatever any other statement holds. The number of reads follows from this design and has no line, because no output shows it.

The next cycle close copies `cycle_late_fee` into `late_fee` of the statement it cuts, computes `minimum_due` with it, and sets it to 0 on LEDGER. The due tests of a day look at one statement for each account, and only those that fail look at up to five more, so the charge adds a cost per missed minimum and none per account, day or TICK.

**Holds at their end (`R >= 4`).** An approval expires by the passage of time and not through a leg (`../rules/approval-life-design.md` §5), so no source can announce it. At an effective TICK that closes at least one day the handler therefore looks at each of the `N` approvals of each account, after the account's confirm and post rules (`NC-GYM-CARD-ENGINE-TICK-032`). It skips an approval to which the confirm or the post rule applies. Of the others it reads `state` and `settled_s`, and applies the expiry rule to those that are `OPEN` and at their end by the second of the step. At a TICK that closes no day it does not look, and nothing expires. The table it leaves is the one that the rules give for the manifest's term (`NC-GYM-CARD-ENGINE-TICK-031`, at version 15 `NC-GYM-CARD-ENGINE-TICK-181`); at `R <= 3` nothing expires at any TICK (`NC-GYM-CARD-ENGINE-TICK-034`).

- The look applies the expiry rule and no other, and it is no visit in the sense of the paragraphs below. Only a defect of the index leaves it an approval that the confirm or the post rule would change. Such an approval stays as it is in every byte, also when it is `OPEN`, has a clearing that is not posted and is past its term: expiring it would turn a clearing in time into a late one and hide the defect. A build with debug assertions stops before the look (the check on the index, below). A release build leaves the approval to the next full scan, and until then `NC-GYM-CARD-RULES-INV-016` shows it (`NC-GYM-CARD-ENGINE-SETTLE-087`).
- It needs no memory. What it decides from is the table, the TICK and the constant `HOLD_DAYS`, so a hold ends at the same step in a run that was resumed on any day of its term as in one that never stopped (`NC-GYM-CARD-ENGINE-SETTLE-088`).
- An approval that the step has just confirmed carries the step's own second in `settled_s` and is not at its end. One that the step has just posted is no longer `OPEN`.
- A `settled_s` above the step's second, which no stream produces, gives a negative difference and no expiry (`NC-GYM-CARD-ENGINE-TICK-033`). `HOLD_DAYS × 86,400` is at most 316,224,000; the difference and the comparison are formed in 64 bits.
- It costs one read of every approval slot on each closed day. The commit that follows a TICK at midnight writes and hashes the whole table (§4.4), so the look is expected to add less than the day costs already; this is not measured (`../proof/proof-design.md` §13.2). At the other TICKs of a day it costs nothing.

**Which approvals can be due.** An approval is *due* when, after the window close, the confirm or the post rule of `rules-design.md` §6.3 applies to it; for `R >= 7` §11.3 has two rules more. The expiry rule makes none due in this sense. Nearly none is: a year holds millions of approval slots, and an hour brings some hundred legs. No range of request numbers contains the due ones. An approval stays open until its clearing, days later, and a leg may address any approval at any time and leaves no trace on the account's AUTH slot. What does hold is this:

- after a settlement step no approval is due (`NC-GYM-CARD-RULES-INV-016`, claimed at clean barriers), unless a clearing of 0 cents was posted, which no accepted record carries (`NC-GYM-CARD-RULES-WIRE-073`);
- until the next step, an approval becomes due only through an `AUTH_RECORD`, a `CLEARING`, at `R >= 6` an `ADVICE` or at `R >= 7` a `REVERSAL` addressed to it, or because the step closes a window that contains its number. In version 13 a record of another number of the same purchase can do it too (§17.3).

The handler therefore visits the approvals of each account's window and the approvals that legs have addressed since they were last settled. Every other visit would find nothing to do.

An approval by the network that is not advised is not due as long as no clearing for it has come: the confirm rule does not apply to it, for as long as it waits, and it causes no scan (`NC-GYM-CARD-ENGINE-SETTLE-091`). A clearing makes it due like any other approval, because the post rule applies then. Its advice may come months after its window. The noted slot is then the only thing that leads the handler to it (`NC-GYM-CARD-ENGINE-SETTLE-090`). After a restart the first scan finds what was addressed before (`NC-GYM-CARD-ENGINE-SETTLE-092`).

**The addressed slots.** `assemble` puts a wrapper around the caller's source. For each record of a `pull` that has the `category_code` of an `AUTH_RECORD` or `CLEARING`, at `R >= 6` also of an `ADVICE` (`NC-GYM-CARD-ENGINE-SETTLE-089`) and at `R >= 7` of a `REVERSAL` (`NC-GYM-CARD-ENGINE-SETTLE-111`), and the id of an APPROVAL slot in `domain_id`, it notes that slot in a queue it shares with the handler. It judges nothing else, so slots of records that are dead-lettered later are noted as well; a visit finds them not due. When the handler runs, every record of an earlier `pull` has been processed (`NC-CORE-RT-027`, `NC-CORE-RT-084`), and the current one may hold records that stand after the TICK. An effective TICK reads all noted slots and forgets those of earlier pulls. Those of the current pull stay for the next TICK, because their legs may not have been applied yet. An ignored TICK reads and forgets nothing. No TICK is noted, so one that is dead-lettered makes no difference.

**The full scan.** The handler visits all `A × N` approvals instead

- at the first effective TICK of a process, fresh or resumed: what stood before the resume point is known from the table alone;
- when the queue was full and a slot was not noted, until every pull with such a slot has been processed;
- after a step that left an approval due;
- always, when it was made without a source (`Settlement::new`). A direct call then gives the result of the rules for any table.

The queue holds 65,536 slots, sixteen times the engine's default batch, and so does the handler's copy of it. Both are allocated once, when the pipeline is assembled. A stream without TICKs fills the queue and costs one scan at its next TICK. A batch size that lets one pull bring more slots than that turns the steps of such pulls into scans.

**What the index does not cover.** It names approvals and nothing else. Expiries need none, because every closed day looks at every approval. Payments, due tests, late fees and cycle closes need none either, because every step reads the LEDGER slot of every account, and every closed day tests every account. What they need stands in the table, so a late fee is charged alike with and without a scan, and in the first step after a restore.

**The check on the index.** In a build with debug assertions, a step that does not scan looks at every approval twice as well, and panics with the slot and the TICK's timestamp when it finds a miss. Before its first write it checks that every due approval lies in a window or was noted. At the end of the step it checks that none is due any more, so that a noted slot that was not visited stops the run in the step that missed it. The one thing a visit can leave due, a posted clearing of 0 cents, is exempt. Every test that runs a pipeline in such a build compares the index with the scan at every TICK. A release build relies on the index alone; there a missed approval would show as a violation of `NC-GYM-CARD-RULES-INV-016` at the next clean barrier and as a difference from the oracle.

### 4.2 Determinism and continuity

`NC-CORE-RT-083` requires the handler's writes to be a function of the TICK and the table. `Settlement` meets it this way:

| Input | Where it is |
|---|---|
| `S` | the TICK's `timestamp_ns`. The tick id is not used |
| the previous effective TICK, counters | WORLD slot |
| every other quantity | the slots |
| `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `C`, `RUN_TAG`, at `R >= 3` `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`, at `R >= 4` `HOLD_DAYS`, and at `R >= 6` the four parameters of stand-in, which `Settlement` does not read | constants taken from the manifest at construction (§5.1) |
| whether the year changed from version 5 to 6 | a constant too, `levels`, from the line `predecessor_rules_version` of a successor manifest; false in every other run (§5.8) |

What the handler keeps between calls is the queue of §4.1 and the mark that the next step must scan. Neither is an input: they decide which approvals are visited, a visit reads what it needs from the table, and a visit to an approval that is not due writes nothing. As long as every due approval is visited, the writes are those of a full scan, a function of the TICK and the table. That is the hint `NC-CORE-RT-083` admits, a repetition of what the stream has already said, and the requirement asks for the equality with a scan exactly where this handler gives it: for the tables its own pipeline produces. It breaks when something other than a leg or this handler changes an approval between two TICKs, when records reach the operators past the noting source, or when the engine pulls again before a TICK of the previous pull is handled.

So a handler made by `assemble` settles every due approval (`NC-GYM-CARD-ENGINE-TICK-005`) and equals a newly constructed one (`NC-GYM-CARD-ENGINE-TICK-007`) for the tables that its own ingress has produced. Handed a table from elsewhere after its first effective TICK, it could miss an approval there. A handler made by `Settlement::new` scans at every step and has no such limit.

After a restore the WORLD slot says which TICK was last, so replayed TICKs repeat the interrupted run exactly. A TICK already contained in the savepoint is never replayed, because the resume offset lies after it.

The handler writes `RUN_TAG` without comparing it with the tag it finds. Whether the table belongs to the run is settled before the pipeline starts (§5.4), when a refusal still changes nothing. In one case it looks at the tag first: where the constant `levels` is true, a tag other than `RUN_TAG` says that this TICK is the first of the second part of a changed year, and the handler levels the network's numbers before it writes the tag (§4.3). That is no judgement of the table, and the tag is an input like every slot byte.

### 4.3 What the handler may touch

It reads and writes any slot through `StateTable`; operator masks do not apply to it. By the rules it writes these bytes and no others:

| Slot | At every version | At `R >= 2` also | At `R >= 3` also | At `R >= 5` also | At `R >= 6` also |
|---|---|---|---|---|---|
| WORLD | `0..32` | — | — | — | — |
| AUTH | `2..4` (`window_base`), `8..32` except `credit_limit` | — | — | `42..44` (`cycle_requests`) | `32..36` (`standin_sum`), `38` (`standin_count`) |
| LEDGER | `0..28` | `32..38` (`payments_window`), `48..57` (`cycle_payments`, `past_due`) | `58..60` (`cycle_late_fee`) | — | — |
| STATEMENT | `0..41` | `41` (`flags`), `44..56` (`minimum_due`, `payments`) | `42..44` (`late_fee`) | — | — |
| APPROVAL | `48..64` except the reserved byte 51 | — | — | — | — |

What version 8 adds is in §12, what version 15 adds in §19.2. `R = 4` adds no byte: an expiry writes `state`, `hold` and `settled_s` of its approval and `confirmed_holds` of the account, and a late clearing the fields that every posting writes.

At `R >= 5` a cycle close also writes 0 into `cycle_requests` of the account's AUTH slot (`NC-GYM-CARD-ENGINE-TICK-035`, `NC-GYM-CARD-ENGINE-TICK-036`). It does so without reading the field: what the handler writes does not depend on bytes `40..48` of any AUTH slot, from version 18 on of `40..46` (`NC-GYM-CARD-ENGINE-TICK-037`). The field is written by an operator and by the handler, like `payments_window` and for the same reason never at the same time. Everything else a step does is what it does at `R = 4` (`NC-GYM-CARD-ENGINE-TICK-038`). At `R <= 4` the handler leaves these bytes as they are, whatever they hold. What `R >= 8` adds is in §12.2.

At `R >= 18` it also writes LEDGER `30..32` (`opening_day`), when it finds an account, and reads AUTH `46..48` for it (§22.2).

At `R >= 6` a step that closes at least one day sets `standin_sum` and `standin_count` of every AUTH slot to 0 (`NC-GYM-CARD-ENGINE-TICK-040`), and no other step touches them (`NC-GYM-CARD-ENGINE-TICK-041`). `network_next` between them is the operator's alone (`NC-GYM-CARD-ENGINE-TICK-042`), so the reset is two writes and not one of eight bytes. Byte 39 behind them is the operator's alone up to version 19 (§24.3). The handler writes no other new byte (`NC-GYM-CARD-ENGINE-TICK-043`), but for the levelling below, and reads none of these (`NC-GYM-CARD-ENGINE-TICK-044`). With an approval by the network the step follows the confirm rule of `../rules/stand-in-design.md` §6 (`NC-GYM-CARD-ENGINE-TICK-039`); without one it does what it does at `R = 5` (`NC-GYM-CARD-ENGINE-TICK-045`). At `R <= 5` it leaves the bytes `32..40` of AUTH as they are.

**The levelling** (`../rules/year-change-design.md` §5). Where `levels` is true and the WORLD slot holds another tag than `RUN_TAG`, the handler copies `window_next` to `network_next` of every AUTH slot, open or not, whether the TICK is effective or ignored (`NC-GYM-CARD-ENGINE-TICK-051`), and at no other TICK (`NC-GYM-CARD-ENGINE-TICK-052`, `NC-GYM-CARD-ENGINE-TICK-053`). It is the one write outside slot 0 at an ignored TICK, and the one write of the handler to a field that is otherwise the operator's; the two never write at the same time, because the chain is drained first. It reads `window_next`, which the step does not change, so its place in the step makes no difference, and it is written behind the bounds check of the end of this section, so a TICK that panics has levelled nothing (`NC-GYM-CARD-ENGINE-TICK-054`). It does not read `network_next`. The constant says that the run is such a year and the table says whether it has been done, so a restart before, at or after this TICK changes nothing (`NC-GYM-CARD-ENGINE-TICK-055`).

Of LEDGER `32..38` the handler writes at `R >= 3` the bits 0 to 42 alone. Byte 37 holds bits of both fields, so it is written back with its five highest bits as they were found.

No operator owns a byte of the column `R >= 3`: LEDGER `58..60` lies outside the mask of `card.network`, and no operator has a STATEMENT slot. Which pages a commit writes does not change either, since the whole table is marked after every handled TICK (§4.4).

The handler credits the whole of `payments_window`: at `R = 2` 48 bits, at `R >= 3` the lower 43. Read at `R >= 3` as 48 bits, one owed number would credit the account with `2^43` cents or more. The field is written by an operator and by the handler, but never at the same time: the runtime drains the chain before it calls the handler (`NC-CORE-RT-027`). `payment_next` stays the operator's. Settlement leaves it, so a payment repeated in a later window is still recognised. The same holds of `payments_owed` at `R >= 3`: a number stays owed across any number of steps. The handler allocates nothing, the queue included, reads no clock and performs no I/O.

Sums and differences that the handler stores wrap at the width of their field, and its comparisons are exact, as in the operators (§3.4). No call panics for any content of the table, except on two bounds that the handler asserts in every build:

- `window_base <= window_next <= N` for every account;
- `cycles_closed <= C` for every account, open or not, and whether or not its cycle day closes in this step.

In a build with debug assertions the two checks on the index (§4.1) can panic too, the first before the first write, the second at the end of the step. The second leaves a table that is wrongly settled; the engine commits nothing of it.

An account whose `cycles_closed` equals `C` and whose cycle day closes breaks no bound: its close is skipped (`NC-GYM-CARD-RULES-STMT-010`).

Payments add no bound. The due test needs `statement(a, cycles_closed − 1)`, which exists when `cycles_closed` lies in `1 ..= C`; the second bound gives the upper end, and at 0 there is no test. The test compares the whole `i64` of `cycle_payments` with the minimum; cut to 32 bits, credits of `2^32` cents would read as 0 and mark the account. The minimum payment is computed in 64 bits and is at most `MAX_AMOUNT`, so it fits its field for every balance.

The late fee adds none either. `v` is at least 1 where a due test is made and at most `C`, so the statements it reads exist. The fee is the lesser of an amount that fits in 16 bits and a minimum, so it fits its two-byte fields for any content of the table. In the minimum payment the sum `b / 100 + f` is formed in 64 bits, where it cannot overflow.

**What checks the late fee.** This leaf adds no assertion for it. The checker behind `card-year run --check-invariants` belongs to the proof leaf and reads committed images; at `R >= 3` it evaluates V24 and V25 of `rules-design.md` §7 beside the others, and they derive every fee again from the statements. For the expiry there is no assertion either; V26 to V30 judge it from committed images. The handler takes no part in that check and does not know whether it is switched on.

A broken bound must stop the run, not write into the next account's slots. At an effective TICK the handler checks both for every account before it writes a byte, slot 0 included, so a panic leaves the table as the TICK found it. The engine then ends the run with `NC-E-INVARIANT`, exit 70, and commits nothing (`NC-CORE-RT-028`).

### 4.4 Cost that follows from the design

After every handler call the runtime marks the whole table dirty, whatever the handler wrote (`NC-CORE-RT-027`). In a well-formed stream every CHECKPOINT follows a TICK, so every commit writes and hashes the full table. This is measured in `gym/card-year/RESULTS.md` and is the subject of request 3 in §8.

## 5. Running

### 5.1 Interface

These are the public items of module `run`. `Source`, `Sink`, `TickHandler`, `FileSource`, `FileSink`, `Pipeline`, `RunReport`, `StopReason`, `Storage`, `FsStorage` and `NcError` are the engine's; `Manifest` is the parsed manifest of module `world`; `RunConstants` is the value of module `wire` that holds the run constants; `Settlement` is §4.

```rust
/// How the pipeline is split and sized. `None` leaves the engine's default.
#[derive(Clone, Debug, Default)]
pub struct Topology {
    pub partition: Option<Vec<usize>>,
    pub batch_size: Option<usize>,
    pub ring_capacity: Option<usize>,
    pub verify_ownership: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub topology: Topology,
    pub stop_at_epoch: Option<u64>,
    /// The rules version this process applies. `None`: the manifest's (§5.7).
    pub apply_version: Option<u32>,
    /// Switches off two refusals of §5.7, for a comparison of changed runs.
    pub unchecked_change: bool,
}

impl Options {
    /// Step 2 of §5.4 alone: the ranges of the options. Touches nothing.
    pub fn validate(&self) -> Result<(), NcError>;
}

pub struct Seams<S, E, D, St> {
    pub source: S,
    pub egress: E,
    pub dlq: D,
    pub storage: St,
}

/// The run constants of a manifest, `R` among them. `assemble` and `check_images` obtain them here.
pub fn run_constants(manifest: &Manifest) -> Result<RunConstants, NcError>;

/// What the second part of a changed year needs of the first run: `E`, its records, its table and its sinks (§5.8).
#[derive(Clone, Debug)]
pub struct Change { /* the first manifest, the epoch, the offsets, the hashes, the image */ }

/// Reads the run in `dir` for a change to rules version `version`, or refuses it. Changes no file.
pub fn offered_change(dir: &DirLock, version: u32) -> Result<Change, NcError>;

/// Puts the first part into `dir` beside an `ingress.bin` that is there, and `manifest` last (§5.8).
pub fn install_change<St: Storage>(storage: &mut St, dir: &DirLock, change: &Change, manifest: &Manifest) -> Result<(), NcError>;

/// The same with `R` replaced by `Options::apply_version`, where the manifest's version allows it (§5.7).
pub fn applied_constants(manifest: &Manifest, options: &Options) -> Result<RunConstants, NcError>;

/// Whether the run in `dir` has committed `Options::stop_at_epoch` and nothing after it (§5.7).
pub fn stands_at_stop(dir: &Path, options: &Options) -> Result<bool, NcError>;

pub fn assemble<S, E, D, St, T, F>(
    manifest: &Manifest,
    options: &Options,
    base: &Path,
    seams: Seams<S, E, D, St>,
    wrap_tick: F,
) -> Result<Pipeline, NcError>
where
    S: Source + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
    St: Storage + Send + 'static,
    T: TickHandler,
    F: FnOnce(Settlement) -> Result<T, NcError>;

/// Steps 10 and 11 of §5.4: whether the memory and the threads of a run can be had.
pub fn check_limits(slot_count: u64, topology: &Topology) -> Result<(), NcError>;

/// What the image check found. A failed check is an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Images {
    /// Neither file exists.
    Absent,
    /// At least one file exists and none is valid.
    Invalid,
    /// At least one image is valid, and every valid one belongs to the run.
    Valid,
}

pub fn check_images<St: Storage>(
    storage: &mut St,
    base: &Path,
    manifest: &Manifest,
    ingress: &mut dyn Source,
) -> Result<Images, NcError>;

/// Creates the sink files, anew when `images` is `Absent`, and syncs `dir`.
pub fn create_sinks<St: Storage>(storage: &mut St, dir: &Path, images: Images) -> Result<(), NcError>;

/// The lock on a run directory; dropping it releases the lock.
#[derive(Debug)]
pub struct DirLock { /* private: the open file `lock` and the open directory */ }

pub fn lock_dir(dir: &Path) -> Result<DirLock, NcError>;

/// Steps 2 to 6 of §5.4: the options, the two input files, the manifest and the stream.
/// Takes no lock, creates and changes nothing, starts nothing. Returns the parsed manifest.
pub fn check_inputs(dir: &Path, options: &Options) -> Result<Manifest, NcError>;

/// The caller's wrappers around the file seams and the handler.
pub trait Wrappers {
    type Source: Source + 'static;
    type Egress: Sink + 'static;
    type Dlq: Sink + 'static;
    type Storage: Storage + Send + 'static;
    type Tick: TickHandler;
    fn source(&mut self, inner: FileSource) -> Result<Self::Source, NcError>;
    fn egress(&mut self, inner: FileSink) -> Result<Self::Egress, NcError>;
    fn dlq(&mut self, inner: FileSink) -> Result<Self::Dlq, NcError>;
    fn storage(&mut self, inner: FsStorage) -> Result<Self::Storage, NcError>;
    fn tick(&mut self, inner: Settlement) -> Result<Self::Tick, NcError>;
}

/// Wraps nothing: every method returns its argument.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWrappers;

/// Values the caller expects. `None` is not checked.
#[derive(Clone, Copy, Debug, Default)]
pub struct Expected {
    pub last_epoch: Option<u64>,
    pub egress_records: Option<u64>,
    pub dead_letters: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub report: RunReport,
    pub resume: ResumePoint,
    pub written: Written,
    pub verdict: Verdict,
}

/// The records each sink holds by the engine's count: those committed at the resume point and those of this run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    pub egress: u64,
    pub dead_letters: u64,
}

/// A run directory as a command found it, for the comparison at the command's end (§5.5).
#[derive(Clone, Debug)]
pub struct Begun { /* the path, the directory's identity, the manifest */ }

impl Begun {
    pub fn note(dir: &Path, manifest: &Manifest) -> Result<Begun, NcError>;
    pub fn check(&self, options: &Options, written: &Written) -> Result<(), NcError>;
    pub fn check_dir(&self) -> Result<(), NcError>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResumePoint {
    pub resumed: bool,
    pub epoch: u64,
    pub first_record: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    /// Never empty; one entry for each failed check, in the order of `EndCheck`.
    Fail(Vec<FailedCheck>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FailedCheck {
    pub check: EndCheck,
    pub required: EndValue,
    pub found: EndValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndCheck { Stop, RecordsRead, LastCommit, LastEpoch, EgressRecords, DeadLetters }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndValue {
    Number(u64),
    Stop(StopReason),
    /// `LastCommit` found no valid image.
    NoImage,
}

pub fn start<W: Wrappers>(
    dir: &Path,
    options: &Options,
    expected: &Expected,
    wrappers: &mut W,
) -> Result<Outcome, NcError>;
```

| Function | Does |
|---|---|
| `run_constants` | Derives the run constants from a manifest. It refuses with `CARD-E-MANIFEST` a rules version other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 and any parameter the rules refuse |
| `applied_constants` | The constants a process works with: those of `run_constants`, with `R` 4 where the options ask for it and an ordinary manifest names 5 (§5.7) |
| `offered_change`, `install_change` | The two halves of making the second directory of a changed year: read the first run, write the second directory (§5.8) |
| `stands_at_stop` | Makes steps 1 to 8 of §5.4 and says whether the newest valid image is that of `stop_at_epoch`. It starts nothing and changes no file (§5.7) |
| `assemble` | Builds the pipeline and returns it. It opens no file, checks no file and takes no lock |
| `check_images` | The image check of §5.4, step 7 |
| `create_sinks` | Creates `egress.bin` and `dlq.bin` in `dir` where they are missing, then syncs `dir`. Where an image file exists it leaves an existing sink as it is; where none does it removes the sink and creates it anew |
| `lock_dir` | Step 1 of §5.4: the directory test and the two locks |
| `Options::validate` | Step 2 of §5.4 on the options alone. It needs no directory |
| `check_inputs` | Steps 2 to 6 of §5.4, in that order, without the lock. It returns the manifest it has parsed |
| `check_limits` | Steps 10 and 11 of §5.4 for a slot count and a `Topology`. It reads and changes no file. It lies in the module `limits` |
| `start` | Runs a run directory: lock, start checks, the caller's wrappers, `assemble`, sinks, the run, the end checks |
| `Begun::note`, `Begun::check`, `Begun::check_dir` | Note a run directory before `start`, and compare it afterwards with what was noted and with what the engine wrote (§5.5) |

**The run constants have one source.** `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `LATE_FEE_FIRST`, `LATE_FEE_REPEAT`, `HOLD_DAYS`, `D`, `C` and `RUN_TAG` come only from the `Manifest`. No function takes them separately, so a run cannot decide under constants its manifest does not name. `C` is always derived from the dates (`rules-design.md` §2.1), and `slot_count` from the parameters. The manifest's own lines `statements_per_account` and `slot_count` are only compared with them, by `start` in step 4. The world leaf's reader refuses a parameter outside its accepted range, so a parsed `Manifest` holds none. The rules version is the exception: the reader accepts any number there, and `run_constants` refuses one this program has no rules for. `assemble` checks no parameter itself. It calls `run_constants` first and returns its refusal, before it calls the tick function and before the pipeline builder looks at the options, so an unknown rules version is reported ahead of a bad partition. `check_images` does the same before it looks for an image file.

**How `R` travels.** `R` is the manifest's line `rules_version`. It takes the path of the other parameters. The one way to give a process another is `Options::apply_version`, which admits 4 where an ordinary manifest names 5 and nothing else (§5.7):

| Item | Carries `R` as |
|---|---|
| `world::Manifest` | `fn rules_version(&self) -> u32`, the version of its `params.rules` |
| `wire::RunParams` | `rules_version: u32`, a field beside the other parameters |
| `wire::RunConstants` | `fn rules_version(&self) -> u32`; `RunConstants::new` refuses a value other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, naming the parameter `R` |
| `ops::chain(&RunConstants)`; `CardEdge::new`, `CardNetwork::new`, `CardLimit::new`, `CardIssuer::new` and `Settlement::new`, each of which takes a `RunConstants` | part of the constants |
| `assemble` | part of the `Manifest`, replaced by `Options::apply_version` where that is given |
| `check_images` | part of the `Manifest` alone. It does not look at the version a process applies |

**How the fee amounts travel.** They are the manifest's lines `late_fee_first` and `late_fee_repeat`, which a manifest has from version 3 on, and take the same path: the fields `late_fee_first: u32` and `late_fee_repeat: u32` of `wire::RunParams`, then `RunConstants::late_fees()`, which only `Settlement` reads. `run_constants` puts 0 in both fields for a manifest of version 1 or 2. `RunConstants::new` judges them at `R >= 3`; below that it ignores whatever they hold, and `late_fees()` is `None`, so no caller can meet an amount that is not a parameter of its run. Every value is stated in the manifest, so no default is applied here: the defaults of the rules enter when the parameters of a stream are made (`../world/world-design.md` §2.5).

**How the term of a hold travels.** `HOLD_DAYS` is the manifest's line `hold_days`, which a manifest has from version 4 on. It takes the path of the fee amounts (`NC-GYM-CARD-ENGINE-RUN-205`): the field `hold_days: u32` of `wire::RunParams`, 0 for a manifest of a lower version, then `RunConstants::hold_days()`, which only `Settlement` reads. `RunConstants::new` judges it at `R >= 4` (`NC-GYM-CARD-ENGINE-RUN-207`); below that it ignores the field (`NC-GYM-CARD-ENGINE-RUN-208`), and `hold_days()` is `None` (`NC-GYM-CARD-ENGINE-RUN-209`). A run directory whose manifest states another term belongs to another run, since the run's tag is taken from the manifest (`NC-GYM-CARD-ENGINE-RUN-206`). No default is applied here either (`../world/world-design.md` §2.6).

**Versions 5, 7 and 8** bring no run parameter of their own. **Version 13** has two, `estimate_days` and `estimate_life_days`, which travel as `hold_days` does. Limits, parts and reversals come as records. Version 9 has `F`, which travels as `refunds_per_account` (§13.4), and version 11 has `D`, the places for disputes of an account, `disputes_per_account` (§15.3). **Version 14** has `PAYOUT_DAYS` and `PAYOUT_CYCLES`, which travel as `payout_days` and `payout_cycles` (§18.4).

**How the parameters of stand-in travel.** They are the manifest's lines `standin_timer_ms`, `standin_max_amount`, `standin_day_sum` and `standin_day_count`, which a manifest has from version 6 on. They take the path of the fee amounts (`NC-GYM-CARD-ENGINE-RUN-228`): four `u32` fields of `wire::RunParams` with these names, 0 for a manifest of a lower version, then `RunConstants::standin()`, which only `CardNetwork` reads. `RunConstants::new` judges them at `R >= 6` (`NC-GYM-CARD-ENGINE-RUN-229`); below that it ignores the fields (`NC-GYM-CARD-ENGINE-RUN-230`), and `standin()` is `None` (`NC-GYM-CARD-ENGINE-RUN-231`). A run directory whose manifest states another value belongs to another run (`NC-GYM-CARD-ENGINE-RUN-232`).

**Version 15** (`../rules/payments-design.md`) has the run parameter `PLACES`, which travels as §19.4 says.

**Version 16**, that of `../rules/second-rate-design.md`, has the run parameter `OFFERS`, which travels as §20.4 says.

A `Manifest` with rules version 2 or higher always carries its payment settings, one with rules version 3 or higher also its fee amounts, one with rules version 4 or higher also its term of a hold, one with rules version 6 or higher also the parameters of stand-in, and no other does: the type `world::Rules` has no value for any other combination, and every `Manifest` has a text (`../world/world-design.md` §11, `NC-GYM-CARD-WORLD-303`). This leaf relies on both, since `RUN_TAG` is taken from a hash of that text before its last line. Two manifests of one stream under two versions therefore differ in the line `rules_version`, in the lines that only one of the two has and in the line `identity`, never in the first alone. A `Manifest` of a version without rules, which `run_constants` refuses, is one whose `params.rules` is `Rules::of(14)`, for example.

**What module `wire` provides for the versions.** `ops`, `settle`, `run`, `world` and `proof` share these items. What the module holds beside them does not depend on the version.

```rust
// consts
pub const RULES_VERSIONS: [u32; 20] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 21]; // 19 names no version
pub const REQUEST_LIMITS: RangeInclusive<i64> = 1..=65_535; // primary_value of a LIMIT_SET
pub mod response { // beside 1 to 4 and 15
    pub const DECLINED_LIMIT: u8 = 5;   // from rules version 5 on
    pub const STANDIN_APPROVED: u8 = 6; // from rules version 6 on
    pub const STANDIN_DECLINED: u8 = 7; // from rules version 6 on
}
pub const NEVER_ANSWERS: u32 = 4_294_967_295; // answer_ms of an issuer that never answers
pub const ADVICE_RECEIVED: u8 = 4;            // bit 2 of APPROVAL.legs
pub struct StandIn { pub timer_ms: u32, pub max_amount: u32, pub day_sum: u32, pub day_count: u8 }
pub const MAX_PAYMENT_NUMBER: u16 = 65_534;
pub const MINIMUM_PAYMENT_FLOOR: i64 = 2_500;  // cents
pub const MINIMUM_PAYMENT_DIVISOR: i64 = 100;  // 1% of the balance
pub const ACCOUNT_IS_PAST_DUE: u8 = 1;         // LEDGER.past_due
pub const LATE_FEE_CYCLES: u16 = 6;            // statements looked back over for a repeat fee
pub mod statement_flags { pub const PAST_DUE: u8 = 1 << 0; }
pub mod approval_state { /* 0 to 3 */ pub const EXPIRED: u8 = 4; }      // from rules version 4 on
pub mod approval_flags { /* bits 0 and 1 */ pub const AFTER_END: u8 = 1 << 2; } // from rules version 4 on

// plan
pub struct RunParams { /* the other parameters */ pub rules_version: u32, pub late_fee_first: u32, pub late_fee_repeat: u32, pub hold_days: u32 }
pub struct LateFees { pub first: u16, pub repeat: u16 } // cents
impl RunConstants {
    pub fn rules_version(&self) -> u32;
    /// The two amounts from rules version 3 on, `None` below it.
    pub fn late_fees(&self) -> Option<LateFees>;
    /// The term of a hold in days from rules version 4 on, `None` below it.
    pub fn hold_days(&self) -> Option<u32>;
}

// record
pub enum RecordKind { AccountOpen = 1, AuthDecide = 2, AuthRecord = 3, Clearing = 4, Payment = 5, LimitSet = 6, Advice = 7 }
impl RecordKind {
    /// The kinds of a rules version in code order: eleven for 17, 18, 20 and 21, ten for 12, nine for 9 and 10, eight for 7 and 8, seven for 6, six for 5, five for 2 to 4, the first four for any other number.
    pub const fn all(rules_version: u32) -> &'static [RecordKind];
    /// `None` for a code that names no kind at this version.
    pub fn from_code(category_code: u16, rules_version: u32) -> Option<RecordKind>;
}
pub fn classify(record: &WireRecord, rules_version: u32) -> RecordClass;
pub fn describe(record: &WireRecord, rules_version: u32) -> String;
/// The sealed `PAYMENT` record.
pub fn payment(
    sequence_id: u64,
    timestamp_ns: u64,
    ledger_slot: u32,
    account_slot: u32,
    payment_number: u16,
    amount: i64,
) -> WireRecord;
/// The sealed `LIMIT_SET` record.
pub fn limit_set(sequence_id: u64, timestamp_ns: u64, account_slot: u32, limit: i64) -> WireRecord;

// layout
pub trait SlotRead { /* the other widths */ fn load_u48(&self, offset: usize) -> u64; }
pub trait SlotWrite: SlotRead { /* the other widths */ fn store_u48(&mut self, offset: usize, value: u64); }
/// `account_slot: u32` at 0, `payment_number: u16` at 4, with a reader and a writer `set_…` for each.
pub struct PaymentPayload<S>(pub S);
impl<S: SlotRead> AuthSlot<S> { // beside the fields of version 1
    pub fn request_limit(&self) -> u16;  // 40, from version 5 on
    pub fn cycle_requests(&self) -> u16; // 42, from version 5 on
    pub fn limit_next(&self) -> u16;     // 44, from version 5 on
    pub fn standin_sum(&self) -> u32;    // 32, from version 6 on
    pub fn network_next(&self) -> u16;   // 36, from version 6 on
    pub fn standin_count(&self) -> u8;   // 38, from version 6 on
}
impl<S: SlotRead> LedgerSlot<S> {
    pub fn payments_window(&self, rules_version: u32) -> u64; // below 2^48; from version 3 on bits 0 to 42, below 2^43
    pub fn payments_owed(&self) -> u8; // bits 43 to 47, below 32; a field from version 3 on
    pub fn payment_next(&self) -> u16;
    pub fn cycle_payments(&self) -> i64;
    pub fn past_due(&self) -> u8;
    pub fn cycle_late_fee(&self) -> u16;
}
impl<S: SlotRead> StatementSlot<S> {
    pub fn flags(&self) -> u8;
    pub fn minimum_due(&self) -> u32;
    pub fn payments(&self) -> i64;
    pub fn late_fee(&self) -> u16;
}
pub fn fields(kind: SlotKind, rules_version: u32) -> &'static [Field];
pub fn reserved(kind: SlotKind, rules_version: u32) -> &'static [Range<usize>];
pub fn field(kind: SlotKind, name: &str, rules_version: u32) -> Option<&'static Field>;
pub fn byte_name(kind: SlotKind, offset: usize, rules_version: u32) -> Option<ByteName>;
```

- **Kinds.** Code 5 gives `Some(RecordKind::Payment)` for versions 2 to 18, 20 and 21 and `None` for any other number, code 6 `Some(RecordKind::LimitSet)` for versions 5 to 18, 20 and 21 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 18, 20 and 21 alone. What version 7 adds is in §11.4, what version 9 adds in §13.4, what version 11 adds in §15.3, what version 12 adds in §16.6, version 13 adds none, what version 14 adds in §18.4, what version 16 adds in §20, what version 17 adds in §21, what version 20 adds in §24.4; version 21 adds no kind. `Advice` is addressed to `SlotKind::Approval`, its name is `ADVICE` and its payload is read through `LegPayload`, which has the reader `answer_ms` for the authorization legs. The payload's `reserved_is_zero()` takes the kind and the version, because bytes `16..20` are reserved for an `ADVICE` at every version, for the authorization legs below version 6, and for a `CLEARING` below version 7. `LimitSet` is addressed to `SlotKind::Auth` and its name is `LIMIT_SET`. `Payment` is addressed to `SlotKind::Ledger` and its name is `PAYMENT`.
- **The six bytes at 32.** The Rust type of `payments_window` is `u64`, and its `Field::width` is 6. `set_payments_window(value: u64, rules_version: u32)` stores the low 48 bits of `value` in bytes `32..38`; from version 3 on it stores the low 43 bits and leaves the other five as they are. `set_payments_owed(value: u8)` stores the low five bits of `value` there and leaves the 43 as they are. None of them touches `payment_next` in bytes `38..40`, whoever calls it. The version is an argument, so that no caller at version 3 reads owed numbers as money by leaving it out. `load_u48` and `store_u48` touch the six bytes from `offset` and no other, so they need no more of a `SlotRef`'s mask than the field.
- **Views.** Each reader of `AuthSlot`, `LedgerSlot` and `StatementSlot` above has a writer `set_…` with an argument of the same type. The views carry all fields at every version. Which bytes a version reserves is answered by `fields`, `reserved`, `field` and `byte_name`: for any number but 2 to 18, 20 and 21 LEDGER `28..64` and STATEMENT `41..64` are reserved, and the fields of versions 2 and 3 are not listed. At version 2 LEDGER `58..60` and STATEMENT `42..44` are among the reserved bytes, from version 3 on they are the fields `cycle_late_fee` and `late_fee`. `Field` has `bits: Range<u32>`, the bits that the field takes of the little-endian integer in its bytes: all of them for every field but two. From version 3 on `fields` lists `payments_window` with the bits `0..43` and directly after it `payments_owed` with the bits `43..48`, both at offset 32 with width 6; at version 2 it lists `payments_window` alone, with `0..48`. `byte_name` gives `payments_window` for each of these six bytes at both versions, since it knows an offset and no bit. `reserved_is_zero()` exists on the three payload views alone, `AccountOpenPayload`, `LegPayload` and `PaymentPayload`. The layout of the last does not depend on the version. That of `LegPayload` does in one field (*Kinds*, above), and that of `AccountOpenPayload` in the rate, whose two bytes are reserved below version 8 (§12.3), so for these two the function takes the version. For a slot, `reserved(kind, R)` says which bytes are reserved at rules version `R`. Version 4 brings no field and no byte: all four functions answer for it as for 3. Version 5 brings three fields on AUTH: for it `fields` lists `request_limit`, `cycle_requests` and `limit_next` after `holds_window`, and AUTH `46..64` is reserved there where `40..64` is below it. Version 6 brings three more on AUTH: `fields` lists `standin_sum`, `network_next` and `standin_count` between `holds_window` and `request_limit`, and AUTH 39 and `46..64` are reserved, where `32..40` is as well at every lower number. For any number but 1 to 18, 20 and 21 the answers are those for 1. For the other kinds of slots they answer for 5 and 6 as for 4. For 7 they answer as for 6, but for the APPROVAL fields of §11.4, for 8 as for 7, but for the four fields of interest (§12.3), and for 9 as for 8, but for the REFUND slot and two fields of APPROVAL (§13.4). What they answer for 10 is in §14.4, for 12 in §16.6, for 17 in §21, for 20 in §24.4.
- **Parameters.** `RunConstants::new` returns the first refusal in the order `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `LATE_FEE_FIRST`, `LATE_FEE_REPEAT`, `HOLD_DAYS`, `STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, `STANDIN_DAY_SUM`, `STANDIN_DAY_COUNT`, `PLACES`, `OFFERS`, `RUN_TAG`, `slot_count`, the two amounts at `R >= 3` only, the term at `R >= 4` only and the four of stand-in at `R >= 6` only and `PLACES` at `R >= 15` only and `OFFERS` at `R >= 16` only; from `R = 9` on `F` stands directly after `N` (§13.4), and from `R = 11` on `D` directly after the settings of stand-in (§15.3). `RunParams::slice` has rules version 1 and 0 for the amounts and the term.

**Which one to call.** `start` is the only way a run directory is run. Simulated runs, attacks on the bare engine and tests call `assemble` with seams of their own, and `check_images` and `create_sinks` first when they want the same protection. Every pipeline is built by `assemble`, so what is attacked is what runs. A command that needs the manifest, or needs to know that a stream can run, without running it calls `check_inputs`; one that has only options calls `Options::validate`.

**Wrappers.** `Storage` has an associated file type and the pipeline builder takes its seams by value, so the wrappers are a trait with one associated type per seam. A caller implements it on whatever state its wrappers share; `NoWrappers` is for a caller that needs none. `start` calls each method once, `source`, `egress`, `dlq`, `storage` and `tick` in this order, and at `R >= 21` `storage` a second time directly after the first, for the number file (§25.6), all after every start check has passed and before the engine runs. The `FileSink`s it hands over have not yet opened their files. `tick` is called inside `assemble`, which receives a function from `Settlement` to a `TickHandler`; a caller of `assemble` without a wrapper passes `Ok`. A caller can therefore observe settlement and has no way to hand over a finished handler in its place. When a method fails, `start` returns its error as it is, the engine does not run and no sink file is created.

### 5.2 Binding a run to its stream

Restore compares `slot_count` and `profile_id`. It checks that the record before the resume offset is the CHECKPOINT of the image's epoch, unless that epoch is 0, that the ingress reaches the offset, and that each sink holds at least its committed number of records. Another stream with the same barriers passes. The card year closes the gap in three links:

1. **Stream to manifest.** The manifest holds the length and SHA-256 of the ingress file and every run parameter (`../world/world-design.md` §6).
2. **Manifest to run.** `RUN_TAG` is the first 8 bytes of the stream identity, read as a little-endian `u64`; the value 0 is replaced by 1. The stream identity is the SHA-256 of all bytes of the manifest before its last line, and that line states it (`../world/world-design.md` §6.3). The reader compares the two before anything else, so a manifest that was damaged after it was written is refused at step 4 of §5.4 and gives no tag. A manifest has one text form, so a parsed manifest determines the bytes that are hashed. The rules version and the fee amounts are among its lines, so two runs of one stream under different versions or with different amounts have different tags, and neither resumes from an image that the other has tagged. A process that applies version 4 under an ordinary manifest of version 5 works for the run of that manifest and writes its tag (§5.7). The two parts of a year with a successor manifest have a tag each (§5.8). An image committed before the first effective TICK has no tag yet and is not refused under other fee amounts; it is the same under both, because no fee amount acts before that TICK.
3. **Run to savepoint.** Settlement writes `RUN_TAG` into the WORLD slot at every TICK it handles. The tag is part of the slot region, so the savepoint's Merkle root covers it.

Once settlement has handled a TICK, effective or ignored, every later savepoint names its stream itself, wherever its files are copied. An image committed before that holds the tag 0 and is never resumed (§5.4).

Control records carry CRCs, but the host accepts one without. A CHECKPOINT damaged after the manifest was written cannot get past link 1, whether or not it still has its CRC flag.

**What the tag does not cover.** It says nothing about the sinks. Restore compares only their lengths, so a changed byte in the committed part of `egress.bin` or `dlq.bin`, or another run's file of sufficient length, is continued without an error. `start` does not look for this. The proof leaf's verification of a finished run, by its digest against a clean run and by comparison with the oracle, is what detects it.

### 5.3 The run directory

| File | Content |
|---|---|
| `ingress.bin`, `ingress.manifest` | the stream and its manifest, complete before a run starts |
| `first.manifest` | only beside a successor manifest: the manifest of the first part, byte for byte (§5.8). Beside any other manifest a file of this name means nothing |
| `sp.a`, `sp.b` | the savepoint pair |
| `egress.bin`, `dlq.bin` | the sinks |
| `numbers.bin` | at `R >= 21`, the list of card numbers (§25.4) |
| `lock` | empty; locked, like the directory itself, while a run is in progress (§5.4) |

The sinks stay beside the savepoint. `FileSink` never syncs its parent directory, and the engine syncs the savepoint's directory only when it creates or replaces an image, so sinks elsewhere could lose their names in a power cut after a savepoint has counted their records.

`../proof/proof-design.md` adds its own files to the directory and owns the command line. `start` neither reads nor writes a file the table does not name, and none of them changes what it does.

### 5.4 Start and resume

A start and a resume are the same call. `start` performs these steps in order, and the first failure decides the code name, the exit code and the message. A failure at any of them ends the start before a wrapper is called or the engine is given anything, and leaves every file as it was; the one file a refused start may add is an empty `lock`. This covers every refusal that follows from what the directory holds, those that the engine would make during its restore included (step 9).

| Step | Check | Code name (§5.6) |
|---|---|---|
| 1 | The run directory exists and is a directory | `NC-E-INPUT-MISSING` |
| | The file `lock`, where it exists, is a plain file (below) | `CARD-E-FILE-KIND` |
| | The locks on the file `lock` and on the directory itself are obtained | `CARD-E-LOCKED` |
| 2 | The options are in range, in this order: a partition of three or of four operators, a batch size in `1 ..= 2^20`, a ring capacity that is a power of two in `1 ..= 2^20`, a `stop_at_epoch` other than 0 | `NC-E-USAGE` |
| 3 | `ingress.manifest`, then `ingress.bin`, is a regular file and can be opened | `NC-E-INPUT-MISSING` when not found, `CARD-E-FILE-KIND` when no regular file |
| 4 | The world leaf's reader accepts the manifest; its rules version is 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; its lines `statements_per_account` and `slot_count` equal the values derived from its parameters | `CARD-E-MANIFEST` |
| | Beside a successor manifest `first.manifest` is there, is a manifest and is the one the successor names (§5.8) | as at step 3; `CARD-E-MANIFEST`; `CARD-E-PREDECESSOR` |
| | The manifest's version admits the version the options ask for, and a stop is given where §5.7 wants one | `CARD-E-VERSION` |
| | The partition splits the operators of the version to be applied: three up to 4, four from 5 on | `NC-E-USAGE` |
| 5 | The length and SHA-256 of `ingress.bin` equal the manifest's | `CARD-E-INGRESS-MISMATCH` |
| 6 | `ingress.bin` is a whole number of records, at least two, and the `status_flag`s of the last two are CHECKPOINT and END_OF_STREAM | `CARD-E-STREAM-END` |
| | Under a successor manifest the stream begins with the records of the first part and has the TICK that §5.8 wants | `CARD-E-PREDECESSOR` |
| | Where another version than the manifest's is to be applied, the stream allows it up to `stop_at_epoch` (§5.7) | `CARD-E-VERSION` |
| 7 | Each of `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` and `dlq.bin` that exists is a plain file (below) | `CARD-E-FILE-KIND` |
| | Every valid savepoint image belongs to this run (below) | `CARD-E-IMAGE-FOREIGN` or `CARD-E-IMAGE-UNTAGGED` |
| | Under a successor manifest an image file exists, and the image of `E`, where one is there, is that of a closed barrier when the year changes from 5 to 6 (§5.8) | `CARD-E-PREDECESSOR` |
| 8 | When at least one image is valid, `egress.bin` and `dlq.bin` exist | `CARD-E-SINK-MISSING` |
| | Under a successor manifest both begin with what the first part wrote (§5.8) | `CARD-E-PREDECESSOR` |
| 9 | The engine's restore will succeed (below) | the engine's |
| 10 | The memory the run needs can be reserved (below) | `CARD-E-MEMORY` |
| 11 | The threads the run needs can be started (below) | `CARD-E-THREADS` |

At `R >= 21` the steps 7, 8 and 9 look at `numbers.bin` as well (§25.4).

A file operation that fails at any step for another reason than those in the table ends the start with `NC-E-IO`. A directory at the path of `ingress.manifest` or `ingress.bin` is a failure to open that file: it gives `NC-E-IO` at step 3, before the manifest is judged.

**Plain files.** The engine opens files by their names, and a name can stand for something other than a file of this run. A FIFO without a writer holds the program for ever; a symbolic link or a second name leads its writes into a file that belongs to something else, the ingress for example. So every file is judged by its kind before it is opened:

- A file that a run only reads, `ingress.manifest` and `ingress.bin`, must be a regular file once symbolic links are followed. It may have more names than one: the kill runs and `compare` of the proof leaf share the ingress by a hard link.
- A file that a run writes, `lock`, the six of step 7 and at `R >= 21` `numbers.bin`, must itself be a regular file, not a symbolic link, dangling or not, and must have no second name. Such a file is called *plain*.

Anything else is refused with `CARD-E-FILE-KIND`, and the message names the file and what is wrong with it. A symbolic link at the name of a written file is refused whatever it leads to: a file, a directory, nothing or itself. A directory at one of these names, and a path that cannot be looked at, is a failed file operation and gives `NC-E-IO`; so does a link at the name of an input that leads back to itself, because there links are followed. A file that is replaced between this check and its opening is not caught.

**One directory from beginning to end.** The path a caller gives may lead through symbolic links, and a link can be turned to another directory at any time. `start` therefore resolves the path once, before it takes the lock, and reaches every file through the resolved path: the lock, the inputs, the images, the sinks and the files of the end checks. A link turned later changes nothing for this run. A path that cannot be resolved because nothing stands there gives the error of step 1.

**What the start checks hold for.** They hold for a run directory that no other program changes while `start` holds its lock. The lock is advisory: it keeps out every program that takes it, which is every `start` and every caller of `lock_dir`, and no other. The checks look at files that are opened again afterwards. `start` hashes `ingress.bin` in step 5 and opens it by its path once more for the run; the engine opens the images by their path when it restores. A program that puts another stream or other images in their place between the check and that second opening has its files used unchecked, and one that renames the directory itself takes the resolved path away from under the run. No check finds this at the start. `Begun::check` finds part of it at the end (§5.5), and the digest of the finished run, compared with that of a clean run, shows a wrong result.

**The input checks (steps 2 to 6).** `start` makes step 2 with `Options::validate` and steps 2 to 6 with `check_inputs`, so a command that calls either gets the code name, the exit code and the order of `start`. `check_inputs` does not depend on the lock: it only reads, and it answers also while a run holds the directory. A caller that acts on the answer, by removing files for example, takes the lock first with `lock_dir`. Called without step 1, `check_inputs` meets a path that does not exist or is no directory at step 3, after the options, and gives it the same error as step 1. `start` repeats the checks whatever its caller has checked before.

**The lock.** The engine takes none. Two processes on one directory each append to the sinks and count only their own records, and the damage can outlast both. `lock_dir` opens `lock`, creating it if missing, and calls `std::fs::File::try_lock`, which on Linux is an exclusive, non-blocking `flock`. It then opens the directory itself and locks it in the same way. The lock on the file alone would not be enough: when some other program removes `lock` during a run, the next `lock_dir` creates a new file of that name, and a lock on it says nothing about the old one. The directory remains the same whatever happens to the names in it. The file stays in use because its lock can be seen and taken by a program that knows the run directory only by its files. A `DirLock` holds both locks. On a file system that cannot lock a directory, `lock_dir` ends with `NC-E-IO` and nothing is run. Such a lock belongs to the open handle: while a `DirLock` exists, every other attempt fails, from another process or from this one. `start` holds its `DirLock` until it returns or a panic unwinds through it, and either releases the lock. The kernel releases the lock when the process dies, so a kill leaves nothing to clean up. Nothing is written to the file, and it is never removed. Code that changes a run directory without running it takes the lock through the same function and drops it before it calls `start`.

**The end of the stream (step 6).** The engine never commits at the end of the input. Records after the last CHECKPOINT would reach egress and no savepoint. The rules define the outcome of such a stream, and `assemble` runs it; `start` refuses it, because its export would not cover its egress. The step looks at `status_flag` alone. A last CHECKPOINT that the host rejects is found at the end of the run (§5.5).

**The images (step 7).** `check_images` first reads every byte of each existing image file once, `sp.a` then `sp.b`, through one `open` per file of the `Storage` it is given. A read that fails for another reason than a missing file ends the check with `NC-E-IO`, whatever the other image holds. It validates the bytes with `savepoint::validate_bytes` and takes slot 0 from the same bytes. It then judges `sp.a` completely and after it `sp.b`, each valid image in this order; the first failure decides:

1. `slot_count` and profile are this run's, `slot_count` being the value derived from the manifest's parameters;
2. `epoch_id` is not 0;
3. `ingress_record_offset` is not 0, the given `Source` yields a record at `ingress_record_offset − 1`, and that record's `timestamp_ns` is the header's `barrier_timestamp_ns`;
4. `WORLD.run_tag` is `RUN_TAG`. Under a successor manifest one image of another run is admitted, and an image of its epoch or a lower one is never this run's own (§5.8).

A failure of 1, 2 or 3, or a tag other than `RUN_TAG` and 0, is `CARD-E-IMAGE-FOREIGN`; the tag 0 is `CARD-E-IMAGE-UNTAGGED`. A source reports the end of the ingress by yielding no record or by answering `seek` or `pull` with `NC-E-INPUT-TRUNCATED`. Both mean that the barrier record does not exist, so the image is foreign. Any other failure of the source gives `NC-E-IO`. The record of `sp.b` is read only when `sp.a` has passed, so a source that would fail there does not hide an error of `sp.a`.

**An image of epoch 0 is foreign.** The host commits only a CHECKPOINT whose `sequence_id` is above the last epoch, which is 0 at the beginning, so the first commit of any run is epoch 1 or later and no run of this program writes epoch 0. The image can still be valid in the engine's sense. Restore would then skip its test of the barrier record and resume at whatever offset the header names, and the resume point would say that nothing was resumed.

The memory for an image file is reserved before the file is read. A file larger than the memory that can be had, a damaged length for example, ends the check with `NC-E-IO` and not the process.

Judging both images leaves nothing unjudged for the engine to fall back on. An image file that is not valid is not judged. When files exist and none is valid, the check passes with `Images::Invalid`, and step 9 refuses. So it does for two valid images of one epoch that both pass.

**An untagged image is refused.** `run_tag` is 0 in an image committed before settlement handled any TICK. Nothing in it shows which stream it came from: another stream, even one with other parameters and the same `slot_count`, could be continued on it, and the next TICK would label the mixture as this run's. The message says that the directory must be started over from the first record. The error has a code name of its own, so that a command can recognise it and say how. The consequence is that a stream that commits before its first TICK cannot be resumed while such an image exists, even beside a newer one that carries the tag. No well-formed stream does this.

**The restore (step 9).** The engine refuses some directories by itself, but only when it runs. By then the caller's wrappers have been called, which may open files of their own, missing sinks have been created, and the engine may have cut one sink before it fails at the other. `start` therefore makes these refusals before all that, with the code name, exit code and message the bare engine gives for the same directory. The order is that of the table; it is the engine's but for a sink that cannot be opened, which the engine finds only after it has compared both lengths:

| Refusal | Code name |
|---|---|
| An image file exists and none is valid | `NC-E-SAVEPOINT-INVALID` |
| Both images are valid and of one epoch | `NC-E-INVARIANT` |
| The record before the offset of the newest valid image is not the CHECKPOINT of its epoch | `NC-E-INPUT-MISMATCH` |
| `egress.bin` or `dlq.bin` exists and cannot be opened for writing | `NC-E-IO` |
| `egress.bin` or `dlq.bin` holds fewer records than the newest valid image counts | `NC-E-SINK-SHORT` |
| `stop_at_epoch` is not above the epoch of the newest valid image | `NC-E-USAGE` |

The third and the fifth are made by the engine's own functions, `restore::check_ingress` over the ingress and `restore::prepare_sinks` over sinks that report the length of the files and cut nothing. An image file that cannot be written is not looked for: a run needs to write it only when it commits, and fails there with `NC-E-IO`, as for a full disk.

**The sinks.** A valid image counts records in both sinks. When one of the files is gone, those records are lost, and an empty file in its place would hide it; step 8 refuses. A symbolic link in the place of a sink has been refused at step 7, and a file that is too short at step 9. After `assemble` has returned and before the run, `start` calls `create_sinks` with `FsStorage` and the answer of the image check. Where an image file exists, `create_sinks` leaves every sink that exists as it is and creates only what is missing; `start` gets this far only when an image is valid, and then both exist. Where no image file exists nothing counts the records, the run begins at record 0, and `create_sinks` removes what stands under the two names and creates both files anew. Then, in either case, it syncs the directory, so the sinks' names are durable before a savepoint counts their records. The new names are needed because an earlier start may have created the files and then failed to sync the directory: the system may count the change it could not write as written, a second sync then writes nothing, and only a new change of the names reaches the disk. Since each start changes both names itself, it does not matter how many starts failed or were killed before it, or at which call. `create_sinks` works through a `Storage`, so a recording one can test it and a modelled file system can use it. It asks the `exists` of that `Storage`, which does not follow symbolic links, so to it a dangling link is something that exists; where no image file exists a link is replaced by a plain file and what it points to is not touched. A failure there ends the start with `NC-E-IO`; an empty sink that was already created stays and harms nothing. What a power cut can still do is listed as not closed in `../proof/proof-design.md` §13.2.

**Memory and threads (steps 10 and 11).** Rust's reaction to a failed allocation is to abort the process, and the engine starts its stage threads with a call that panics when the system refuses one. Neither leaves a code name. `check_limits` therefore asks for both beforehand through calls that can be refused, `Vec::try_reserve_exact` and `std::thread::Builder`. It needs only the slot count and the `Topology`, so a command can also make it before it generates a stream (`../proof/proof-design.md` §2.2).

- *Memory.* `T` is the bytes of the slot table, 64 for each slot rounded up to a multiple of 4,096, and `L` the 32 bytes for each begun 1,024 slots, rounded up in the same way. `S` is the number of stages, 1 without a partition; `B` the batch size, 4,096 when none is given; `Q` the ring capacity, 1,024 when none is given. The check asks for the greater of

  ```
  T + 384 × B × (S + 1) + 256 × Q × (S − 1)      the table and the engine's buffers while it runs
  2 × (4,096 + T + L)                            the two images the export at the end holds
  ```

  This is a **lower bound**: every byte of it is one that a run which completes has allocated, so the check refuses no run for memory it would not have used. A record of a batch takes 128 bytes in each of three buffers of the pipeline, and in each stage 128 for its copy and 256 for its message; a place in a ring holds a message. The two sizes assumed for values not given serve this sum alone and are never passed to the engine. The sum is computed without wrapping. More than 32 MiB is reserved in one block, less in blocks of 128 KiB: when glibc frees a mapped block of up to 32 MiB, it takes later blocks up to that size from the heap, and a run under a tight limit on address space would then abort where it completes without the check. The reservation is never written to: writing would take the memory from the machine, and a container would kill the process for it.
- *Threads.* While that memory is reserved, the check starts `S` threads with the stack size that Rust's runtime gives a thread by default, `RUST_MIN_STACK` where it is set, as the engine does. None ends before all have been started. All are joined before the check returns.
- The check gives everything back and never changes a file. The message of `CARD-E-MEMORY` states the sum in bytes, that of `CARD-E-THREADS` the number of threads, and both the reason given for the refusal.
- It expects a `Topology` that `Options::validate` accepts. For any other it still returns without a panic, and its answer means nothing.

On a resume, step 7 reads the images first, so memory too small for one image ends the start there with `NC-E-IO`.

The check is a look ahead and no reservation. It sees the limits on the address space and on the threads of the user, and a request above what the kernel grants at all. It does not see the memory limit of a container, which counts only what is written. Between the check and the engine's own start another process may take the last thread, and at a limit of exactly `S` further threads the check's own may still be counted, since the kernel takes a joined thread off the count a moment later. Memory may run out at any later time, because a run can need more than the sum. The engine then panics or the process dies, as `../proof/proof-design.md` §13.2 says. Both are deaths like a kill: the next start resumes.

On a fresh start the engine cuts both sinks to zero, whatever they held, and at `R >= 21` the resolver does the same with `numbers.bin` (§25.3).

**The resume point** is the epoch a run starts from and the index of the first record it processes: epoch 0 and record 0 for a fresh start. `start` observes it, as the engine uses it and not as step 7 would predict it. An observer of its own stands between the engine and the source the caller's wrapper returned, at `R >= 21` behind the resolver (§25.1). It sees what the engine asks, whatever the wrapper does with it, and forwards every method of `Source` with its result, `sidecar_offset` and `restore_sidecar` included. The engine's restore calls `seek(offset − 1)`, pulls one record and calls `seek(offset)`; on a fresh start it calls `seek(0)` alone. So the first record is the target of the last `seek`, the epoch is the `sequence_id` of the record pulled before it, and a run is fresh when no record was pulled before it. A run that recovered by replaying from the first record produces the same outputs as one that used its savepoint; the resume point tells them apart.

### 5.5 End of a run

When the engine returns success, `start` returns an `Outcome`: the engine's `RunReport`, the resume point, and a verdict. The verdict is `Pass`, or `Fail` with every end check that failed, each once, in the order of `EndCheck`, with the value required and the value found. All checks that apply are made, also when the failure of one implies that of another. A failed check is not an error of the call, since the engine did finish. What a command makes of a verdict is the proof leaf's.

`start` prints nothing. The one exception is outside its control: when settlement or an operator panics, Rust's panic hook writes a message to standard error before the engine catches the panic.

**Checks that need no expectation**, for a run without `stop_at_epoch`:

| `EndCheck` | Required |
|---|---|
| `Stop` | The run stopped at END_OF_STREAM |
| `RecordsRead` | The first record processed plus `records_in`, which counts control records and dead letters too, equals the number of records in `ingress.bin`. An accepted END_OF_STREAM in the middle of a stream fails this; the engine alone returns success and never reads the rest |
| `LastCommit` | `ingress_record_offset` of the newest valid image, the valid one with the greater epoch, equals the number of records less one, so the last commit covers everything before the final END_OF_STREAM. Without a valid image the check fails with `NoImage` as the value found |

For a run given `stop_at_epoch` `e` only `Stop` is made of these three. It requires `StopAtEpoch(g)` with `g >= e`, and a failure names `StopAtEpoch(e)` as the value required. In a well-formed stream `g = e`. An `e` that is not above the restored epoch has been refused at step 9 of the start.

**Checks against expected values.** The caller may pass the last epoch, the number of egress records and the number of dead letters it expects. `LastEpoch` compares with `last_epoch` of the report, which is the restored epoch when the run committed nothing. `EgressRecords` and `DeadLetters` compare with the number of records in the sink file at the end. They apply to every run, and a value not given is not checked. Which values to expect, and from what source, is the proof leaf's decision.

The end checks read the plain files, never the caller's wrapped seams, and only the files that a check to be made needs: the images for `LastCommit`, `egress.bin` for `EgressRecords`, `dlq.bin` for `DeadLetters`. When such a read fails, `start` returns the error `NC-E-IO` and no outcome, because a check that could not be made is neither a pass nor a failure. An image file that does not exist is no failed read.

**What the engine wrote.** `Outcome::written` says how many records each sink holds by the engine's own count: the offset in the image the run resumed from, 0 for a fresh start, plus `records_out` for egress and `records_dlq` for the dead letters. `start` takes the offsets from the images step 7 has read. A run that resumed from an epoch that neither of them held shows that the images were exchanged after the check, and `start` ends with `CARD-E-CHANGED`.

**Sinks changed under a run.** Records of a run that stand behind foreign bytes are lost to it: the restore cuts a sink to a length and cannot see what lies before. So `start` compares each sink's file with what the engine put there, every time the engine syncs the sink and every time before it pushes records. The file must be exactly `128` times as many bytes long as the engine left there at its restore and has pushed since; otherwise, or when the file is gone, the run ends with `CARD-E-CHANGED`.

- *At a sync*, which comes before every commit and once more at the end of the stream, the run ends before that commit writes anything. So every image counts records of a sink that had the right length when it was made, and bytes added after that stand behind the count, where the next restore cuts them off.
- *Before a push*, the run ends before the records are appended. A sink that was cut below the count of the last image is therefore never filled up again by the run. It stays too short, and the next start refuses it with `NC-E-SINK-SHORT`. Without this comparison, a run that died between such a push and its next commit would leave a file that is long enough and holds shifted records.

A change that falls between the comparison and the write of the same push is not found when the run dies before its next sync. The comparison stands outside the caller's wrapper, so a wrapper of a sink must have written the records when its `push` returns. It costs one look at the file's length for each push and each sync. `assemble` alone does not make it.

**Files changed under a run.** The lock does not keep out a program that does not take it, and such a program can change a file while the run is alive. A command that states a result calls `Begun::note` before `start` and `Begun::check` when it has read the files for the last time. The check requires, in this order:

1. the path of the run directory leads to the directory it led to at the beginning, not to another or to none (`CARD-E-CHANGED`);
2. `check_inputs` still succeeds, so `ingress.bin` has the length and SHA-256 its manifest states; otherwise its error, for the ingress `CARD-E-INGRESS-MISMATCH`;
3. the manifest is the one the run began with (`CARD-E-CHANGED`);
4. `egress.bin` and `dlq.bin` exist and are each exactly `128` times as many bytes long as `Outcome::written` counts, a partial record included (`CARD-E-CHANGED`).

It is an error and not an entry in the verdict: it says nothing about the run, only that the files are no longer what the run read and wrote. The savepoint images are not looked at here; a command that reads one compares it with the last commit of its run (`../proof/proof-design.md` §2.2, step 5). `Begun::check_dir` is the first comparison alone, for a caller that wants to write into the directory after a refusal. The check costs one more sequential read of the ingress. It promises nothing about a writer that acts after it, one that puts back what it changed, or one that changes bytes of a sink and keeps its length; the last is N2 of `../proof/proof-design.md` §10.

**An epoch number that jumps ahead.** The host accepts a CHECKPOINT with any `sequence_id` above the last one, provided its CRC is valid or absent. After a jump, to 2^63 for example, every later CHECKPOINT is dead-lettered with reason 9 (`rules-design.md` §3.3) and nothing is committed again, while the engine returns success. The outputs stay right; what is lost is durability for the rest of the stream, on every restart. This leaf does not prevent it. `LastCommit` fails when a CHECKPOINT follows the jump, and the expected last epoch exposes the jump in every case.

### 5.6 Errors

Every function of §5.1 reports errors as the engine's `NcError`, which carries a code name, an exit code and a message. Names beginning with `NC-E` have the engine's meaning and exit code; those beginning with `CARD-E` are this leaf's.

| Code name | Exit code | Refusal |
|---|---|---|
| `NC-E-USAGE` | 64 | An option is out of range, or the partition does not fit the chain |
| `NC-E-INPUT-MISSING` | 66 | The run directory, `ingress.manifest` or `ingress.bin` does not exist, or the path of the directory names something else |
| `NC-E-IO` | 74 | A file operation failed |
| `CARD-E-LOCKED` | 75 | The lock on the run directory is held |
| `CARD-E-MANIFEST` | 65 | The manifest is not acceptable: text, a parameter, rules version or slot plan |
| `CARD-E-VERSION` | 64 | The process is asked to apply a rules version that the manifest does not admit, or the version before without a barrier at which that may end (§5.7); or a year is to change between two versions that §5.8 does not offer |
| `CARD-E-PREDECESSOR` | 65 | The directory of a changed year does not fit the first run that its manifest names, or a run cannot be the first part of a changed year (§5.8) |
| `CARD-E-INGRESS-MISMATCH` | 65 | `ingress.bin` is not the file the manifest describes |
| `CARD-E-STREAM-END` | 65 | The stream does not end with a CHECKPOINT and END_OF_STREAM |
| `CARD-E-IMAGE-FOREIGN` | 65 | A valid savepoint image belongs to another run |
| `CARD-E-IMAGE-UNTAGGED` | 65 | A valid savepoint image does not show which run it belongs to |
| `CARD-E-SINK-MISSING` | 65 | A sink file is gone whose records a valid image counts |
| `CARD-E-NUMBERS` | 65 | At `R >= 21`, `numbers.bin` is not the list that a valid image counts (§25.5) |
| `CARD-E-FILE-KIND` | 65 | A file of the run directory is no regular file, or one that a run writes is a symbolic link or has a second name |
| `CARD-E-CHANGED` | 65 | The run directory, its manifest or the length of a sink is no longer what the run found or wrote, or the engine resumed from an image the start checks had not read. `start` gives it at a push to a sink or a sync of one, `Begun::check` at the end |
| `CARD-E-MEMORY` | 74 | The memory the run needs cannot be reserved |
| `CARD-E-THREADS` | 74 | A thread the run needs cannot be started |

The refusals of step 9 have the engine's names. An error of the engine itself is returned as it is, for example `NC-E-INVARIANT` (70) or `NC-E-PARTITION` (78). The last can come only from a direct call of `assemble`, which leaves the options to the pipeline builder; `start` has refused them with `NC-E-USAGE` before. An error of a caller's wrapper is returned as it is too.

The exit code of a command, including what a failed verdict gives, is defined in `../proof/proof-design.md` §2.

### 5.7 A year that changes its rules under one manifest

A savepoint written by the chain of version 4 is resumed by the chain of version 5 (`../rules/mid-year-rule-design.md` §9). The manifest is an ordinary one and names version 5 from the first record; a year with a manifest for each part is §5.8. A process is told by `Options::apply_version` to apply version 4, and by `stop_at_epoch` where to end; the next one is told nothing and applies version 5. The rules leaf defines the outcome for every early barrier. This leaf says how a process gets its version, and what `start` refuses.

**The chain of a process.** `applied_constants` gives the constants of the manifest with `R = 4` (`NC-GYM-CARD-ENGINE-RUN-211`), and `assemble` builds everything from them, as it would for a manifest of version 4: three operators, no `card.limit`, a settlement that leaves AUTH `40..48` alone (`NC-GYM-CARD-ENGINE-RUN-212`). Two things stay the manifest's: `RUN_TAG`, and the images and sinks a process continues (`NC-GYM-CARD-ENGINE-RUN-213`). That the chain has three operators can be seen on the assembled pipeline from outside. It accepts the partition `1,1,1` and refuses `1,1,1,1` with the engine's `NC-E-PARTITION`, and a pipeline of version 5 does the reverse (`NC-GYM-CARD-ENGINE-RUN-214`, `NC-GYM-CARD-ENGINE-RUN-215`; for every other partition that does not fit four operators `NC-GYM-CARD-ENGINE-RUN-225` and `NC-GYM-CARD-ENGINE-RUN-226`). The comparison of images cannot show it (`../rules/mid-year-rule-design.md` §9.1).

**The change itself** is a stop and a start. The first process drains, syncs both sinks, commits `E` and ends. The second restores `E`, converts nothing, and reads on from the record after that CHECKPOINT. Its first effective TICK scans all approvals, as after any restart (§4.1). Partition, batch size and ring capacity may differ between the two, as between any two processes of a run (`NC-GYM-CARD-ENGINE-RUN-224`).

**What is refused.** `start` and `check_inputs` make these checks at the steps 4 and 6 of §5.4, before any file is changed. All give `CARD-E-VERSION`:

| Step | Refused | Rule | Switched off by `unchecked_change` |
|---|---|---|---|
| 4 | `apply_version` is given and is neither the manifest's version nor 4 under a manifest of version 5 (`NC-GYM-CARD-ENGINE-RUN-216`). `applied_constants` refuses it as well (`NC-GYM-CARD-ENGINE-RUN-227`) | `SWITCH-037` | no |
| 4 | a version other than 6 under a manifest of version 6 (`NC-GYM-CARD-ENGINE-RUN-233`), or 6 under a manifest of another version (`NC-GYM-CARD-ENGINE-RUN-234`): two cases of the row above | `SWITCH-037` | no |
| 4 | version 4 under a manifest of version 5, without `stop_at_epoch` (`NC-GYM-CARD-ENGINE-RUN-217`) | `SWITCH-009` | yes |
| 6 | the same, with a `stop_at_epoch` that is not the `sequence_id` of a CHECKPOINT the run accepts (`NC-GYM-CARD-ENGINE-RUN-218`) | `SWITCH-010` | no |
| 6 | the same, with a record of `status_flag` `0x01` and `category_code` 6 before that CHECKPOINT (`NC-GYM-CARD-ENGINE-RUN-219`) | `SWITCH-011` | yes |

(`SWITCH-…` are lines of `../rules/mid-year-rule-specs.md`.) For the two of step 6 the stream is read once more, up to the CHECKPOINT, with the host checks of `rules-design.md` §3.3 on each control record: whether a CHECKPOINT is accepted depends on those before it, and none is after an accepted END_OF_STREAM. A barrier at which the run has already gone past is refused at step 9 like any stop that lies behind, with `NC-E-USAGE` (`NC-GYM-CARD-ENGINE-RUN-127`, `SWITCH-038`). `unchecked_change` does nothing else, and nothing at all when `apply_version` is absent or the manifest's (`NC-GYM-CARD-ENGINE-RUN-220`). `assemble` makes the first of the four checks alone, since it reads no stream (`NC-GYM-CARD-ENGINE-RUN-221`).

**A run that stands at its stop already.** A first process can be killed after its last commit is complete and before it has ended. The same request made again then finds nothing to do. `start` refuses it, as it refuses every stop that is not above the newest image. A command that offers changed runs therefore asks `stands_at_stop` first and ends in order, as at that barrier, when the answer is yes (`NC-GYM-CARD-ENGINE-RUN-222`, `SWITCH-053`). The function answers with an error where steps 1 to 8 would refuse, and it calls no wrapper, creates no sink and changes no file (`NC-GYM-CARD-ENGINE-RUN-223`).

**What this does not show.** An image does not name the version that wrote it, and `check_images` does not look. Which version a process applied is therefore attested by what the process says of itself, and by no byte of its images and sinks. An image of version 5 that holds limits can be handed to a process that applies version 4 through `unchecked_change` or through the bare `assemble`. The engine restores it without an error and the limits are not enforced any more. The refusals above are what stands between a caller and that state.

### 5.8 A year with a second manifest

`../rules/year-change-design.md` defines a year in two parts with a manifest for each. The first part is an ordinary run, in a directory of its own, and nothing about it is special: it was started under its manifest, and somebody stopped it at a barrier. The second part is a run in a second directory, whose `ingress.manifest` is a *successor manifest* (`../world/world-design.md` §6.4). This section says how that directory is made and what a start makes of it. The engine takes no part in it: a savepoint, a position in a file and two sinks are what it resumes from in any run.

**What the constants are.** `run_constants` takes a successor manifest like any other, and its `RUN_TAG` comes from the successor's own identity. It adds one constant, `levels`: true when the line `predecessor_rules_version` is 5, false otherwise and in every ordinary run (`NC-GYM-CARD-ENGINE-RUN-240`). The tag of the first part is the first eight bytes of `predecessor_identity`, by the rule of §5.2 (`NC-GYM-CARD-ENGINE-RUN-241`). A process of the second part applies the manifest's version from its first record, and `apply_version` admits no other, 4 under version 5 included, whatever `unchecked_change` is (`NC-GYM-CARD-ENGINE-RUN-242`).

**Making the directory.** The command of `../proof/proof-design.md` §2.4 calls two functions, and the world leaf writes the stream between them.

1. `offered_change` reads the first directory under its lock. It makes the checks of steps 2 to 9 of §5.4 there, with no options, and refuses what they refuse. Then it looks at what a change needs, in this order: the manifest is an ordinary one (`CARD-E-PREDECESSOR`), the pair of versions is 4 and 5 or 5 and 6 (`CARD-E-VERSION`), an image is there, the stream has an accepted CHECKPOINT after that of the image, so that the run is not finished, and for 5 and 6 the image is one of a closed barrier (all three `CARD-E-PREDECESSOR`). An image from before the first TICK does not get so far: step 7 refuses it as untagged. `E` is the epoch of the newest valid image (`NC-GYM-CARD-ENGINE-RUN-243`, `NC-GYM-CARD-ENGINE-RUN-244`). It does not see whether a life of the first run applied another version than the manifest names: no image says so. The command reads that from the evidence of the run and refuses it before this call (`SWITCH-093`, `../proof/proof-design.md` §2.4). It writes nothing (`NC-GYM-CARD-ENGINE-RUN-245`): whoever calls it holds the lock, for which the empty file `lock` is made where it is missing.
2. `install_change` finds `ingress.bin` in the second directory. It writes `first.manifest`, the image of `E` as `sp.a`, and both sinks, each cut to its length at `E`. It syncs each file and the directory. Then it makes the checks that a start will make of the new directory and its manifest. Only when they pass does it write the manifest, under a temporary name, sync it, rename it to `ingress.manifest` and sync the directory (`NC-GYM-CARD-ENGINE-RUN-246`, `NC-GYM-CARD-ENGINE-RUN-247`).

So a directory that was killed while it was being made has no manifest, and no command takes it for a run. The image is a copy byte for byte, its tag included: nothing is converted. A start of the finished directory goes on from epoch `E`, at the record after its CHECKPOINT (`NC-GYM-CARD-ENGINE-RUN-257`).

**What a start checks.** Beside a successor manifest `start` and `check_inputs` make these checks at the places that §5.4 gives them, before any file is changed. A disagreement between the directory and the first run is `CARD-E-PREDECESSOR` unless the table names another code.

| Step | Refused | Line |
|---|---|---|
| 4 | `first.manifest` does not exist (`NC-E-INPUT-MISSING`), is no regular file (`CARD-E-FILE-KIND`), or is no text that the reader accepts (`CARD-E-MANIFEST`) | `NC-GYM-CARD-ENGINE-RUN-248` |
| 4 | it is a successor manifest itself; its identity is not `predecessor_identity`, or its version not `predecessor_rules_version`; the pair is not offered; a line that carries a run parameter of both versions differs; the two tags are equal | `NC-GYM-CARD-ENGINE-RUN-249` |
| 6 | record `change_records` is not the CHECKPOINT with the number `change_epoch`; the records up to it do not have the SHA-256 `change_sha256`; no accepted TICK stands between it and the next accepted CHECKPOINT; or there is no next one | `NC-GYM-CARD-ENGINE-RUN-250` |
| 7 | an image of epoch `change_epoch` or lower that is not *the image of `E`* (`CARD-E-IMAGE-FOREIGN`, and `CARD-E-IMAGE-UNTAGGED` where its tag is 0) | `NC-GYM-CARD-ENGINE-RUN-252` |
| 7 | the image of `E` of a year that changes from 5 to 6, with `window_base` other than `window_next` on some account | `NC-GYM-CARD-ENGINE-RUN-253` |
| 7 | neither image file exists | `NC-GYM-CARD-ENGINE-RUN-254` |
| 8 | `egress.bin` or `dlq.bin` does not begin with as many records as `change_egress_records` or `change_dlq_records` says, with the SHA-256 beside it | `NC-GYM-CARD-ENGINE-RUN-255` |

*The lines that carry a run parameter of both versions* are `accounts`, `start_date`, `end_date`, `approvals_per_account`, `issuers`, `late_fee_first`, `late_fee_repeat` and `hold_days`. The settings of a generator may differ: they say how a stream was drawn, and the stream itself is compared.

**The image of `E`** is the one exception to the rule that every image carries the run's tag. It has the epoch `change_epoch`, the state root `change_state_root`, the position `change_records`, the counts `change_egress_records` and `change_dlq_records` and the tag of the first part, all six (`NC-GYM-CARD-ENGINE-RUN-251`). The root covers the table and not the header, so the two counts are compared by themselves: a start cuts the sinks to what the header says. An image of a higher epoch has to carry the run's own tag, as in any run. The TICK that step 6 asks for is what makes that enough: every image that the second part commits after `E` has its tag. The exception holds as long as the directory does, because the image of `E` stays beside the first one of the second part, and is what a start falls back to when that is damaged.

The forgery that the root is there for: the first run goes on under its own manifest, past `E`, over a stream whose next CHECKPOINT stands before the next TICK, and that image is put in place of the image of `E`. Tag, slot count and barrier record fit, and the records after `E` in it were applied with the older version. Its epoch and its root are not those of the manifest. Example J29 of `../rules/year-change-examples.md` has this case with others.

**No image is no fresh start.** Under an ordinary manifest a directory without an image begins at record 0. Here the first part is gone with the image, and a start says so and changes nothing. The way on is to make the directory again: the first one is untouched. That is also what the message says for an image without a tag, where an ordinary run is told to start over (`NC-GYM-CARD-ENGINE-RUN-258`). The same holds when both files exist and none is valid (`NC-E-SAVEPOINT-INVALID`).

**The other direction.** An image of the second part in the directory of the first is foreign there by its tag (`NC-GYM-CARD-ENGINE-RUN-256`). So no process of the older version goes on from a table of the newer one by way of `start`, which is what §5.7 cannot promise for a year with one manifest.

**What is not seen here.** Whoever changes the image of `E`, computes its root again and writes a manifest for it passes every check of this section: the hashes guard against accident and mixture, not against intent. The comparison with the oracle judges the table at `E` (`../proof/proof-design.md` §9.9). And no check says which version the first run applied. Its manifest names one, and for a change from 5 to 6 the table shows it (`../rules/year-change-design.md` §8.1).

## 6. Engine Contract Relied On

| Contract point | Used for |
|---|---|
| Host validation order and dead-letter form (`NC-CORE-ABI-020` to `031`) | `rules-design.md` §3.3 and §3.5 are met by the host |
| Application layouts are opaque and carried unchanged (`NC-CORE-ABI-072`, `073`) | payload fields in egress |
| `REJECT` at index 0 before any write (`NC-CORE-ABI-053`) | `card.edge` |
| Disjoint masks checked at construction (`NC-CORE-RT-001`) | §3 |
| The page of a dispatched record is marked dirty whatever the operator's outcome (`NC-CORE-STATE-003`) | a payment, which is always dropped, is in the next commit also when no TICK stands before it |
| Egress and dead letters in ingress order from one stage (`NC-CORE-RT-012`) | both files are predictable record by record |
| Drain before and exclusive run during a handled TICK (`NC-CORE-RT-027`) | settlement sees whole windows |
| Handler purity (`NC-CORE-RT-083`) | §4.2 |
| No new pull before the records of the last one are handed on (`NC-CORE-RT-084`) | which noted slots a TICK may forget (§4.1) |
| End of input never commits (`NC-CORE-STATE-024`) | the check on the stream's end (§5.4) |
| No valid image is refused with the sinks untouched (`NC-CORE-STATE-032`, `NC-CORE-STATE-076`); the checks and messages of the restore (`NC-CORE-STATE-036`, `NC-CORE-STATE-037`) | step 9 makes the same refusals before anything is opened |
| Restore under any partition, batch size and ring capacity (`NC-CORE-RT-070`, `NC-CORE-STATE-069`) | a killed run may resume in another topology |
| Restore accepts unclaimed bytes as they are (`NC-CORE-STATE-070`) | `card.limit` claims `40..48` in a table that a chain without it wrote (§5.7) |

## 7. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where cross-slot work runs** | The tick handler | Operators reaching other slots through `apply_batch` and marking the table dirty | See `../decisions/intake-and-settlement.md`. That route breaks the purity contract, and ownership verification cannot see it. |
| **Number of operators for versions 1 to 4** | Three | One operator for all of intake | Rejecting, routing and deciding have different rights and will change separately. Three stages also give the topology attacks something to split. Given up: two more calls per leg. |
| **Slot ownership of `card.edge`** | None | A share of the slot for a leg counter | The first operator then cannot write before it rejects, by construction. |
| **`card.network` mask** | The same at every rules version, also where no byte of it is written | A mask for each version; declaring it when the first byte is needed | One chain serves every run, and ownership stays the same at version 6, which writes the first of these bytes on AUTH. |
| **Operator that takes payments in** | `card.network` | `card.issuer` with a wider mask; a fourth operator | The bytes the rules give a payment on LEDGER lie in the network's mask, and only their owner may write them. Either alternative changes a mask or the chain, and with it the pipeline of a version 1 run. Given up: the operator's name says less than it does. |
| **`card.limit` in the chain** | Only at `R >= 5` | In every chain, writing nothing below version 5 | A run of a lower version keeps its chain and its partitions, and a process that applies version 4 is one whose chain lacks the operator, which is what the claim is about. Given up: the number of partitions depends on the version. |
| **How the limit reaches the issuer** | `op_scratch[2]`, where only 1 is consent | 0 as consent as well | An operator that is missing would look like consent. A `LIMIT_SET` that is never written shows as a wrong table, a decision that was never made would show nowhere. |
| **How a process gets the version before** | A field of `Options`, refused wherever the outcome would depend on it | A second manifest; a line in the manifest; a program of its own | With the refusal one manifest still has one outcome, and the version of a process is a way to run a stream, like its partition. A year in which the change is part of the input has a second manifest (§5.8). |
| **What a second part accepts of the first** | One image, by epoch, state root, position and tag | Every image with the first part's tag from `E` on; a new image with the tag exchanged | An image after `E` can carry the old tag and hold records that the older version applied. A new image would be a conversion, and `E` could no longer be compared with the first run. |
| **When the second part checks its beginning** | At every start | Once, when the directory is made | A directory is copied and edited after it is made. The records are hashed at every start anyway; the first part of the sinks is short beside them. |
| **A second part without an image** | Refused | A fresh start | A fresh start would cut both sinks to nothing and apply the newer version from the first record. |
| **The levelling's mark** | The tag in the WORLD slot | A flag of the handler; the epoch it was resumed from | A flag is lost at a kill between the restore and the first commit, and the handler is not told an epoch. |
| **A stop at which the run stands already** | `start` refuses it, and a function of its own says so | An outcome of `start` without a run of the engine | Every line about `start` that begins "when the start checks have passed" stays true. |
| **Operators that test `R`** | Each one whose handling of `category_code` 5 depends on it: `card.edge` and `card.network` | `card.edge` alone, which already keeps such records out at `R = 1` | A direct call, or a fault in the first operator, then still writes no version 2 byte in a version 1 run. The test is made only for that code. |
| **Owed numbers and the operator's memory** | The five bits of the slot, and nothing else | A list of recent payment numbers in the operator | The operator would forget it at a restart, and the image would not show it. The slot is committed, exported and compared like every other byte. |
| **Settlement and `payments_owed`** | The handler leaves the bits | Clearing them with the window | A payment can arrive in a later window than the one that overtook it, and the rules credit it then. |
| **One handler for all versions** | `Settlement`, with the parts of the later versions under `R` | A second handler type | The parts the versions share stay one text, and `assemble` hands its caller's wrapper one type. |
| **Where the late fee is computed** | In the failed due test, in the same visit of the account | A pass of its own over the accounts after the due tests; at the cycle close, from `past_due` | The test holds the account, the statement that failed and its minimum. A second pass would read every LEDGER slot again and have to find out which marks are of this day. At the cycle close the balance would lack the fee for the days between. |
| **Finding an earlier late fee** | Reading up to six statements of the account at each charge | A copy in the handler's memory; a field on LEDGER | The statements never change and are in every image, so a resumed run decides alike. Memory would have to be rebuilt after a restore. The rules have no such field (`rules-design.md` §15). |
| **Finding the holds at their end** | A look at every approval's `state` and `settled_s` on each closed day | The lowest request number still open, kept for each account; an index of the open approvals by `settled_s`; a full scan with all rules at each day's close; timers of the engine | A memory that lists open approvals has to be rebuilt after a restore, and one that loses an entry fails only far from a restart. The look has nothing to lose. A full scan would also confirm and post what nobody noted, once a day, and so hide a fault of the index. The engine has no timers, and one comparison a day is no reason to ask for them. Given up: one read of every approval slot each day, beside a commit that writes them all. |
| **The term below version 4** | `hold_days()` gives `None`, whatever the parameters hold | 0; refusing the parameters | A term of 0 would end every hold, and `None` cannot be compared with. The rules forbid the refusal. |
| **Fee amounts below version 3** | `late_fees()` gives `None`, whatever the parameters hold | 0 for both; refusing the parameters | A 0 could be charged by mistake without a trace, and `None` cannot. The rules forbid the refusal. |
| **Finding the statements that fall due** | Every account's last statement, on every closed day | Reading it only when the day of the month is the due day that follows from the account's cycle day | The rules compare the stored `due_day`. The shortcut agrees with that for the tables a stream produces and not for every table. Given up: one read per account and closed day. |
| **Route result** | `op_scratch[1]` | The issuer repeating the check | It is the engine's channel between operators. Stand-in uses the same byte for who answered. |
| **Who counts for stand-in** | `card.network` | An operator `card.standin` with a mask, a scratch byte and a stage of its own | The bytes `32..40` of LEDGER are the payments of `card.network`, and a mask holds for every slot kind. A second operator could only have bytes that are held for something else, and every run of version 6 would have a chain of five. |
| **What the network leaves for the issuer** | One byte with four values | Two bytes, one for the route and one for the answer | The operator owns one scratch byte. No request has both results. |
| **Work finding** | The approvals of the windows and those addressed by legs; a full scan where these are not known | A full scan at every TICK; the range of request numbers from `window_base` on; dirty marking by page in the engine | The scan reads every approval slot of the run at every TICK to find some hundred, and dominates the run time of a year; measurements belong in `gym/card-year/RESULTS.md`. A range misses clearings, which come days after their window. Marking by page is a change to the engine (request 3 in §8); it shortens the commits, not the handler. The scan stays as the reference the index is checked against. |
| **Where the addressed slots are noted** | In the source, before validation | In `card.issuer`; as a new field on AUTH | An operator may touch its record and slot only (`abi-design.md` §9). A field would change the table's bytes, and a leg reaches one slot. |
| **How long a noted slot is kept** | Until a TICK of a later pull is settled | Up to a marker noted for the TICK itself | A TICK that is dead-lettered leaves a marker no call answers to, and its copy can stand beside a good one. The pull boundary needs no judgement of a record. Given up: slots of the current pull are read again at each of its TICKs. |
| **A full queue** | One scan or more | A queue that grows; a source that waits | Growth has no bound when TICKs stop. A source that waits for the handler, which waits for a TICK from that source, never ends. |
| **Run constants** | Taken by `assemble` from the parsed manifest, held by operators and handler | Passed by the caller beside the manifest; stored in the WORLD slot by a first record | Constants from a second source could differ from the manifest's while the tag still matched. An operator cannot read the WORLD slot, so it needs them at construction anyway. |
| **How the rules version reaches the parts** | A run constant read from the manifest, which an option can replace by the version before under the refusals of §5.7 | An option without refusals; a separate assembly for each version | An option could change the outcome while the tag still matched. With separate assemblies, what is attacked at one version would not be what runs at another. |
| **A rules version that is none of 1 to 18, 20 and 21, given to `assemble`** | Refused with `CARD-E-MANIFEST` | Built, like a manifest with other faults that `start` would refuse; run as the nearest version | The other faults leave a pipeline whose behaviour is defined. Here there are no rules to run by. |
| **Decoding a record kind** | From the code and the rules version | From the code alone, with each caller testing the version for code 5; an enumeration for each version | A caller that forgets the test would take payments in a version 1 run, and the compiler would not notice. Two enumerations would double every `match`. |
| **Parameters out of range** | A manifest that holds them is refused with 65 | Exit 64, as for a caller's value | The caller passes no parameter. What is wrong is a file. |
| **Sinks at a start without an image file** | Removed and created anew before the directory is synced | Syncing the directory alone; removing the files when the sync fails; renaming each sink away and back | After a failed sync the next one can succeed without writing the names. Removing the files after the failure means more calls to a storage that has just failed, and they can fail too. Renaming keeps content that nobody counts, and a kill in between leaves a third name. |
| **Functions** | `assemble` builds and checks no file; `start` checks and runs; `check_inputs`, `check_images`, `create_sinks` and `lock_dir` stand alone | One function that builds and checks | A simulated run has no run directory, and an attack on the bare engine must be able to leave the guards out. Both still use the one place where a pipeline is built. |
| **Input checks for other callers** | `check_inputs`, the function `start` itself uses, returning the manifest | Each command reading and testing the manifest and the stream by itself; `start` accepting a manifest that was checked before | Two versions of the checks could differ in code name or order. A manifest handed to `start` would be a second source of the run constants. Given up: a command that calls both reads the ingress twice. |
| **What `start` returns** | The outcome of a finished run | A pipeline for the caller to run and judge | The lock, the resume point and the end checks then cannot be forgotten. |
| **Shape of the wrappers** | A trait with one associated type per seam | Boxed trait objects; one generic function per seam | The engine implements its seam traits for no box, and `Storage` has an associated type. Separate closures would each need a share of the caller's state. |
| **Tick wrapper** | A function from `Settlement` to a handler, applied inside `assemble` | A finished handler passed by the caller | A finished handler could leave settlement out without anyone noticing. |
| **Operators** | Cannot be wrapped | A wrapper for each chain index | Nothing needs one: the seams show when a record enters and leaves. It would put foreign code into the decision path. |
| **A wrapper that fails** | `start` returns its error unchanged | A code name of this leaf | The caller knows its own error best. |
| **Where the resume point is observed** | Between the engine and the caller's wrapped source | Between the wrapper and the file | A wrapper that buffers or moves a `seek` would falsify what is reported about the engine. |
| **Error type** | The engine's `NcError`, with names of this leaf where the engine has none | An error type of its own; exit codes alone | One type reaches the command, whoever refused. An exit code alone cannot tell an untagged image from a foreign one. |
| **Report of a run** | Values in the outcome | Lines printed by `start` | Attack suites compare values. Printing belongs to the command. |
| **No valid image at the end** | One failed check, `LastCommit`, with `NoImage` as the value found | A check of its own beside `LastCommit` | It is one question with one answer. |
| **End check that cannot read its file** | An error | A failed verdict | A failed verdict says that something is wrong with the run. Here nothing is known. |
| **Bounds in settlement** | Checked for all accounts before the first write | Checked at each account as it is reached | A panic then leaves a table that can be examined as it was. Given up: one more pass over AUTH and LEDGER. |
| **Closes beyond `C`** | A panic only when `cycles_closed` already exceeds `C`; at `C` the close is skipped | A panic whenever the closes due at the TICK would pass `C` | The rules leaf defines that case, the close being skipped, and binds the pipeline and the oracle alike. Two leaves must not require opposite things. The panic stays for a table no rule can produce. |
| **Failed end check** | A verdict in the outcome | An error of the call | The engine finished and its files are complete. The caller needs the report to say what is wrong with them. |
| **Expected values** | Passed in by the caller, each optional | Read from the manifest or the oracle by this leaf | Where an expectation comes from depends on the stream, which the proof leaf knows. This leaf stays free of the oracle. |
| **Binding tag** | 8 bytes in the WORLD slot | The manifest hash in a file beside the savepoint; the full 32-byte hash in the slot | A file beside the savepoint can be paired with the wrong images. Eight bytes are ample against accident, and forgery is not a threat here. |
| **Hashing the ingress at every start** | Yes | Only at the first start; trusting its length | A changed ingress is exactly what restore does not notice. The cost is one sequential read, counted in the measured recovery time. |
| **Untagged image** | Refused; the message names the recovery | Accepted on the other checks; verified by replaying the ingress prefix and comparing the state root; discarded automatically | Accepting it allows a stream to continue on another's accounts and be relabelled as its own. The replay is the strongest check and needs a second pipeline inside the start path; it is the candidate if streams that commit before their first TICK come to matter. Discarding deletes files on a guess. |
| **Image of epoch 0** | Foreign | Untagged; left to the engine; a code name of its own | No run of this program commits epoch 0, so its origin is not in doubt: it is not this run. The engine resumes from it without looking at the barrier record. |
| **One image unreadable, the other foreign** | The failed read decides | The foreign image decides; the first file in order decides | Both files are read before either is judged, so the answer does not depend on which file is which. |
| **A sink file missing beside a valid image** | Refused | Created empty, leaving the refusal to the length check | That check refuses only when the image counts at least one record in it, and by then the new file hides that one was lost. |
| **A file that a run writes is a link or has a second name** | Refused before it is opened | Following the link, for sinks kept on another disk; replacing the name by a new file | What is written there would land in a file the run does not own, and with the ingress behind the name the stream is lost. Replacing the name would unlink something the user placed there on purpose. |
| **An input with several names** | Accepted | Refused like an output | A run does not write it, and the kill runs and `compare` share one ingress by hard links. |
| **A directory where a file should be** | `NC-E-IO`, like any failed opening | `CARD-E-FILE-KIND` | The system itself refuses it with a message that says what it is. `CARD-E-FILE-KIND` is for what the system would open. |
| **Refusals the engine makes in its restore** | Made by `start` as well, before the wrappers | Left to the engine; a wrapper that opens its files later | The engine speaks only after files were created and one sink may have been cut. The tests hold name, exit code and message to those of the bare engine. Given up: the images' refusals stand in two places. |
| **Files changed under a run** | A comparison at the command's end, an error with exit 65 | A failed end check with exit 1; hashing the sinks as they are written; no check | Exit 1 says that the run is wrong, and it still prints a digest. A hash of the sinks would need the engine to pass every byte through it, and shows no more about a writer that acts later. |
| **When a sink's length is compared** | Before every push, before every commit and at the end | At the end alone; before every commit and at the end | A run that is killed after the change never reaches its end. Its next start would restore an image that counts the damage and find the right length ever after. With commits alone, a sink cut below the last image's count and filled up by later pushes is long enough for the restore when the run is killed before the next commit. |
| **What a sink's length is compared with** | The engine's count | The offsets in the newest image | Records after a last CHECKPOINT that the host rejected are in the sink and in no image, and the verdict reports that case. |
| **Images checked** | Every valid one | The newest only | If the newest becomes unreadable between the check and the restore, the engine falls back to the older one. |
| **Reading the images twice at start** | `check_images` reads them, then the engine | A check inside the handler at its first TICK | By then the engine has truncated the sinks. A refusal must come before any change. |
| **A stream that does not end CHECKPOINT, END_OF_STREAM** | `start` refuses it; `assemble` runs it | Accepting it and reporting the uncovered tail | Its export would not cover its egress, so its digest would describe two different points of the stream. |
| **How step 6 recognises the last CHECKPOINT** | By `status_flag` alone | The full host validation of the last two records | Whether a CHECKPOINT commits depends on all that precede it, so no look at the end settles it. `LastCommit` does. |
| **Lock** | `flock` through `File::try_lock` on a file in the run directory and on the directory itself, both held by `start` | The file alone; the directory alone; no lock and a warning in the README; a file holding the process id; an `fcntl` record lock | Overlapping runs leave the outputs wrong for good while one of them exits 0, and restarting a process that only seems dead is ordinary operation. With the file alone, removing `lock` during a run lets a second run in. With the directory alone, a program that looks at the lock through the file `lock` would find it free. A process id outlives a kill and can be reused. A record lock does not keep out a second `start` in the same process. |
| **The path of the run directory** | Resolved once, before the lock | Used as given for every file; every file opened relative to the locked handle of the directory | As given, a link turned after the lock leads the run into a directory it has not locked. The engine takes paths, not handles. |
| **Exit code when the lock is held** | 75 | 74 | Nothing is broken, and trying again later can succeed. A caller can tell the two apart. |
| **Exit code when memory or threads are refused** | 74, with a code name for each | 75, as for a held lock; 70, as for the oracle's own table | Trying again helps only when the limit is not the process's own. The suites that start two processes at once take 75 for the loser of the lock and would count such a refusal as a pass. 70 names a defect of the program. |
| **How the need for memory and threads is found** | Asked of the system, all at once, and given back | Reading the limits (`RLIMIT_AS`, `RLIMIT_NPROC`) and the free memory; threads tried one after another | Several limits apply together, and only the kernel knows which. Threads tried one after another show that one can be had, not `S` at once. |
| **What the memory check counts** | A lower bound of what a run allocates | The table alone; the largest amount a run can reach | The table alone says nothing about a large batch, whose buffers can exceed it many times. The largest amount depends on how vectors grow and on the allocator, and a check for it would refuse runs that complete. Given up: a run between the bound and its real need still aborts. |
| **Creating the sinks** | After `assemble`, followed by one directory sync, in a function over a `Storage` | Opening them first; leaving creation to the engine's first use; a system call trace as the only test | Opened first, a refused start leaves empty files. Left to the engine, a savepoint may be durable before the sinks' names are. |
| **Epoch of the resume point** | From the CHECKPOINT record restore read | From the image step 7 read; `last_epoch` less `epochs_committed` | The first reports what should have been resumed. The second is wrong when epoch numbers have gaps. |

## 8. Open Questions & Future Decisions

### Cross-segment requests

Needs this design meets in the engine. None blocks the slice, and each is for the owning segment to decide.

| # | Segment | Need | What the card year does without it |
|---|---|---|---|
| 1 | `NC-CORE-STATE`, `NC-CORE-RT` | Bind a savepoint to its ingress at restore, at least by comparing `barrier_timestamp_ns` | §5.2, §5.4 |
| 2 | `NC-CORE-ABI` | An option that refuses records without a CRC, control records included | `card.edge` for data records; the ingress hash for control records |
| 3 | `NC-CORE-RT` | Dirty marking by the pages a tick handler wrote | Full-table commits, measured |
| 4 | `NC-CORE-ABI` | Record emission (Operator ABI v2, `NC-CORE-ABI-057`) | Results other than approvals are read from the export |
| 5 | `NC-CORE-RT` | Access to a second slot with dirty tracking, or a guard on `apply_batch(&StateTable)`, whose writes to other slots are not marked dirty | Not used |
| 6 | `NC-CORE-ABI` | A reason code chosen by the application on `REJECT` | One reason, 11; the cause is found again from the dead letter |
| 7 | `NC-CORE-STATE` | An exclusive lock on the savepoint base, or a documented statement that the caller must provide one | The lock of §5.4 |
| 8 | `NC-CORE-ABI` | A bound on how far a CHECKPOINT's epoch id may jump ahead, or a report that it did | The end checks expose it (§5.5) |
| 9 | `NC-CORE-STATE` | A digest of the committed egress and dead letters per epoch, in the savepoint header, compared at restore | Damage to committed sinks is found by verifying a finished run (§5.2) |
| 10 | `NC-CORE-STATE` | Restore refuses an image of epoch 0, or tests its barrier record like that of any other | Step 7 refuses it (§5.4) |

### Deferred

1. Whether a year may change its version a second time: `first.manifest` would itself be a successor manifest, and a start would follow the chain (`../rules/year-change-design.md` §14).

## 9. Specification Facets

| Facet | Owns |
|---|---|
| `OPS` | §3: operators, masks, scratch, verdicts, `card.limit` included |
| `TICK` | §4: the settlement handler |
| `SETTLE` | §4.1: which approvals a step visits, what a late fee reads, and the look for holds at their end |
| `RUN` | §2, §5: interface, binding, lock, start and resume, a process that applies the version before, a year with a second manifest, end of run, errors |

The lines of versions 7 (§11), 8 (§12), 9 (§13), 10 (§14), 11 (§15), 12 (§16), 13 (§17), 14 (§18), 17 (§21) and 18 (§22) stand at the end of `engine-specs.md`, each in the facet of its subject.

Some lines state a property of the source text and are tested by a scan of it in the leaf's tests: `NC-GYM-CARD-ENGINE-OPS-029`, `NC-GYM-CARD-ENGINE-TICK-008`, `NC-GYM-CARD-ENGINE-TICK-009` and `NC-GYM-CARD-ENGINE-RUN-004`. The lines on allocation (`NC-GYM-CARD-ENGINE-OPS-031`, `NC-GYM-CARD-ENGINE-OPS-078`, `NC-GYM-CARD-ENGINE-TICK-013`) are tested twice. The leaf's tests scan the source: no operator, no listed function an operator calls and no file of the handler's module names a way to allocate. The scan does not see an allocation inside a function of another module. The allocation test of the proof leaf does: it counts the allocations inside every call of an operator and of the handler (`../proof/proof-design.md` §11.4). The scans for `Settlement` also read the file of the queue of §4.1, whose construction allocates; the tests name these allocations as exceptions, and `NC-GYM-CARD-ENGINE-SETTLE-079` is tested on the buffers themselves.

## 10. References

- `../rules/rules-design.md`; `../rules/account-openings-design.md`; `../rules/mid-year-rule-design.md`; `../rules/year-change-design.md`; `../rules/approval-parts-design.md`; `../decisions/intake-and-settlement.md`; `../world/world-design.md`; `../proof/proof-design.md`
- `docs/intent/core/abi/abi-design.md` §4 to §9; `docs/intent/core/runtime/runtime-design.md` §2 to §7; `docs/intent/core/state/state-design.md` §4 to §6
- `docs/intent/zoo/ants/ants-design.md` §2.3, §5: another tick handler with run constants and mixed slot kinds

## 11. Rules Version 7

Reversal and clearing in parts are the rules of `../rules/approval-parts-design.md`. They change three places of the program: one check more at `card.edge`, another intake at `card.issuer`, and three rules in place of one in settlement. The chain, the partitions, the masks and the scratch bytes are those of version 6, and so is all that the network does for a late issuer. The program runs the versions 1 to 18, 20 and 21 (`NC-GYM-CARD-ENGINE-RUN-274`).

### 11.1 Operators

| Operator | `CLEARING` | `REVERSAL` |
|---|---|---|
| `card.edge` | the checks of version 6, but `part` can be 0 to 31 and `more` 0 or 1 (`NC-GYM-CARD-ENGINE-OPS-111`) | the checks of an `ADVICE` |
| `card.network`, `card.limit` | nothing (`NC-GYM-CARD-ENGINE-OPS-117`) | nothing |
| `card.issuer` | `../rules/approval-parts-design.md` §6 (`NC-GYM-CARD-ENGINE-OPS-114`), `DROP` | §6 there (`NC-GYM-CARD-ENGINE-OPS-115`), `DROP` (`NC-GYM-CARD-ENGINE-OPS-116`) |

For every other kind the four do what they do at `R = 6` (`NC-GYM-CARD-ENGINE-OPS-112`, `NC-GYM-CARD-ENGINE-OPS-118`). Below version 7 kind 8 and a clearing with one of the two bytes set are rejected at index 0 (`NC-GYM-CARD-ENGINE-OPS-113`).

The new fields `parts` and `reversed_amount` lie in bytes `24..32` of APPROVAL, inside the mask of `card.issuer`. No operator owns more than before. Because the mask covers these bytes at every version, ownership verification does not see a write to them below version 7, and a line forbids it (`NC-GYM-CARD-ENGINE-OPS-119`).

- **The bit of a part.** `card.issuer` reads the bit of the record's `part` in `parts`. When it is set, the leg changes nothing. The shift is made only for a `part` of 31 or less, since a shift by 32 or more panics in a debug build. `card.edge` has checked the number, and a direct call with a greater one has no effect (`NC-GYM-CARD-ENGINE-OPS-121`).
- **No look at the state.** `state`, `response`, `posted` and `hold` are settlement's bytes, outside the mask. The issuer takes a part or a reversal in the same way before the request, while the approval is open and after its end.
- **An advice after a part or a reversal.** It sets its bit and leaves the rest of the slot, as at `R = 6`. What follows for an approval by the network is settlement's (`../rules/approval-parts-design.md` §7).
- **Nothing remembered.** Which parts were taken stands in the slot, so a repeat is recognised after a restart as before it, also when no TICK stood between the first record and the CHECKPOINT (`NC-GYM-CARD-ENGINE-OPS-120`).

### 11.2 Settlement

`Settlement` applies *Confirm*, *Post*, *Release*, *Over-clearing* and *Expire* to an approval in this order (`NC-GYM-CARD-ENGINE-TICK-061`). *Confirm* is that of version 6, so an approval by the network waits for its advice. At `R <= 6` the handler applies the two rules of `rules-design.md` §6.3 and the expiry, and what version 7 adds to the slot has no influence (`NC-GYM-CARD-ENGINE-TICK-064`).

It writes the bytes that it writes at `R = 6`: on APPROVAL and LEDGER `state`, `response`, `flags`, `hold`, `posted` and `settled_s` of an approval, and the fields of LEDGER that a posting writes. It never writes `parts`, `reversed_amount` or a bit of `legs` (`NC-GYM-CARD-ENGINE-TICK-062`). Byte 51 is reserved up to version 8, so it is left alone (`NC-GYM-CARD-ENGINE-TICK-063`).

- **Exact differences.** `clearing_amount − posted` and `request_amount − reversed_amount − posted` are formed in 64 bits, where neither can overflow. A table that no stream produces, for example one with `posted` above `clearing_amount`, gives no posting and no panic (`NC-GYM-CARD-ENGINE-TICK-065`).
- **The amount a step posts.** The post rule holds the difference `d` in a local variable. It is the value that later areas need (`../rules/approval-parts-design.md` §11), and nothing in the table keeps it.

### 11.3 Which approvals can be due

At `R >= 7` an approval is due when one of the first four rules would change it (`NC-GYM-CARD-ENGINE-SETTLE-112`). An approval by the network that waits for its advice is not, also when a reversal is in its slot: no rule changes it before the advice or a part comes. What §4.1 says of the index carries over:

- After a step none is due. An open approval then has nothing unposted, no final part, and a `hold` equal to its rest. An ended one has nothing unposted, and `OVER_CLEARED` where it belongs. An expiry makes none due: the hold it ends was above 0, so the approval is not over-cleared.
- Until the next step an approval becomes due only by an `AUTH_RECORD`, a `CLEARING`, an `ADVICE` or a `REVERSAL` addressed to it, or because the step closes a window that contains its number.

So the wrapper around the source notes the slots of kind 8 as well (`NC-GYM-CARD-ENGINE-SETTLE-111`). A reversal is often the only record of a window for its approval, and a source that does not note it leaves the hold as it was until the next full scan (`NC-GYM-CARD-ENGINE-SETTLE-113`).

- **The look for holds at their end** passes over an approval to which one of the four rules applies, as at version 4, so a defect of the index does not turn a release into an expiry (`NC-GYM-CARD-ENGINE-SETTLE-114`).
- **The check on the index** in a build with debug assertions covers the four rules (`NC-GYM-CARD-ENGINE-SETTLE-115`). The exemption for a posted clearing of 0 cents is not needed: such a clearing makes no difference between `clearing_amount` and `posted`.
- **Parts in a queue.** Several parts of one approval in one pull note one slot several times. The approval is visited once.
- **Restarts.** The set of the parts, the reversed total, the hold and the confirming step are all in the slot, so a run resumed between two parts goes on as one that never stopped (`NC-GYM-CARD-ENGINE-SETTLE-116`).

### 11.4 Interface

```rust
// consts
pub const PARTS: RangeInclusive<u8> = 0..=31; // CLEARING.part, from rules version 7 on
pub mod approval_state { /* 0 to 4 */ pub const REVERSED: u8 = 5; } // from rules version 7 on
pub mod approval_legs { // bits 0 to 2, and from rules version 7 on:
    pub const FINAL_PART: u8 = 1 << 3;
    pub const SECOND_FINAL_PART: u8 = 1 << 4;
    pub const REVERSAL: u8 = 1 << 5;
}

// record
pub enum RecordKind { /* 1 to 7 */ Reversal = 8 }
/// The sealed `REVERSAL` record; `total` is the total reversed so far.
pub fn reversal(sequence_id: u64, timestamp_ns: u64, leg: LegFields, total: i64) -> WireRecord;
/// The sealed `CLEARING` record of one part.
pub fn clearing_part(sequence_id: u64, timestamp_ns: u64, leg: LegFields, amount: i64, part: u8, more: bool) -> WireRecord;

// layout
impl<S: SlotRead> LegPayload<S> { // of a CLEARING, from rules version 7 on
    pub fn part(&self) -> u8; // 16
    pub fn more(&self) -> u8; // 17
}
impl<S: SlotRead> ApprovalSlot<S> { // from rules version 7 on
    pub fn parts(&self) -> u32;           // 24
    pub fn reversed_amount(&self) -> u32; // 28
}
```

`LegFields` stands for the five fields that the payment legs share: `account_slot`, `approval_slot`, `merchant`, `mcc` and `issuer`.

- **Kinds.** Code 8 names `Reversal` for versions 7 to 18, 20 and 21 and no kind for any other number (`NC-GYM-CARD-ENGINE-RUN-277`). `Reversal` is addressed to `SlotKind::Approval` and its name is `REVERSAL`. `RecordKind::all` holds for 7 and 8 the seven kinds of version 6 and `Reversal`.
- **Payload.** `reserved_is_zero()` of a `LegPayload` looks for a `CLEARING` from version 7 on at payload bytes 18 to 63, and `card.edge` judges the two values before them. For a `REVERSAL` it looks at 16 to 63.
- **Slots.** At version 7 `fields`, `field`, `reserved` and `byte_name` know the two new fields of APPROVAL (`NC-GYM-CARD-ENGINE-RUN-278`).
- **Parameters.** The bound on `N` depends on `R` (`NC-GYM-CARD-ENGINE-RUN-271`, `NC-GYM-CARD-ENGINE-RUN-272`, `NC-GYM-CARD-ENGINE-RUN-273`). A refusal of `N` keeps its place, before that of `R`.

### 11.5 A process that applies another version

A year can change its version from 4 to 5 or from 5 to 6 (§5.7, §5.8), and no change to or from 7 is defined. So under a manifest that names 7 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-275`), and 7 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-276`). `unchecked_change` switches off neither refusal. `start` with `apply_version` 7 under a manifest of version 7 is a run like any other.

### 11.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where parts and reversals are taken** | `card.issuer` | An operator of its own between limit and issuer | The bytes lie in the issuer's mask and the issuer takes the clearing already. A second operator could not own a part of `legs`. |
| **Noted kinds** | 3, 4, 7 and 8 | A full scan at every TICK from version 7 on | A scan reads every approval at every TICK. |
| **An approval that the index missed** | Left as it is by the look for expiries | Released there | It would hide the defect, as §4.1 says for a missed posting. |

## 12. Rules Version 8

Interest is the rules of `../rules/interest-design.md`. It is work of settlement but for one field that the opening brings. The chain, the partitions, the masks and the scratch bytes are those of version 7, and nothing is asked of the engine.

### 12.1 Operators

`card.edge` checks the rate of an opening (`NC-GYM-CARD-ENGINE-OPS-131`), and `card.issuer` writes it into AUTH `6..8` when it opens the account (`NC-GYM-CARD-ENGINE-OPS-133`). A repeated opening changes nothing (`NC-GYM-CARD-ENGINE-OPS-134`). For every other record the four operators do what they do at `R = 7` (`NC-GYM-CARD-ENGINE-OPS-132`), and the credit decision does not read the rate (`NC-GYM-CARD-ENGINE-OPS-136`).

- **Bytes that a mask covers and no operator may write.** The mask of `card.limit` is `40..48` for every kind of slot. On LEDGER these bytes are `interest_sum`. Ownership verification sees no write of `card.limit` to them, so a line forbids it (`NC-GYM-CARD-ENGINE-OPS-135`). The operator addresses AUTH slots alone, and a `PAYMENT`, the one record addressed to LEDGER, passes it untouched.
- **A rate that the edge did not check** can come only in a direct call. It has no effect beyond the slot's issuer bytes (`NC-GYM-CARD-ENGINE-OPS-137`).

### 12.2 Settlement

A step follows the order of `../rules/interest-design.md` §6.1 (`NC-GYM-CARD-ENGINE-TICK-071`). For each account it has the amounts `d` of the post rule already in a local variable (§11.2). Their sum over the account's approvals is what is *fresh*, and it lives until the step has closed its last day (`NC-GYM-CARD-ENGINE-TICK-074`). It is no state: at the next TICK it starts at 0 (`NC-GYM-CARD-ENGINE-SETTLE-132`).

| Slot | Also written at `R >= 8` |
|---|---|
| LEDGER | `40..48` (`interest_sum`), `57..58` (`grace`) |
| STATEMENT | `56..64` (`interest_sum`) |

No other byte is added (`NC-GYM-CARD-ENGINE-TICK-072`), and below version 8 none of them has an influence (`NC-GYM-CARD-ENGINE-TICK-073`).

- **Every account on every closed day.** The addition reads LEDGER, AUTH and the last statement of the account, and no approval. An account without a record in the window is not skipped (`NC-GYM-CARD-ENGINE-TICK-076`). A step visits the approvals that it visits at version 7, those of the network included, and which ones it visits changes no sum (`NC-GYM-CARD-ENGINE-SETTLE-133`).
- **The division.** The product can need 77 bits and is formed in `u128`, or by the two terms of `../rules/interest-design.md` §5. Either gives the value (`NC-GYM-CARD-ENGINE-TICK-075`). Nothing here uses a floating-point number (`NC-GYM-CARD-ENGINE-TICK-079`).
- **The order of a day** shows in no stream when a due day meets a cycle day, because the two never do. A table that no stream produces shows it (`NC-GYM-CARD-ENGINE-TICK-077`).
- **Damaged tables** within the bounds give no panic (`NC-GYM-CARD-ENGINE-TICK-078`). A sum or balance beyond them is outside the rules.
- **Restarts.** The sum, the two marks and the rate are in slots, so a run resumed between two days of a cycle goes on as one that never stopped (`NC-GYM-CARD-ENGINE-SETTLE-131`).

### 12.3 Interface

```rust
// consts, from rules version 8 on
pub const RATE_MAX: u16 = 10_000;
pub const RATE_DENOMINATOR: i64 = 3_650_000; // 365 days times 10,000 hundredths of a percent
pub mod grace { pub const CHARGED_FROM_START: u8 = 1; pub const NOT_PAID_IN_FULL: u8 = 2; }
pub mod statement_flags { /* 1 */ pub const NO_GRACE: u8 = 2; }

// record
/// The sealed `ACCOUNT_OPEN` record with a rate.
pub fn account_open_at(sequence_id: u64, timestamp_ns: u64, slot: u32, limit: i64, cycle_day: u8, rate: u16) -> WireRecord;

// layout, from rules version 8 on
impl<S: SlotRead> AccountOpenPayload<S> { pub fn rate(&self) -> u16; }       // 2
impl<S: SlotRead> AuthSlot<S> { pub fn rate(&self) -> u16; }                 // 6
impl<S: SlotRead> LedgerSlot<S> { pub fn interest_sum(&self) -> i64;          // 40
                                  pub fn grace(&self) -> u8; }                // 57
impl<S: SlotRead> StatementSlot<S> { pub fn interest_sum(&self) -> i64; }     // 56

// settle
/// The interest of a cycle, in cents, for a sum of 0 or more: `sum * rate / RATE_DENOMINATOR`, truncated.
pub fn interest(sum: i64, rate: u16) -> i64;
```

- **Kinds.** Version 8 has the record kinds of version 7 (`NC-GYM-CARD-ENGINE-RUN-291`).
- **Payload.** From version 8 on `reserved_is_zero()` of an `AccountOpenPayload` looks at payload byte 1 and at 4 to 63, and `card.edge` judges the rate between them. Below version 8 the two bytes of the rate are reserved like the others (`NC-GYM-CARD-RULES-WIRE-076`), so the function takes the rules version, and `card.edge` and `world::check` both pass it.
- **Slots.** `fields`, `field`, `reserved` and `byte_name` know the four new fields (`NC-GYM-CARD-ENGINE-RUN-292`). STATEMENT has no reserved byte left.
- **Parameters.** The run parameters and their bounds are those of version 7.

### 12.4 A process that applies another version

No change of version to or from 8 is defined. Under a manifest that names 8 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-293`), and 8 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-294`). `unchecked_change` switches off neither refusal.

### 12.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What is fresh** | A sum in a local variable of the step | A field on LEDGER | It has a meaning within one step only, and LEDGER has no room for it. |
| **Who writes the rate** | `card.issuer` | An operator of its own | Bytes 6 and 7 lie in its mask, and it opens the account already. |
| **The mask of `card.limit`** | As it is, with a line that forbids a write to LEDGER | A mask for each kind of slot | A mask covers every kind of slot. Another one is a request to the engine for a write that no code makes. |
| **Accounts with a rate of 0** | Treated like the others | Skipped | Their sums and marks are part of the outcome (`../rules/interest-design.md` §14). |

## 13. Rules Version 9

Merchant refunds are the rules of `../rules/refunds-design.md`. They bring one kind of slot, one check more at `card.edge`, one intake more at `card.issuer`, two fields that settlement writes at a posting and another reading of the due test. The chain, the partitions, the masks and the scratch bytes are those of version 8, and nothing is asked of the engine.

### 13.1 Operators

| Operator | `REFUND` |
|---|---|
| `card.edge` | the checks of `../rules/refunds-design.md` §4 (`NC-GYM-CARD-ENGINE-OPS-151`) |
| `card.network`, `card.limit` | nothing (`NC-GYM-CARD-ENGINE-OPS-154`) |
| `card.issuer` | §6 there, `DROP` (`NC-GYM-CARD-ENGINE-OPS-153`) |

For every other kind the four do what they do at `R = 8` (`NC-GYM-CARD-ENGINE-OPS-152`).

- **Masks on the new slot.** The bytes 0 to 19 that `card.issuer` writes on a REFUND slot lie in its mask `0..32`. The masks of `card.network` (`32..40`) and `card.limit` (`40..48`) cover free bytes there. Ownership verification sees no write of the two to them, so a line forbids it.
- **Nothing remembered.** Whether a refund was received stands in its slot, so a repeat is recognised after a restart as before it, also when no TICK stood between the record and the CHECKPOINT (`NC-GYM-CARD-ENGINE-OPS-155`).
- **More refunds than places.** `card.edge` rejects a record whose slot belongs to the next account, and the host one whose slot is not in the table. The pipeline counts neither. The summary of a run does, from the dead letters (`../proof/proof-design.md` §19.1).

### 13.2 Settlement

A step follows `../rules/refunds-design.md` §7, and §11 there where it charges interest (`NC-GYM-CARD-ENGINE-TICK-091`). It writes these bytes beside those of version 8 and no other (`NC-GYM-CARD-ENGINE-TICK-092`):

| Slot | Also written at `R >= 9` |
|---|---|
| APPROVAL | `32..36` (`last_cycle_posted`), `51..52` (`last_cycle`) |
| REFUND | `48..51` (`state`, `marks`, `credited_cycle`), `52..60` (`credited_day`, `new_part`) |

APPROVAL `32..36` lies in the mask of `card.network`, which writes there on AUTH and LEDGER slots alone. The handler runs while no operator does, as for `payments_window` of LEDGER.

- **The amount a step posts** is the local variable `d` of the post rule (§11.2). The two fields of the approval are written where `d` is added to `posted`.
- **What is fresh.** At version 8 it is the sum of these amounts (§12.2). At version 9 a refund that the same step credits can have taken back a part of one, so the sum is formed after the refunds are credited, by `NC-GYM-CARD-RULES-REFUND-086` (`NC-GYM-CARD-ENGINE-TICK-097`). A day's addition of a free cycle and the full-balance test read the account's refunds of the current cycle as well (`../rules/refunds-design.md` §11).
- **Exact sums.** `T`, `T_new` and the balances are formed in 64 bits. A table that no stream produces, for example one whose `last_cycle_posted` is above `posted`, gives no panic (`NC-GYM-CARD-ENGINE-TICK-093`).
- **The due test on hand-made tables.** It comes before the cycle close of its day (`NC-GYM-CARD-ENGINE-TICK-095`), and the fee it sets is bounded by the 16 bits of `cycle_late_fee` and by the required amount, not by the printed minimum (`NC-GYM-CARD-ENGINE-TICK-096`).
- **What a refund and a due test read.** Both need the refunds of one account: the first those that name one approval, the second those of the current cycle. The handler may read the account's `F` slots, or keep an index. The table must not depend on which (`NC-GYM-CARD-ENGINE-TICK-094`). With 66 places and at most one due test per account and day a plain read is enough; it is needed only for an account with a waiting refund or on its due day.

### 13.3 Which refunds wait

A step has to find the waiting refunds without reading every REFUND slot. What §4.1 says of approvals carries over:

- After a step none waits. Until the next step a refund comes to wait only by a `REFUND` record addressed to its slot.
- The wrapper around the source notes the slots of kind 11 as well (`NC-GYM-CARD-ENGINE-SETTLE-141`). A full scan reads the REFUND slots too (`NC-GYM-CARD-ENGINE-SETTLE-142`): the first step of a process makes one, so a refund that an image holds as waiting is credited by the first step of the next life (`NC-GYM-CARD-ENGINE-SETTLE-143`).
- Refunds that are noted are credited account by account in ascending number, whatever their order in the queue (`NC-GYM-CARD-ENGINE-SETTLE-144`).
- In a build with debug assertions a refund that still waits at the end of a step panics with its slot (`NC-GYM-CARD-ENGINE-SETTLE-145`).

A run resumed between a posting, a refund and the due day goes on as one that never stopped (`NC-GYM-CARD-ENGINE-SETTLE-146`). In a well-formed stream no barrier has a waiting refund, since a CHECKPOINT follows a TICK. A program that forgets one at a restart is found by edited streams alone (`../proof/proof-design.md` §19.6).

### 13.4 Interface

```rust
// consts
pub const REFUNDS_PER_ACCOUNT_MAX: u32 = 65_535;
pub mod refund_marks { pub const OVER_REFUNDED: u8 = 1; pub const NOT_POSTED: u8 = 2; pub const AFTER_TEST: u8 = 4; }

// record
pub enum RecordKind { /* 1 to 8 */ Refund = 11 }
/// The sealed `REFUND` record. `leg.approval_slot` 0: the refund names no purchase.
pub fn refund(sequence_id: u64, timestamp_ns: u64, slot: u32, leg: LegFields, amount: i64) -> WireRecord;

// wire
pub enum SlotKind { /* World, Auth, Ledger, Statement, Approval */ Refund } // last in slot order
pub enum SlotId { /* as before */ Refund { account: u32, number: u32 } }
impl RunConstants {
    pub fn refunds_per_account(&self) -> u32;          // 0 below rules version 9
    pub fn refund(&self, account: u32, number: u32) -> u32;
}

// layout, from rules version 9 on
impl<S: SlotRead> ApprovalSlot<S> {
    pub fn last_cycle_posted(&self) -> u32;            // 32
    pub fn last_cycle(&self) -> u8;                    // 51
}
impl<S: SlotRead> RefundSlot<S> {
    pub fn legs(&self) -> u8;                          // 0
    pub fn approval_slot(&self) -> u32;                // 4
    pub fn refund_amount(&self) -> u32;                // 8
    pub fn refund_s(&self) -> u32;                     // 12
    pub fn merchant(&self) -> u32;                     // 16
    pub fn state(&self) -> u8;                         // 48
    pub fn marks(&self) -> u8;                         // 49
    pub fn credited_cycle(&self) -> u8;                // 50
    pub fn credited_day(&self) -> u32;                 // 52
    pub fn new_part(&self) -> u32;                     // 56
}
```

- **Parameters.** `RunConstants::new` takes `F` from `refunds_per_account` of the manifest. It refuses one above 65,535 after `N` and before the size of the table (`NC-GYM-CARD-ENGINE-RUN-301`), and a table that is too large (`NC-GYM-CARD-ENGINE-RUN-302`).
- **A manifest that counts more refunds for an account than it has places for** is refused at the start (`NC-GYM-CARD-ENGINE-RUN-303`).
- **Kinds.** Code 11 names `Refund` from version 9 on, codes 9 and 10 no kind below version 11 (`NC-GYM-CARD-ENGINE-RUN-304`, `NC-GYM-CARD-ENGINE-RUN-331`). `RecordKind::all(9)` holds the eight kinds of version 8 and `Refund`. `Refund` is addressed to `SlotKind::Refund` and its name is `REFUND`.
- **Slots.** `locate` gives a `SlotId::Refund` for the slots after the approvals from version 9, on and at no lower one (`NC-GYM-CARD-ENGINE-RUN-305`). `fields`, `field`, `reserved` and `byte_name` know its fields and the two of APPROVAL (`NC-GYM-CARD-ENGINE-RUN-306`).

### 13.5 A process that applies another version

No change of version to or from 9 is defined. Under a manifest that names 9 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-307`), and 9 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-308`). `unchecked_change` switches off neither refusal. The table of version 9 has another length than that of any lower version, so an image of one would not fit the other in any case.

### 13.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where refunds are taken** | `card.issuer` | An operator of its own; `card.network`, which takes payments | The bytes lie in the issuer's mask. A fifth operator adds nothing that the four do not do. The network's mask has eight bytes, which cannot hold a refund. |
| **Finding the waiting refunds** | The index that finds approvals to post, with one kind more | A scan of the REFUND slots at each TICK | A scan would read 66,000 slots at each TICK of the set `year`. |
| **A refund of an earlier life** | Found by the full scan of the first step | A list in the image | The slot says that it waits. A list would be a second truth. |

## 14. Rules Version 10

How a card was presented is the matter of `../rules/front-of-path-design.md`. A run of version 10 has the chain, the slot masks, the settlement and the interface to the engine that a run of version 9 has. Three things differ: `card.edge` computes a keyed value and rejects a leg that is refused, it owns a scratch byte and says there what a leg that passes proves, and `card.issuer` writes one byte more of an approval. Settlement does the same at both (`NC-GYM-CARD-ENGINE-TICK-101`), and which approvals are due does not change (`NC-GYM-CARD-ENGINE-SETTLE-161`).

### 14.1 `card.edge` rejects, and owns a scratch byte

| | `R <= 9` | `R >= 10` |
|---|---|---|
| Owned slot bytes | none | none |
| Owned scratch bytes | none | byte 0 |

The declaration depends on the run constants the operator is built with (`NC-GYM-CARD-ENGINE-OPS-003`, `NC-GYM-CARD-ENGINE-OPS-161`); the rest of the chain is declared as at version 9 (`NC-GYM-CARD-ENGINE-OPS-181`). Below version 10 it is what it was, so a chain of a lower version is the same chain. Every operator has a scratch byte of its own index now but the last.

**A refused leg is a `REJECT`.** `card.edge` makes all checks of `rules-design.md` §3.4 and of `../rules/front-of-path-design.md` §2 first. A leg that passes them is well formed and has its value computed. When the leg is refused by §3 there, `card.edge` returns `REJECT`, as for a malformed one, and the host writes the record to the dead letters with reason 11 and operator index 0 (`NC-GYM-CARD-ENGINE-OPS-162`, `NC-GYM-CARD-ENGINE-OPS-167`). A malformed leg costs no hash.

The engine needs nothing new for it. `REJECT` is valid at operator index 0 before any write to a slot or a scratch byte (`NC-CORE-ABI-053`), the record travels on as a tombstone that no later operator is called for (`NC-CORE-RT-014`), and `card.edge` writes its scratch byte only on a leg that passes (`NC-GYM-CARD-ENGINE-OPS-164`). So `card.network` counts nothing, `card.limit` counts nothing and `card.issuer` logs nothing: none of them is called.

On an authorization leg that passes, `card.edge` leaves the result in `op_scratch[0]`:

| `op_scratch[0]` | Meaning |
|---|---|
| 1 | proven |
| 2 | claimed |

It does so on both legs, `AUTH_DECIDE` and `AUTH_RECORD` (`NC-GYM-CARD-ENGINE-OPS-163`). On every other record it writes nothing (`NC-GYM-CARD-ENGINE-OPS-165`), and the operators after it write no byte of a record but their own scratch byte (`NC-GYM-CARD-ENGINE-OPS-182`). It reads no slot, at this version as at any other (`NC-GYM-CARD-ENGINE-OPS-166`).

**Why at the first operator.** The value is a statement about the record, like the CRC and the address, and needs no slot. It is also the one place where a request can be refused before it has cost the account anything: `card.network` raises `network_next`, `card.limit` counts, and `card.issuer` takes a log entry, each before the next one is asked.

### 14.2 The operators after it

**`card.network`, `card.limit` and `card.issuer` treat an `AUTH_DECIDE` as they do at version 9**, whatever `op_scratch[0]` holds (`NC-GYM-CARD-ENGINE-OPS-174`). A later version that has a rule for claimed requests finds the byte there.

**`card.issuer`** writes for an `AUTH_RECORD` also `presentation`, byte 1 of the approval, with the other fields of the leg and under the same condition, that bit 0 of `legs` was clear (`NC-GYM-CARD-ENGINE-OPS-173`, `NC-GYM-CARD-ENGINE-OPS-183`). The byte is `entry_mode` and the authentication code from the record and the result from `op_scratch[0]`.

**A missing note shows.** `op_scratch` is 0 when a record comes from the source. Where the byte is neither 1 nor 2, `card.issuer` stores the result 3, which no correct chain ever stores, and VF1 reports the approval. A chain in which `card.edge` does not write its byte is found by the first record leg.

Byte 1 of an APPROVAL slot lies in the mask of `card.issuer` at every version. Ownership verification does not see a write there below version 10, so a line forbids it (`NC-GYM-CARD-ENGINE-OPS-176`).

### 14.3 The key and the hash

HMAC-SHA-256 begins with two blocks that hold nothing but the key. They are hashed once, when the operator is built, and the two states of 32 bytes each are run constants like the others (`NC-GYM-CARD-ENGINE-OPS-177`). A value then takes two blocks: one for the message with its padding, one for the outer hash. That holds for the 43 bytes of a leg with a mark of version 13 as well (`FRONT-012`). `value` needs no version for them: a leg of an earlier version that is let in has zeros there. No allocation is made for it (`NC-GYM-CARD-ENGINE-OPS-178`), and no panic is possible, whatever the record holds (`NC-GYM-CARD-ENGINE-OPS-179`).

- **The hash** is that of the crate `sha2`, which the package has already for the digests of files. The keyed construction is written out in module `wire`, since the two saved states are the point of it and no crate for it is in the workspace.
- **The comparison** takes all eight bytes at once. It needs no constant time: the key is printed in the rules, and nothing here is a secret.
- **The oracle** has a hash of its own, written from RFC 6234, because it may depend on no crate (`card-year-design.md` §3).
- **The platform.** `sha2` picks the instructions of the processor when the program runs. The result is the same on each, and a measurement names the machine (`../proof/proof-design.md` §20.6).

**What it costs is not known.** An approved request without parts, a reversal or a refund has four data legs at most, and two of them now take two blocks each. `gym/card-year/RESULTS.md` has a median of 200 ns for one decision, over the streams `slice` and `year`, at the revision and on the machine that it names. Beside that, four blocks of SHA-256 are not a small part. No figure is given here, because none was measured. `../proof/proof-design.md` §20.6 says what is to be measured and where the result goes.

### 14.4 Interface

```rust
// consts
pub const EVIDENCE_KEY: [u8; 32] = *b"nanocrick card year evidence key";
pub mod entry_mode { pub const CHIP: u8 = 1; pub const CONTACTLESS: u8 = 2; pub const SWIPE: u8 = 3;
    pub const KEYED: u8 = 4; pub const ON_FILE: u8 = 5; pub const ONLINE: u8 = 6; }
pub mod evidence { pub const PRESENT: u8 = 1; pub const NO_RESULT: u8 = 1 << 1; pub const CONFIRMED: u8 = 2 << 1; }

// record
#[repr(u8)] pub enum Proof { Proven = 1, Claimed = 2, Refused = 3 } // `Refused` is never written
/// The two states of HMAC-SHA-256 after the blocks of `EVIDENCE_KEY`.
pub struct EvidenceKey { /* private */ }
impl EvidenceKey { pub fn new() -> Self;
    /// The evidence value of an authorization leg, whatever the leg carries.
    pub fn value(&self, record: &WireRecord) -> [u8; 8];
    /// What a well formed authorization leg proves.
    pub fn judge(&self, record: &WireRecord) -> Proof; }

// layout
impl<S: SlotRead> LegPayload<S> { // of an authorization leg, from version 10 on
    pub fn entry_mode(&self) -> u8;        // 20
    pub fn evidence(&self) -> u8;          // 21
    pub fn evidence_value(&self) -> [u8; 8]; // 24
}
impl<S: SlotRead> ApprovalSlot<S> { pub fn presentation(&self) -> u8; } // 1, from version 10 on
```

- **Kinds.** The kinds of version 10 are the nine of version 9 (`NC-GYM-CARD-ENGINE-RUN-321`).
- **Response codes** are those of version 9. Code 8 is free.
- **Slots.** At version 10 `fields`, `field`, `reserved` and `byte_name` know `presentation` as a field, and at every lower one byte 1 of APPROVAL as reserved (`NC-GYM-CARD-ENGINE-RUN-322`).
- **Payload.** `reserved_is_zero()` of a `LegPayload` looks, for an authorization leg at version 10, at payload bytes 22, 23 and 32 to 63. What a mode, an evidence byte and a value may hold is a check of its own.
- **Parameters.** Version 10 has the parameters of version 9 and refuses the same values (`NC-GYM-CARD-ENGINE-RUN-323`). The key is none of them.

### 14.5 A process that applies another version

No change of version to or from 10 is defined. Under a manifest that names 10 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-324`), and 10 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-325`). `unchecked_change` switches off neither. A life resumed between the two legs of a request, or between a refused request and a genuine one with its number, does what an uninterrupted one does, since all it needs is in the table (`NC-GYM-CARD-ENGINE-OPS-180`).

### 14.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where the value is computed** | `card.edge`, into a scratch byte | `card.issuer` and `card.network`, each for itself; an operator of its own before the network | Computing it twice doubles the cost and gives the two parties a way to disagree. An operator of its own would move the indexes of all others and own no slot byte either |
| **When the byte is declared** | From version 10 on | At every version | A declaration that a chain does not use would hide a write there from ownership verification |
| **What a refused leg becomes** | `REJECT` at `card.edge` | `PASS` with a note, and a decline by `card.network` and `card.issuer`; `DROP` | A note reaches operators that count before they decide, so that a forger uses up what belongs to the cardholder. A `DROP` leaves no trace |
| **A scratch byte that was not written** | Stored as the result 3 | Stored as claimed | 3 is no value of a correct chain, so VF1 finds it |
| **The states after the key** | Kept as run constants | Hashed for each leg | Half of the blocks |
| **A cache of values for the second leg** | None | The value of the `AUTH_DECIDE` kept for its `AUTH_RECORD` | An operator remembers nothing (§3.4), and in a hostile stream the second leg is another record |
| **`presentation` and the record leg** | Written by `card.issuer` with the other fields | Written by `card.edge` | `card.edge` owns no slot byte, so that a rejection can never follow a write to one |

## 15. Rules Version 11

Disputes are the rules of `../rules/disputes-design.md`. They bring two record kinds, a slot kind, a field of the REFUND slot and work of settlement. The chain and the partitions are those of version 10, and nothing is asked of the engine.

### 15.1 Operators

`card.edge` checks a dispute record as `../rules/disputes-specs.md` lists it (`NC-GYM-CARD-ENGINE-OPS-191`), and a record of any other kind on a DISPUTE slot (`NC-GYM-CARD-ENGINE-OPS-192`). `card.issuer` writes the leg into bytes `0..27` of the slot (`NC-GYM-CARD-ENGINE-OPS-193`). `card.network` and `card.limit` pass both kinds untouched (`NC-GYM-CARD-ENGINE-OPS-194`).

- **Masks.** Bytes `0..27` lie in the zone of `card.issuer` on every slot (`../rules/rules-design.md` §4.1), so no mask changes. Bytes `32..40` lie in the zone of `card.network`. No operator writes there on a DISPUTE slot (`NC-GYM-CARD-ENGINE-OPS-195`); settlement writes them while no operator runs.
- **No egress.** A dispute record that passes is dropped, like a payment.
- **The rest is as before.** Records of the other kinds have the effect of version 10 (`NC-GYM-CARD-ENGINE-OPS-196`). A record that reaches the operator without the check of `card.edge` does no harm beyond its own bytes (`NC-GYM-CARD-ENGINE-OPS-197`).

### 15.2 Settlement

A step follows the order of `DISP-042` (`NC-GYM-CARD-ENGINE-TICK-111`).

| Slot | Also written at `R >= 11` |
|---|---|
| REFUND | `28..32` (`debit`) |
| DISPUTE | `27..64` |

On LEDGER a dispute changes `posted_balance`, `interest_sum` and `grace`, which settlement writes already. No other byte is added (`NC-GYM-CARD-ENGINE-TICK-112`).

- **Which slots a step reads.** An open dispute can lapse on any day and lowers the daily balance of its account, so a step that closes a day visits every DISPUTE slot with a claim (`NC-GYM-CARD-ENGINE-TICK-113`). An ended one is read when a statement of its account is judged. A step may keep a list of the slots in use; the list is no state and is made again after a restart (`NC-GYM-CARD-ENGINE-SETTLE-172`).
- **The kept book** (`../rules/disputes-design.md` §7) is worked out from the slots, at each credit and at each due test of an account with a dispute. The recursion descends to lower statements, to lower levels, and from a dispute to those that take over from it, which are later ones for any content of the slots. So it ends. A program that computes a value anew each time it is asked for takes exponential time. One that keeps each value once has at most `122 × 122` of each kind for an account (`NC-GYM-CARD-ENGINE-TICK-114`). Where it keeps them is outside the slot table and ends with the step.
- **After a restart** nothing but the slots is needed: a run that ended while a dispute was open goes on to the same tables (`NC-GYM-CARD-ENGINE-SETTLE-171`).
- **A refund beside a dispute.** A step that credits a refund reads what the disputes of its purchase have credited, for the `debit` and the new part (`../rules/disputes-design.md` §13.1). The kept book reads the refunds of the account in turn.
- **Accounts without a dispute** take the path of version 10 and give its bytes (`NC-GYM-CARD-ENGINE-TICK-115`).
- **Damaged tables.** For any content of the DISPUTE slots a step returns without a panic (`NC-GYM-CARD-ENGINE-TICK-116`). A `shown_on` or `closed_cycle` above `C` is to be read as `C`; what such a table is worth, the invariants say.

### 15.3 Interface

```rust
// consts, from rules version 11 on
pub const NOTICE_DAYS: u32 = 60;
pub const RESOLVE_DAYS: u32 = 90;
pub mod dispute_state { /* 0 to 11 as ../rules/disputes-design.md §4.3 */ }
pub mod dispute_marks { pub const SET_ASIDE: u8 = 1; }
pub mod statement_flags { /* 1, 2 */ pub const IN_DISPUTE: u8 = 4; }

// record
/// Sealed records of the kinds 9 and 10.
pub fn dispute_claim(sequence_id: u64, timestamp_ns: u64, slot: u32, amount: i64, claim: Claim) -> WireRecord;
pub fn dispute_verdict(sequence_id: u64, timestamp_ns: u64, slot: u32, account_slot: u32, amount: i64, verdict: u8) -> WireRecord;
pub struct Claim { pub account_slot: u32, pub approval_slot: u32, pub reason: u8, pub part: u8, pub shown_on: u8, pub posted_day: u32 }

// layout, from rules version 11 on
pub struct DisputeSlot<S>;                       // one function for each field of ../rules/disputes-design.md §4.3
impl RunConstants { pub fn disputes_per_account(&self) -> u32; pub fn dispute(&self, a: u32, k: u32) -> u32; }
```

- **Kinds.** Codes 9 and 10 are known from version 11 on and at no lower one (`NC-GYM-CARD-ENGINE-RUN-331`).
- **Slots.** The DISPUTE slots stand behind the REFUND slots. The slot of a dispute follows from the id plan (`NC-GYM-CARD-ENGINE-RUN-334`). `fields`, `field`, `reserved` and `byte_name` know the new kind and the bit (`NC-GYM-CARD-ENGINE-RUN-332`).
- **Parameters.** `RunConstants::new` takes `D` and refuses what `DISP-002` refuses (`NC-GYM-CARD-ENGINE-RUN-333`).

### 15.4 A process that applies another version

No change of version to or from 11 is defined, since the tables have another number of slots. Under a manifest that names 11 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-335`), and 11 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-336`). `unchecked_change` switches off neither refusal. An operator who tries to bring disputes into a running year sees, before a file of the run is changed,

```
CARD-E-VERSION: the stream is of rules version 10; rules version 11 applies to a whole run
```

and exit code 64. A manifest with too few places is refused as well (`NC-GYM-CARD-ENGINE-RUN-337`).

### 15.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who writes a claim** | `card.issuer` | An operator of its own; `card.network` | The bytes lie in its zone, and a claim goes to the issuer. |
| **Where the kept book lives** | In the memory of a step | In slots | Every value follows from the slots. A copy could disagree with them after a kill. |
| **What a step visits** | Every slot with a claim | Those with an open dispute | An ended dispute still counts for the statement that was open when it ended. |

## 16. Rules Version 12

Tokens and virtual card numbers are the matter of `../rules/tokens-design.md`. A run of version 12 has the operators of version 11 in the same order and with the same scratch bytes. Three things differ: two slot masks are wider, one record kind is new, and settlement ends numbers whose last month is over. The engine is as it is; no operator reads a second slot.

### 16.1 Two wider masks

| Operator | `R <= 11` | `R >= 12` | Line |
|---|---|---|---|
| `card.edge` | none | none | |
| `card.network` | `32..40`, `0x0000_00FF_0000_0000` | `32..40` and `48..56`, `0x00FF_00FF_0000_0000` | `NC-GYM-CARD-ENGINE-OPS-211` |
| `card.limit` | `40..48`, `0x0000_FF00_0000_0000` | the same | `NC-GYM-CARD-ENGINE-OPS-213` |
| `card.issuer` | `0..32`, `0x0000_0000_FFFF_FFFF` | `0..32` and `56..64`, `0xFF00_0000_FFFF_FFFF` | `NC-GYM-CARD-ENGINE-OPS-212` |

A chain of a lower version declares what it declared, so nothing changes for it. The four masks stay disjoint, and at version 12 they cover all 64 bytes.

**What the engine no longer guards.** A mask holds for every slot of the table. Bytes `48..64` are held for numbers on AUTH alone. On every other slot they are settlement's, or reserved:

| Slot | `48..56`, open to `card.network` | `56..64`, open to `card.issuer` |
|---|---|---|
| APPROVAL | `state`, `response`, `flags`, `last_cycle`, `hold` | `posted`, `settled_s` |
| LEDGER | `cycle_payments` | `past_due`, `grace`, `cycle_late_fee`, reserved `60..64` |
| STATEMENT | `payments` | `interest_sum` |
| REFUND | `state`, `marks`, `credited_cycle`, reserved byte 51, `credited_day` | `new_part`, reserved `60..64` |
| WORLD | reserved | reserved |

Up to version 11 ownership verification reports an operator that writes there. At version 12 it cannot, so lines forbid it (`NC-GYM-CARD-ENGINE-OPS-223`, `NC-GYM-CARD-ENGINE-OPS-224`), and a test hands single records to each operator alone and compares the whole slot (`../proof/proof-design.md` §22.3).

**What each operator reads.** `card.network` answers for a token from its own two words and cannot see whether the account is open, whether the virtual card has ended or what is left on it (`NC-GYM-CARD-ENGINE-OPS-225`). `card.issuer` cannot see the tokens (`NC-GYM-CARD-ENGINE-OPS-226`). No rule asks either for a byte of the other: `../rules/tokens-design.md` §5.2 has the network test a token before anybody asks for the account, and decline a virtual card for a late issuer.

### 16.2 `card.edge`

It lets a number pass that belongs to the account of the leg and rejects every other one, and it judges the form of a `CREDENTIAL` (`NC-GYM-CARD-ENGINE-OPS-214`). It rejects a refused leg as at `R = 11`, whatever number the leg carries. For both it computes the number from the account and compares, one division and a check digit. It never computes an account from a number. The number stands inside the message of the evidence value already, so nothing about §14.3 changes.

### 16.3 `card.network`

For a `CREDENTIAL` with a number of class 1 or 2 it applies `../rules/tokens-design.md` §4.2 to the word of that class and returns `PASS`. One of class 3 it passes on untouched (`NC-GYM-CARD-ENGINE-OPS-215`).

For an `AUTH_DECIDE` that is routed it looks at the token first, before it looks at the answer time (`NC-GYM-CARD-ENGINE-OPS-217`). Its note has one value more:

| `op_scratch[1]` | Meaning |
|---|---|
| 1 to 4 | as at `R = 6` (§3.2) |
| 6 | routed, in time or late, and the network refuses the token |

5 is not in use. A virtual card with a late issuer gets the note 4. With 4 for that reason, and with 6, `card.network` raises `network_next` and leaves its two sums alone (`NC-GYM-CARD-ENGINE-OPS-218`).

### 16.4 `card.issuer`

For a `CREDENTIAL` with a number of class 3 it applies §4.2 of the rules to `card_word` and `card_left`. It returns `DROP` for every `CREDENTIAL` (`NC-GYM-CARD-ENGINE-OPS-216`).

For an `AUTH_DECIDE` that it logs (`NC-GYM-CARD-ENGINE-OPS-219`):

- on 6 it logs code 9;
- on 1 it decides itself, in the order virtual card good, open account, request limit, controls of the virtual card, funds;
- on 2 to 4 it does what it does at version 11.

A `CLEARING`, a `REVERSAL`, a `REFUND`, a `DISPUTE_CLAIM` and a `DISPUTE_VERDICT` it takes as at version 11. None of them carries a number, and none gives a virtual card an amount back (`../rules/tokens-design.md` §5.4).

When it logs code 1 for a virtual card it lowers `card_left` and ends a single-use card before it returns (`NC-GYM-CARD-ENGINE-OPS-220`). Every other way out of the operator leaves both fields alone, a request beyond the log and a repeat among them (`NC-GYM-CARD-ENGINE-OPS-221`). What an approval changes, `decision_log` and `holds_window` among it, is all in one slot, and so in one page of one image.

`card.limit` does nothing for a `CREDENTIAL` and counts a request with a number like any other (`NC-GYM-CARD-ENGINE-OPS-222`).

### 16.5 Settlement

At every effective TICK the step visits the AUTH slot of every account to close its window. At version 12 it looks at the three words in the same visit and ends an active one whose last good month is over (`NC-GYM-CARD-ENGINE-TICK-131`). The month of the TICK is computed once for the step, from its timestamp and the month of `START_DAY`, a run constant (`NC-GYM-CARD-ENGINE-TICK-132`). There is no shortcut by the turn of the month: a number can be issued when its month is over, and it has to end at the next step.

Approvals with code 9 or 10 are due as those with 7 are (`NC-GYM-CARD-ENGINE-SETTLE-181`).

### 16.6 Interface

```rust
// consts
pub mod response { pub const DECLINED_CREDENTIAL: u8 = 9; pub const DECLINED_CONTROL: u8 = 10; } // from rules version 12 on

// record
#[repr(u16)] pub enum RecordKind { /* 1 to 8 and 11 */ Credential = 12 } // from rules version 12 on
/// The number of an account, by its class. `None` for an account that needs a ninth digit.
pub fn number(account: u32, class: u8, issuers: u32) -> Option<u64>;
/// The class of the number that a leg or a `CREDENTIAL` carries, 0 for none, `None` when it is not one of this account.
pub fn class_of(secondary_value: u64, account: u32, issuers: u32) -> Option<u8>;

// layout
#[derive(Clone, Copy, PartialEq, Eq)] pub struct CredentialWord(pub u32);
impl CredentialWord { pub fn kind(self) -> u8; pub fn state(self) -> u8; pub fn last_month(self) -> u8; pub fn merchant(self) -> u32;
    pub fn issued(kind: u8, last_month: u8, merchant: u32) -> Self; pub fn ended(self) -> Self; }
impl<S: SlotRead> AuthSlot<S> { // from version 12 on
    pub fn token_1(&self) -> CredentialWord;   // 48
    pub fn token_2(&self) -> CredentialWord;   // 52
    pub fn card_left(&self) -> u32;            // 56
    pub fn card_word(&self) -> CredentialWord; // 60
}
```

- **Kinds.** `RecordKind::all(12)` has the eleven of version 11 and `Credential`; code 12 names nothing at a lower version (`NC-GYM-CARD-ENGINE-RUN-351`).
- **Slots.** `fields`, `field`, `reserved` and `byte_name` know the four fields at version 12 and call their bytes reserved below it (`NC-GYM-CARD-ENGINE-RUN-352`).
- **Parameters.** Those of version 11, and `RunConstants::new` refuses an `A` and an `I` for which `number` would be `None` (`NC-GYM-CARD-ENGINE-RUN-353`).
- **Versions.** No change of version to or from 12 is defined (`NC-GYM-CARD-ENGINE-RUN-354`, `NC-GYM-CARD-ENGINE-RUN-355`). `unchecked_change` switches off neither refusal.
- **Restart.** All that a number is stands in the table. A run resumed between issue and use, or between two uses, gives what an uninterrupted one gives (`NC-GYM-CARD-ENGINE-OPS-227`).

### 16.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **When the masks widen** | From version 12 on | At every version | Ownership verification keeps finding what it finds in chains of lower versions |
| **An operator for the numbers** | None; the two parties that answer test their own | `card.credential` with all sixteen bytes | It could not spend an amount at the approval, which only `card.issuer` knows. Five stages instead of four |
| **A bad token** | A note to `card.issuer`, which logs 9 | `card.network` returns `REJECT` | A dead letter has no approval, no log entry and no count, and the acquirer waits for an answer |
| **Two notes for a virtual card and a late issuer** | One: 4, as for the network's limits | A note of its own | The answer is the same, and a note that nobody reads differently would hide that |
| **The turn of the month** | Three words read in each step | A queue of numbers by their last month | A memory beside the table would have to be rebuilt after a restart, for twelve bytes that the visit has loaded anyway |

## 17. Rules Version 13

Estimates and extending requests are the rules of `../rules/approval-kinds-design.md`. They change four places of the program: other checks at `card.edge`, two bytes at `card.limit`, two bits and one decision at `card.issuer`, and eight rules in settlement in place of the five of version 7. The chain, the partitions, the masks and the scratch bytes stay.

### 17.1 Operators

| Operator | `AUTH_DECIDE` | `AUTH_RECORD` |
|---|---|---|
| `card.edge` | the checks of version 12, with `kind`, `first` and the amount 0 as `../rules/approval-kinds-design.md` §4 says (`NC-GYM-CARD-ENGINE-OPS-241`) | the same |
| `card.network` | as at version 12 | nothing |
| `card.limit` | the limit test of version 5; it reads neither `kind` nor `first` | `first_number`, when the request is an extending one and the field is 0 (`NC-GYM-CARD-ENGINE-OPS-242`) |
| `card.issuer` | as at version 12, but an amount of 0 is approved without the test of the open-to-buy (`NC-GYM-CARD-ENGINE-OPS-243`) | as at version 12, and bits 6 and 7 of `legs` by the kind (`NC-GYM-CARD-ENGINE-OPS-244`) |

Every other record has at version 13 the slot bytes, scratch bytes, egress and dead letters of version 12 (`NC-GYM-CARD-ENGINE-OPS-245`), but for an `ADVICE` of amount 0, which `card.edge` lets pass (`NC-GYM-CARD-ENGINE-OPS-247`).

- **Two operators write for one record.** `first_number` lies in bytes 44 and 45, inside the mask of `card.limit`, and `legs` in the mask of `card.issuer`. Each operator writes its own bytes and reads only those: `card.limit` cannot see whether bit 0 of `legs` was set before, so it writes `first_number` when the field is 0, and the rules say the same.
- **An ownership check sees no early write.** The masks cover these bytes at every version. A line forbids to write them below version 13 (`NC-GYM-CARD-ENGINE-OPS-246`).
- **Nothing remembered.** The kind and the number stand in the slot from the record on, so a restart between a request and its step loses nothing (`NC-GYM-CARD-ENGINE-SETTLE-196`).

### 17.2 Settlement

`Settlement` applies *Confirm*, *Join*, *Convert*, *Post*, *Settle*, *Release*, *Over-clearing* and *Expire*, each to all approvals of an account before the next (`NC-GYM-CARD-ENGINE-TICK-141`). It writes no byte outside those of version 12 and the three fields below (`NC-GYM-CARD-ENGINE-TICK-145`). Up to version 12 the five or fewer rules are applied to one approval after the other.

- **Bytes of the issuer's zone.** A step writes bit 6 of `legs`, `request_amount` and `first_day` of an approval, in bytes that intake owns in part (`NC-GYM-CARD-ENGINE-TICK-142`). It can, because the runtime has drained the chain before it calls the handler, no mask applies to the handler, and the whole table counts as changed after a handled TICK.
- **One account at a time.** The working set is one account's approvals. A buffer of `N` entries, allocated when the run starts, holds the purchase of each number, so a step allocates nothing (`NC-GYM-CARD-ENGINE-TICK-143`).
- **The number that a request names** is below its own, so one pass in ascending order finds the first approval of every purchase.
- **A `settled_s` above the step's second,** which no stream produces, ends no term. The longest life of an estimate that was extended runs from `first_day` and can be over all the same (`NC-GYM-CARD-ENGINE-TICK-146`).
- **Exact sums.** `request_amount` can reach 3,299,999,967 and `clearing_amount + reversed_amount` as much. Every sum and difference is formed in 64 bits (`NC-GYM-CARD-ENGINE-TICK-144`).

### 17.3 Which approvals can be due

Up to version 12 an approval becomes due by its own records alone. At version 13 a record of one number can change another number of the same purchase, and a purchase can have as many numbers as an account has approvals.

`Settlement` therefore knows for each account whether one of its approvals has bit 7 of `legs` set. It learns this from the full scan that a process makes at its first TICK, and from the slots that the wrapper notes. An account that has one is visited whole in two cases: when one of its approvals lies in the window or was noted, and when at the close of a day the term or the longest life of one of its open approvals is over (`NC-GYM-CARD-ENGINE-SETTLE-191`). An account without one is visited as at version 7.

- **Due** is an approval that one of the first seven rules would change (`NC-GYM-CARD-ENGINE-SETTLE-192`).
- **An expiry can make one due.** Two extending requests stand behind a first approval that is too large to bear them. When the first one ends, the second extending request can join the other. If no join could have kept the first one from ending, it is no bearer in the step that ends it, and the two join in that same step, in which no record of theirs came (example N7 of `../rules/approval-kinds-examples.md`). That is why the end of a term leads to a visit of the whole account. If only its term of 30 days is over, it is still the bearer when *Join* runs, and the two join in the next step. That one makes a full scan, because an approval is still due (`NC-GYM-CARD-ENGINE-SETTLE-075`).
- **A release can make one due.** *Convert* asks whether the first approval has ended, and it asks before *Post* and *Release*. When a final first request ends in the very step in which an extending request begins to stand, *Convert* finds it open and passes over it. At the end of the step it is `CLEARED` beside an open extension and is due for conversion (example W36). The next step makes a full scan and converts it. No amount depends on that step: *Settle* reads `request_amount`, which *Convert* changes only after a decline or an expiry, and an approval that expires beside an open request is marked by *Expire* itself.
- **Two checks in a build with debug assertions.** Before a step writes, an approval that is due and that the step would not visit is a panic (`NC-GYM-CARD-ENGINE-SETTLE-197`). At the end of the step one that is still due is a panic, except when it is *Join* or *Convert* that would change it, the two that a right step can leave due (`NC-GYM-CARD-ENGINE-SETTLE-194`).
- **The look for holds at their end** reads the kind, `settled_s` and `first_day` of every open approval at a step that closes a day. It passes over an approval to which one of the first seven rules applies, as at version 7 (`NC-GYM-CARD-ENGINE-SETTLE-193`).
- **What the index may not change.** A process that visits everything and one that uses the index leave the same table at every barrier (`NC-GYM-CARD-ENGINE-SETTLE-195`).

### 17.4 Interface

```rust
// consts
pub mod approval_state { /* 0 to 5 */ pub const SERVED: u8 = 6; }      // rules version 13
pub mod approval_legs { /* bits 0 to 5 */ pub const ESTIMATE: u8 = 1 << 6; pub const EXTENDING: u8 = 1 << 7; }
pub mod approval_flags { /* bits 0 to 2 */ pub const UNMATCHED: u8 = 1 << 3; }
pub mod request_kind { pub const FINAL: u8 = 0; pub const ESTIMATE: u8 = 1; pub const EXTENDING: u8 = 2; }

// record
/// The two sealed legs of an estimate, and of a request that extends the one with the number `first`.
pub fn estimate(sequence_id: u64, timestamp_ns: u64, leg: LegFields, amount: i64) -> [WireRecord; 2];
pub fn extending(sequence_id: u64, timestamp_ns: u64, leg: LegFields, added: i64, first: u16) -> [WireRecord; 2];

// layout
impl<S: SlotRead> LegPayload<S> { // of an AUTH_DECIDE and an AUTH_RECORD at rules version 13
    pub fn kind(&self) -> u8;   // 33
    pub fn first(&self) -> u16; // 34
}
impl<S: SlotRead> ApprovalSlot<S> { // at rules version 13
    pub fn first_number(&self) -> u16; // 44
    pub fn first_day(&self) -> u16;    // 46
}
```

- **Kinds of record.** Version 13 has those of version 12 (`NC-GYM-CARD-ENGINE-RUN-366`).
- **Slots.** At version 13 `fields`, `field`, `reserved` and `byte_name` know the two new fields of APPROVAL (`NC-GYM-CARD-ENGINE-RUN-367` to `NC-GYM-CARD-ENGINE-RUN-369`) and give for every other kind the answers of version 12 (`NC-GYM-CARD-ENGINE-RUN-370`).
- **Parameters.** `RunConstants` has `estimate_days` and `estimate_life_days`, which `run_constants` takes from the manifest at version 13. Both are refused outside `1 ..= 3,660`, after `HOLD_DAYS` in the order of refusals (`NC-GYM-CARD-ENGINE-RUN-362`, `NC-GYM-CARD-ENGINE-RUN-363`). The bound of version 7 on `N` holds (`NC-GYM-CARD-ENGINE-RUN-364`), and so does everything else that `RunConstants::new` asks at version 12 (`NC-GYM-CARD-ENGINE-RUN-371`).

### 17.5 A process that applies another version

Under a manifest that names 13 every other `apply_version` is refused, and 13 under every other manifest (`NC-GYM-CARD-ENGINE-RUN-365`). `unchecked_change` switches off neither refusal.

### 17.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who writes `first_number`** | `card.limit` | The mask of `card.issuer` widened by two bytes | The bytes lie in the zone of the limit. A mask that depends on the version would make the ownership check of a topology depend on it too. |
| **Which approvals a step visits** | All of an account that has an extending request | The numbers of the purchase alone | To find these a step has to read `first_number` of the whole account anyway, or keep an index of purchases that a restart would have to build again. |
| **An approval left for *Join* by an expiry, or for *Convert* by a release** | Joined or converted by the next step, after a full scan | A second pass of the two rules after *Expire* | The rules have one order for every program. A second pass would give another table at the barrier between the two steps. |
| **A build of an extending request** | Two constructors that return both legs | A setter for the mark of a sealed record | The CRC covers the mark. |

## 18. Rules Version 14

Payouts of a credit balance and take-backs of a refund are the rules of `../rules/credit-balance-design.md`. They bring one kind of slot with two layouts, two record kinds, two run parameters, and three things more that a step does. The chain, the partitions, the masks and the scratch bytes are those of version 13, and nothing is asked of the engine.

### 18.1 Operators

| Operator | `PAYOUT_REQUEST` | `REFUND_TAKE_BACK` |
|---|---|---|
| `card.edge` | the checks of `../rules/credit-balance-design.md` §4 (`NC-GYM-CARD-ENGINE-OPS-271`) | the same |
| `card.network`, `card.limit` | nothing (`NC-GYM-CARD-ENGINE-OPS-274`) | nothing |
| `card.issuer` | §6 there, `DROP` (`NC-GYM-CARD-ENGINE-OPS-273`) | the same |

For every other kind the four do what they do at `R = 13` (`NC-GYM-CARD-ENGINE-OPS-272`).

- **Masks.** `card.issuer` writes bytes 0 and 4 to 7 of a request place, and bytes 0, 1 and 20 to 27 of a REFUND slot. All lie in its mask `0..32`.
- **Bytes with two writers.** A step clears bytes 0 and 4 to 7 of a request place when the request ends, and bit 1 of byte 0 of a REFUND slot when it refuses a take-back. The handler runs while no operator does, as for `payments_window` of LEDGER.
- **Nothing remembered.** Whether a request or a take-back is there stands in its slot. So a repeat is recognised after a restart as before it, also when no TICK stood between the record and the CHECKPOINT (`NC-GYM-CARD-ENGINE-OPS-275`).

### 18.2 Settlement

A step follows `../rules/credit-balance-design.md` §7 (`NC-GYM-CARD-ENGINE-TICK-161`). It writes these bytes beside those of version 13 and no other (`NC-GYM-CARD-ENGINE-TICK-162`):

| Slot | Also written at `R >= 14` |
|---|---|
| REFUND | bit 1 of byte 0 (`legs`), `32..36` (`raised`), `36..40` (`stays`), `51..52` (`taken_back_cycle`), `60..64` (`taken_back_day`) |
| PAYOUT, the request place | `0..1` (`legs`), `4..8` (`request_s`), `48..49` (`state`), `52..60` (`received_day`, `ended`) |
| PAYOUT, an asked or aged place | `48..51` (`state`, `marks`, `cycle`), `52..64` (`day`, `amount`) |

- **A take-back gives a dispute its money back.** What the refund had taken from an open dispute, `DISPUTE.refunded`, is lowered by what the credit of the refund had raised it (`NC-GYM-CARD-RULES-PAYOUT-140`). Where the dispute was won meanwhile, a part of the refund stays instead (`NC-GYM-CARD-RULES-PAYOUT-143`). The field is among the bytes of version 11.
- **The days between.** The step that judges a take-back first closes the days since the step before, and on all but the last of them the refund still stands (`NC-GYM-CARD-RULES-PAYOUT-135`). So the handler keeps, for the length of one call, what the take-backs of the step have put on again.
- **The room is computed, not read.** A take-back and a payout come before the step writes `open_to_buy`, so that field still holds the room of the step before (`NC-GYM-CARD-RULES-PAYOUT-037`).
- **Two places inside a closed day.** The asked payout stands between the disputes that lapse and the cycle close of the same day, and the aged payout inside the close, after the interest and before the statement is written. A step over several days does them day by day.
- **`PAID_SINCE`** is set on every credited refund of an account that is paid. The handler reads that account's `F` slots. An account is paid at most once for each closed day, and rarely.
- **Exact sums.** Room and credit are formed in 64 bits, wide enough for every sum of the rules' parameters. No content of the table gives a panic (`NC-GYM-CARD-ENGINE-TICK-163`).
- **A place that is taken** is no assertion. No payout is made, the request stays, and VC4 reports it (`NC-GYM-CARD-RULES-PAYOUT-061`).

**One image.** A payout and the balance it raised are written by one call of the handler. Commits happen at barriers, which drain the chain and follow a finished call, so every committed image holds both or neither (`NC-GYM-CARD-ENGINE-TICK-165`, `NC-GYM-CARD-ENGINE-TICK-166`). Whoever sends the money relies on that, and on nothing else of a running process.

### 18.3 Which requests and take-backs wait

Two things are found in two ways:

- **What has just arrived** is found by the index, as a refund is (§13.3). The wrapper around the source notes the slots of the kinds 14 and 15 too (`NC-GYM-CARD-ENGINE-SETTLE-211`). A full scan reads the request place of every account beside the REFUND slots (`NC-GYM-CARD-ENGINE-SETTLE-212`), so what an image holds unjudged is judged by the first step of the next life (`NC-GYM-CARD-ENGINE-SETTLE-213`). Take-backs that are noted are judged in ascending refund number, whatever their order in the queue (`NC-GYM-CARD-ENGINE-SETTLE-214`).
- **A request that waits for its pay day** needs no index. Every closed day tests every account, and the request place of the account is one read more. It is read from the table each time, so a run resumed on any day of the wait pays on the same day (`NC-GYM-CARD-ENGINE-SETTLE-216`). A handler that kept the pay days in its own memory would lose them at a restart, and every barrier of a well-formed stream with a waiting request shows it.

In a build with debug assertions a request that is not `WAITING`, or a take-back that is not judged, at the end of a step panics with its slot (`NC-GYM-CARD-ENGINE-SETTLE-215`). A step that notes and one that scans leave the same table (`NC-GYM-CARD-ENGINE-TICK-164`).

### 18.4 Interface

```rust
// consts
pub const PAYOUT_DAYS: RangeInclusive<u32> = 0..=6;
pub const PAYOUT_CYCLES_MAX: u32 = 255;                // 0, or 2 to this
pub mod refund_marks { /* 1, 2, 4 */ pub const TAKE_BACK_REFUSED: u8 = 8; pub const PAID_SINCE: u8 = 16; }
pub mod payout_marks { pub const HELD_BACK: u8 = 1; }

// record
pub enum RecordKind { /* 1 to 12 */ PayoutRequest = 14, RefundTakeBack = 15 }
/// The sealed `PAYOUT_REQUEST` record.
pub fn payout_request(sequence_id: u64, timestamp_ns: u64, request_place: u32, account_slot: u32) -> WireRecord;
/// The sealed `REFUND_TAKE_BACK` record.
pub fn refund_take_back(sequence_id: u64, timestamp_ns: u64, slot: u32, account_slot: u32, amount: i64, reason: u8) -> WireRecord;

// wire
pub enum SlotKind { /* World to Dispute */ PayoutRequest, Payout } // two layouts of the rules' one kind; both have the name `PAYOUT`
pub enum SlotId { /* as before */ Payout { account: u32, place: u32 } } // place 0 is the request place
impl RunConstants {
    pub fn payout_days(&self) -> Option<u32>;          // `None` below rules version 14, like the next
    pub fn payout_cycles(&self) -> Option<u32>;
    pub fn payouts_per_account(&self) -> u32;          // `Y`, 0 below rules version 14
    pub fn payout(&self, account: u32, place: u32) -> u32;
    pub fn asked_place(&self, day: u32) -> u32;        // the place, not the slot
    pub fn aged_place(&self, cycle: u32) -> u32;
}

// layout, from rules version 14 on
impl<S: SlotRead> RefundSlot<S> {
    pub fn reason(&self) -> u8;                        // 1
    pub fn take_back_s(&self) -> u32;                  // 20
    pub fn take_back_amount(&self) -> u32;             // 24
    pub fn taken_back_cycle(&self) -> u8;              // 51
    pub fn taken_back_day(&self) -> u32;               // 60
}
impl<S: SlotRead> PayoutRequestSlot<S> {
    pub fn legs(&self) -> u8;                          // 0
    pub fn request_s(&self) -> u32;                    // 4
    pub fn state(&self) -> u8;                         // 48
    pub fn received_day(&self) -> u32;                 // 52
    pub fn ended(&self) -> u32;                        // 56
}
impl<S: SlotRead> PayoutSlot<S> {
    pub fn state(&self) -> u8;                         // 48
    pub fn marks(&self) -> u8;                         // 49
    pub fn cycle(&self) -> u8;                         // 50
    pub fn day(&self) -> u32;                          // 52
    pub fn amount(&self) -> u64;                       // 56
}
```

- **Parameters.** `RunConstants::new` takes `PAYOUT_DAYS` and `PAYOUT_CYCLES` from the lines `payout_days` and `payout_cycles` of the manifest. It refuses a value outside its range after `F` and `D` and before the size of the table (`NC-GYM-CARD-ENGINE-RUN-381`, `NC-GYM-CARD-ENGINE-RUN-382`), and a table that is too large (`NC-GYM-CARD-ENGINE-RUN-383`).
- **Kinds.** The codes 14 and 15 name kinds at version 14 and at no lower one (`NC-GYM-CARD-ENGINE-RUN-384`). `PayoutRequest` is addressed to `SlotKind::PayoutRequest` and named `PAYOUT_REQUEST`, `RefundTakeBack` to `SlotKind::Refund` and named `REFUND_TAKE_BACK`.
- **Slots.** `locate` gives a `SlotId::Payout` for the slots after the disputes (`NC-GYM-CARD-ENGINE-RUN-385`). `fields`, `field`, `reserved` and `byte_name` know both layouts and the seven new fields of REFUND (`NC-GYM-CARD-ENGINE-RUN-386`). `fields` is asked by kind, and one kind has one layout there; hence two of them for one name.

### 18.5 A process that applies another version

No change of version to or from 14 is defined. Under a manifest that names 14 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-387`), and 14 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-388`). `unchecked_change` switches off neither refusal.

**Images of version 13.** The table of version 14 has more slots than that of version 13 for the same accounts. An image of the one is refused as one of another table under the other (step 7 of §5.4), and it carries another `RUN_TAG`. A year of version 13 therefore never becomes one of version 14 in the middle. It is run again from its first record.

### 18.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where both records are taken** | `card.issuer` | An operator of its own | The bytes lie in the issuer's mask, on a slot that it writes already and on one that no other operator needs. |
| **Finding the requests on their pay day** | One read of the request place for each account and closed day | An index of pay days | Every closed day reads each account's LEDGER slot anyway. An index would be memory that a restart loses. |
| **Two kinds in `wire` for one of the rules** | `PayoutRequest` and `Payout` | One kind whose fields depend on the place | `fields` and `reserved` are asked by kind. A place as a further argument would change every caller. |
| **A program that sends the money** | None in this package | An operator or a sink that writes the payouts | A sink writes before the commit. The payer reads committed images (`../rules/credit-balance-design.md` §8); the proof leaf attacks one (`../proof/proof-design.md` §24.6). |

## 19. Rules Version 15

Rules version 15 is that of `../rules/payments-design.md`, and `PLACES` is its run parameter. Payments leave the window of numbers in the LEDGER slot and get slots of their own, and a payment can be taken back. At intake that is one record more and other bytes; the rest is work of settlement. The chain, the partitions, the masks and the scratch bytes are those of version 14, and nothing is asked of the engine.

### 19.1 Operators

`card.edge` checks a `PAYMENT` and a `PAYMENT_RETURN` (`NC-GYM-CARD-ENGINE-OPS-301`, `NC-GYM-CARD-ENGINE-OPS-307`) and lets no other record name one of the new slots (`NC-GYM-CARD-ENGINE-OPS-308`). `card.issuer` writes both into `0..12` and `16..32` of the PAYMENT slot (`NC-GYM-CARD-ENGINE-OPS-302`), and the chain drops them (`NC-GYM-CARD-ENGINE-OPS-303`). The network's operator, which writes the window of payment numbers up to version 14, has no payment at version 15 (`NC-GYM-CARD-ENGINE-OPS-304`). For every other record the four operators do what they do at `R = 14` (`NC-GYM-CARD-ENGINE-OPS-305`).

- **Bytes that a mask covers and no operator may write.** On a PAYMENT slot settlement's `sum0` at `12..16` lies in the mask of the issuer's operator, `held` at `32..36` and `sum1` at `36..40` in that of the network's and `interest_added` at `40..48` in that of `card.limit`; on a HISTORY slot the masks cover the bytes up to 48. Ownership verification sees no write there, so a line forbids it (`NC-GYM-CARD-ENGINE-OPS-306`).
- **One slot is enough.** What `card.issuer` decides, whether a record fits the place, needs the bytes of that slot and of the record. It cannot know whether a payment has been credited, and does not ask.

### 19.2 Settlement

A step follows the order of `../rules/payments-design.md` §6.1 (`NC-GYM-CARD-ENGINE-TICK-181`).

| Slot | Also written at version 15 |
|---|---|
| LEDGER | `32..40`, as `returned_interest` |
| PAYMENT | `12..16` (`sum0`), `32..64` |
| HISTORY | all |

No other byte is added (`NC-GYM-CARD-ENGINE-TICK-182`).

- **Which places a step visits.** A payment is credited once and can come back once, so most places need nothing at a step. The open-to-buy needs the held money of the last 60 days, and a return the payments of the statement it touches. A step may read every place or keep a list; the table is the same (`NC-GYM-CARD-ENGINE-SETTLE-233`), also in the first step after a restart, when no record of the process has touched a place (`NC-GYM-CARD-ENGINE-TICK-184`).
- **The kept figures are in the table alone** (`NC-GYM-CARD-ENGINE-SETTLE-232`). A handler that keeps them beside it gives every right number until a process ends.
- **Every account on every closed day.** The two figures of a day are written also for an account that nothing has touched (`NC-GYM-CARD-ENGINE-TICK-183`).
- **Interest of a closed cycle** is formed with one division from a product that can need more than 64 bits, as at the versions before (`NC-GYM-CARD-ENGINE-TICK-185`).
- **The test of the minimum** compares in 64 bits, as at the versions before (`NC-GYM-CARD-ENGINE-TICK-187`), and brings the same fees where no return has charged one in the cycle (`NC-GYM-CARD-ENGINE-TICK-188`). A step that takes nothing back needs only the last statement for it where the account has no dispute (`NC-GYM-CARD-ENGINE-SETTLE-234`); a return can need the four before. A return to an account with a dispute reads every cut statement of the account and its DISPUTE and REFUND slots, like the end of a dispute.
- **Damaged tables** within the bounds give no panic (`NC-GYM-CARD-ENGINE-TICK-186`).
- **Restarts.** A run resumed on any day between a credit and its return goes on as one that never stopped (`NC-GYM-CARD-ENGINE-SETTLE-231`).

### 19.3 Interface

```rust
// consts, for rules version 15 and higher
pub const RULES_VERSION_PLACES: u32 = 15;
pub const RETURN_DAYS: u32 = 60;
pub const KEPT_DAYS: u32 = 92;
pub const KEPT_STATEMENTS: u32 = 4;
pub const HISTORY_SLOTS: u32 = 24;
pub mod payment_state { pub const NOT_CREDITED: u8 = 0; pub const CREDITED: u8 = 1; pub const RETURNED: u8 = 2; }
pub mod payment_marks { pub const TOO_LATE: u8 = 1; pub const MINIMUM_MISSED: u8 = 2; }

pub enum RecordKind { /* those of version 14 */ PaymentReturn }   // code 20, addressed to SlotKind::Payment like a PAYMENT
pub enum SlotKind { /* those of version 14 */ Payment, History }
/// The sealed records of version 15. `place` is the PAYMENT slot.
pub fn payment_to(sequence_id: u64, timestamp_ns: u64, place: u32, account_slot: u32, number: u16, amount: i64) -> WireRecord;
pub fn payment_return(sequence_id: u64, timestamp_ns: u64, place: u32, account_slot: u32, number: u16, amount: i64, paid_ns: u64) -> WireRecord;

impl RunConstants { pub fn places(&self) -> Option<u32>;                                // None below 15
                    pub fn payment_slot(&self, a: u32, number: u16) -> Option<u32>;    // the last place for a number from PLACES on
                    pub fn history_slot(&self, a: u32, k: u32) -> Option<u32>; }
pub struct PaymentSlot<S>(S);   // a reader for every field of ../rules/payments-design.md §4.4, and a writer `set_…`
pub struct HistorySlot<S>(S);   // balance(d), purchases(d), missing(c), charged(c), next_charged(c), and their writers
```

- **Kinds.** Code 20 is `PAYMENT_RETURN` at version 15 and no kind at a lower version (`NC-GYM-CARD-ENGINE-RUN-404`).
- **Slots.** The kind of a slot follows from its id and the run constants (`NC-GYM-CARD-ENGINE-RUN-403`). `fields`, `field`, `reserved` and `byte_name` know the two new kinds and the other meaning of `32..40` of a LEDGER slot (`NC-GYM-CARD-ENGINE-RUN-405`).

### 19.4 Parameters and start

`PLACES` comes from the line `payment_places` of the manifest (`NC-GYM-CARD-ENGINE-RUN-401`). `RunConstants::new` refuses a value outside its range (`NC-GYM-CARD-ENGINE-RUN-402`), and a table that does not fit (`NC-GYM-CARD-ENGINE-RUN-408`). `PLACES` decides `slot_count`, so an image made with another value has another size and is refused at start like every image of another run (§5.4).

No change of version to or from version 15 is defined. Under a manifest that names it every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-406`), and it is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-407`). `unchecked_change` switches off neither refusal: a table of version 14 has no slot for a payment, and a year cannot grow one in the middle.

### 19.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who writes a payment** | `card.issuer`, in its own zone | The network's operator, which wrote the window | The fields need 32 bytes in a row. That operator has eight. |
| **Both records at one operator** | They write the same bytes | One operator each | Two writers of one byte are what the zones exclude. |
| **Refused payments** | Counted by the operator, in the slot of their number | A dead letter from a later operator | The first operator reads no slot, and an operator behind it cannot dead-letter (§3). |
| **The kept figures** | Slots | A structure of the handler, filled from the ingress at a restart | A restart reads the table and goes on; the ingress before it may be gone. |

## 20. Rules Version 16

Rules version 16 is that of `../rules/second-rate-design.md`, and `OFFERS` is its run parameter. Apart from one record at intake everything it adds is work of settlement. The chain, the partitions, the masks and the scratch bytes are those of version 15, and nothing is asked of the engine. In a run with `OFFERS = 0` nothing of this section happens but the refusals of §20.4.

### 20.1 Operators

`card.edge` checks a `RATE_OFFER` (`NC-GYM-CARD-ENGINE-OPS-331`), and `card.issuer` writes it into `0..10` of the OFFER slot when that has none (`NC-GYM-CARD-ENGINE-OPS-332`). Its verdict is a drop (`NC-GYM-CARD-ENGINE-OPS-333`). A later offer changes nothing (`NC-GYM-CARD-ENGINE-OPS-334`). For every other record the four operators do what they do at `R = 15` (`NC-GYM-CARD-ENGINE-OPS-335`).

- **Bytes that a mask covers and no operator may write.** On an OFFER slot settlement's fields `10..18` and `24..32` lie in the mask of `card.issuer`, `32..40` in that of the network's operator, and `offer_balance` at `40..48` in that of `card.limit`. Ownership verification sees no write there, so a line forbids it (`NC-GYM-CARD-ENGINE-OPS-336`).
- **An OFFER_STATEMENT slot** is addressed by no accepted record. `card.edge` rejects one that names it.

### 20.2 Settlement

A step follows the order of `../rules/second-rate-design.md` §6.1 (`NC-GYM-CARD-ENGINE-TICK-201`). What a step posts is *fresh* as in §12.2, now as two sums, one for each balance, and neither is state (`NC-GYM-CARD-ENGINE-SETTLE-252`). A further part counts by what this step added to it (`NC-GYM-CARD-ENGINE-TICK-208`).

| Slot | Also written with `OFFERS = 1` |
|---|---|
| APPROVAL | bit 4 of byte 50 |
| OFFER | `10..18`, `24..32`, `40..64` |
| OFFER_STATEMENT | `0..42` |

No other byte is added (`NC-GYM-CARD-ENGINE-TICK-202`), and with `OFFERS = 0` none of the new slots exists (`NC-GYM-CARD-ENGINE-TICK-203`).

- **A second slot on both sides.** A step reads and writes the OFFER slot of every account, and at a cut an OFFER_STATEMENT slot beside the STATEMENT slot. Both lie behind the HISTORY slots, so a step touches one page range more. The pages it writes are marked like any other.
- **Every account on every closed day.** An account with a running offer is not skipped for want of records (`NC-GYM-CARD-ENGINE-TICK-204`).
- **The accrued interest** can need more than 64 bits before its division, as every product of a sum with a rate (`NC-GYM-CARD-ENGINE-TICK-205`).
- **The order of a day** is that of §12.2 for both parts of a statement (`NC-GYM-CARD-ENGINE-TICK-209`).
- **Noted approvals.** Whether a step visits every approval or the noted ones changes no byte of the new slots (`NC-GYM-CARD-ENGINE-SETTLE-253`).
- **Refunds and take-backs** of a step find their balance before the offer is taken in (`../rules/second-rate-design.md` §6.10).
- **Disputes and returned payments beside an offer** have no rules (`../rules/second-rate-design.md` §12). No line says what settlement leaves for such an account.
- **Damaged tables** within the bounds give no panic (`NC-GYM-CARD-ENGINE-TICK-206`).
- **Restarts.** Both balances, their sums and marks and the terms of the offer are in slots. A run resumed on any day of an offer goes on as one that never stopped, also when the sum that it must bring back is charged months later (`NC-GYM-CARD-ENGINE-SETTLE-251`).

### 20.3 Interface

```rust
// consts, for rules version 16 and higher
pub const RULES_VERSION_OFFERS: u32 = 16;
pub const OFFERS_DEFAULT: u32 = 1;
pub mod offer_state { pub const RECEIVED: u8 = 0; pub const RUNNING: u8 = 1; pub const ENDED: u8 = 2;
                      pub const REFUSED_NOT_OPEN: u8 = 3; pub const REFUSED_RATE: u8 = 4; }
pub mod offer_kind { pub const PROMOTIONAL: u8 = 1; pub const DEFERRED: u8 = 2; }
pub mod approval_flags { /* those of §11 */ pub const IN_OFFER: u8 = 16; }

pub enum RecordKind { /* those of version 15 */ RateOffer }      // code 16, addressed to SlotKind::Offer
pub enum SlotKind { /* those of version 15 */ Offer, OfferStatement }
/// The terms of an offer, as the record and the slot hold them.
pub struct OfferTerms { pub kind: u8, pub rate: u16, pub least_amount: u32, pub window_cycles: u8, pub further_cycles: u8 }
/// The sealed `RATE_OFFER` record.
pub fn rate_offer(sequence_id: u64, timestamp_ns: u64, account_slot: u32, offer_slot: u32, terms: OfferTerms) -> WireRecord;

impl RunConstants { pub fn offers(&self) -> u32;
                    pub fn offer_slot(&self, a: u32) -> Option<u32>;             // None with OFFERS = 0
                    pub fn offer_statement_slot(&self, a: u32, c: u32) -> Option<u32>; }
pub struct OfferSlot<S>(S);          // a reader for every field of ../rules/second-rate-design.md §4.4, and a writer `set_…`
pub struct OfferStatementSlot<S>(S); // the same

// settle
/// What of `paid` the standard and the offer part of a statement get. `turned`: one of the last two cycles of deferred interest.
pub fn divide(paid: i64, standard: i64, offer: i64, minimum: i64, turned: bool) -> (i64, i64);
```

- **The division** is asked every small case and compared with a program that places the cents one by one (`NC-GYM-CARD-ENGINE-TICK-207`).
- **Kinds.** Code 16 is `RATE_OFFER` in a run with `OFFERS = 1` and no kind in any other (`NC-GYM-CARD-ENGINE-RUN-424`). The other codes are those of version 15, and from version 17 on those of that version.
- **Slots.** The kind of a slot follows from its id and the run constants (`NC-GYM-CARD-ENGINE-RUN-423`). `fields`, `field`, `reserved` and `byte_name` know the two new kinds and `IN_OFFER` (`NC-GYM-CARD-ENGINE-RUN-425`).

### 20.4 Parameters and start

`OFFERS` comes from the line `offers_per_account` of the manifest (`NC-GYM-CARD-ENGINE-RUN-421`). `RunConstants::new` refuses another value than 0 and 1, and a table that does not fit (`NC-GYM-CARD-ENGINE-RUN-422`). `OFFERS` decides `slot_count`, so an image made with the other value has another size and is refused at start like every image of another run (§5.4).

No change of version to or from version 16 is defined. Under a manifest that names 16 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-426`), and it is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-427`). `unchecked_change` switches off neither refusal: a table of version 15 has no slot for an offer, and a year cannot grow one in the middle.

### 20.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who writes the offer** | `card.issuer`, in its own zone | An operator of its own | The offer is an act of the issuer, and an operator more changes every partition. |
| **Settlement's fields in the zones of operators** | Lines that forbid the operators to write them | Fields only in `48..64` | The slot holds four sums of 64 bits. LEDGER has the same sharing (§12.1). |
| **Where the division is made** | One function without a table | In the loop over the accounts | It is the place where a cent can go wrong without a sum showing it, and it can be asked every small case. |
| **The two kinds of slot with `OFFERS = 0`** | Not in the table | There and empty | A run without offers has the size and the image of version 15. |

## 21. Stand-In Completed (Rules Version 17)

A run at `R >= 17` has the chain, the partitions, the masks and the scratch bytes of version 12 (`NC-GYM-CARD-ENGINE-OPS-211` to `NC-GYM-CARD-ENGINE-OPS-213`). The rules are those of `../rules/stand-in-complete-design.md`; this section says which operator does which part. Everything above that holds at version 12 holds as well, except where a line below takes its place: the lines of `engine-specs.md` that end at 16.

**Who does what with a `LATE_ANSWER`.** The record passes all four operators, and the three questions it raises are answered by the owners of the bytes:

| Operator | Question | Leaves |
|---|---|---|
| `card.edge` | Is the record well formed? (`NC-GYM-CARD-ENGINE-OPS-351`) | `REJECT`, or `PASS` |
| `card.network` | Does it name the account's issuer? | `op_scratch[1]`: 1 yes, 2 no (`NC-GYM-CARD-ENGINE-OPS-356`). It writes no slot byte: the network has answered already |
| `card.limit` | Does the account stand at its request limit? | `op_scratch[2]`: 1 no, or no limit; 2 yes (`NC-GYM-CARD-ENGINE-OPS-358`). It counts nothing |
| `card.issuer` | Is there an entry 6 to answer, is the account open, is the credit there? | the entry 12 and `holds_window`, when both bytes are 1 and its own tests pass (`NC-GYM-CARD-ENGINE-OPS-361`); always `DROP` (`NC-GYM-CARD-ENGINE-OPS-363`) |

At a lower version `card.edge` rejects the kind (`NC-GYM-CARD-ENGINE-OPS-353`), and every other kind has at `R = 17` the verdict of version 12 (`NC-GYM-CARD-ENGINE-OPS-352`). `card.limit` changes no slot byte for a late answer (`NC-GYM-CARD-ENGINE-OPS-359`) and does for every other record what it does at `R = 12` (`NC-GYM-CARD-ENGINE-OPS-360`).

For any other value of the two bytes the issuer does nothing (`NC-GYM-CARD-ENGINE-OPS-362`). So a chain without `card.limit` takes no late yes, as it approves no request.

**`card.network`** holds the block in the three high bits of the byte it already owns. On an `AUTH_DECIDE` leg it reads sum, count and block, compares with the limits of the block's day, and writes the four fields together (`NC-GYM-CARD-ENGINE-OPS-355`). The value it leaves in `op_scratch[1]` has the meanings of §16.3 (`NC-GYM-CARD-ENGINE-OPS-354`): 6 for a token that is not good, 4 for a virtual card with a late issuer. A leg with the note 6 opens, counts and marks nothing, in time as well, because the network has answered it itself; it raises `network_next` alone. A block opened, counted or marked is in the image also when no TICK stood between the record and the CHECKPOINT (`NC-GYM-CARD-ENGINE-OPS-365`), and the first request after a restart is judged by the day in the image (`NC-GYM-CARD-ENGINE-OPS-367`).

A byte 38 that no stream brings about, such as a count above the limit of its day, ends in a refusal and in no panic (`NC-GYM-CARD-ENGINE-OPS-357`).

**`card.issuer`** compares the amount of an `ADVICE` with the recorded one before it sets the bit (`NC-GYM-CARD-ENGINE-OPS-364`). A CHECKPOINT between the network's approval and the late answer keeps the entry 6, one after a late yes the entry 12 with the credit (`NC-GYM-CARD-ENGINE-OPS-366`).

**The settlement handler** does at a step, in this order, for each account: window close, approvals, cycle, and then the block (`NC-GYM-CARD-ENGINE-TICK-221`). The approvals, the refunds, the interest and the numbers it settles as at version 12. At `R >= 17` it writes these bytes beside those that it writes at `R = 12` (`NC-GYM-CARD-ENGINE-TICK-223`):

| Slot | Bytes | When |
|---|---|---|
| AUTH | `32..36`, `38` | a day was closed and a block is open; never `36..38` nor `39` |
| LEDGER | `28..30` (`block_first`) | the first window close of a block, and its end |
| WORLD | `32..36` (`standin_breaks`) | a block ended with a difference |
| APPROVAL | `50` (`flags`), bit 5 | the block of the approval ended |

Without a block, a 6 and a 12 in the table it leaves the table that it leaves at version 12 (`NC-GYM-CARD-ENGINE-TICK-224`). Every account is looked at when a day is closed, also one that no record of the running process has addressed (`NC-GYM-CARD-ENGINE-TICK-222`). The handler reads the block of `card.network` here, which it does not at version 12. A chain thread writes them, but settlement runs behind a drained pipeline as for `payments_window` (§4.3).

**What the comparison visits.** At the end of a block the handler reads the approvals `block_first − 1` up to and without `window_base` of that account, once each (`NC-GYM-CARD-ENGINE-SETTLE-261`), after the confirm, post and expiry rules of the same step are done for the account (`NC-GYM-CARD-ENGINE-SETTLE-262`). They are at most the account's requests of four days. The range comes from the slots alone, so a restart inside a block changes neither the range nor the result (`NC-GYM-CARD-ENGINE-SETTLE-263`). An approval with `response` 12 is due at the close of its window like one with 1 (`NC-GYM-CARD-ENGINE-SETTLE-264`); one with `response` 6 is due when a report has taken effect (`NC-GYM-CARD-ENGINE-SETTLE-265`). Every other approval and every refund is noted and due as at version 12 (`NC-GYM-CARD-ENGINE-SETTLE-266`), so a part or a reversal of an approval by the network makes it due as it does there.

**Parameters.** The six new values travel as `STANDIN_DAY_SUM` does: lines of the manifest, fields of the run parameters, constants of `card.network` (`NC-GYM-CARD-ENGINE-RUN-441`). `Settlement` needs none of them. `RunConstants::new` refuses a value outside its range, and after all ranges a limit lower than the one before it (`NC-GYM-CARD-ENGINE-RUN-442`). Below version 17 nothing depends on them (`NC-GYM-CARD-ENGINE-RUN-443`), and an image made under other values is refused as for the four of version 6 (`NC-GYM-CARD-ENGINE-RUN-444`).

**Interface.** `RecordKind::all(17)` has the twelve kinds of version 12 and `LateAnswer` (code 17, name `LATE_ANSWER`, addressed to `SlotKind::Auth`), which code 17 names at no lower version (`NC-GYM-CARD-ENGINE-RUN-447`). `fields`, `field`, `reserved` and `byte_name` know `block_first` and `standin_breaks` at version 17 and call their bytes reserved below it (`NC-GYM-CARD-ENGINE-RUN-448`). `RunConstants::new` accepts for version 17 what it accepts for version 12, but for the six new values (`NC-GYM-CARD-ENGINE-RUN-449`).

**`--apply-rules`.** A run under a version 17 manifest applies version 17 and no other, and no other manifest can be run under it (`NC-GYM-CARD-ENGINE-RUN-445`, `NC-GYM-CARD-ENGINE-RUN-446`).

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Who judges the request limit for a late answer** | `card.limit`, by a scratch byte | `card.issuer` reads the field | An operator reads only bytes it owns (`NC-CORE-ABI`) |
| **Who finds the end of a block** | Settlement | `card.network`, at the first request of a new day | An operator sees one slot and no clock; the comparison needs the approvals |
| **`block_first`** | A field of LEDGER that settlement alone writes | A field of AUTH; a search over all approvals of the account | AUTH has one free byte. A search would grow with the year |

## 22. Rules Version 18

Accounts opened during the year are the rules of `../rules/account-openings-design.md`. They change intake in one place, two bytes that an opening writes, and settlement in three: one field that it writes, one condition more at a cycle close, and the days on which an account counts as open. The chain, the partitions, the masks, the scratch bytes and the four operators are those of version 17.

### 22.1 Operators

The operators do for every record what they do at `R = 17`, but for the two bytes of the stated day (`NC-GYM-CARD-ENGINE-OPS-381`). `card.edge` takes an `ACCOUNT_OPEN` on any day already, and `card.limit` answers a request from the slot as it stands, so a purchase that follows the opening in the same window is judged like any other.

**`card.limit` writes the stated day.** AUTH `46..48` lies in its mask, so no mask changes. On an `ACCOUNT_OPEN` it forms the day of the record's timestamp and writes it when the two bytes are 0 (`NC-GYM-CARD-ENGINE-OPS-383`); when they are not, the account has been opened before and the record is a repeat (`NC-GYM-CARD-ENGINE-OPS-384`). It need not know `status`, which is a byte of `card.issuer`: in a run that has version 18 from its start the two bytes are 0 exactly while `status` is 0, since no accepted timestamp gives the value 0. Its other bytes stay as they are (`NC-GYM-CARD-ENGINE-OPS-385`). Below version 18 it does nothing with an `ACCOUNT_OPEN` (`NC-GYM-CARD-ENGINE-OPS-063`).

No operator writes or reads LEDGER `30..32` (`NC-GYM-CARD-ENGINE-OPS-382`). The bytes lie outside every mask, so ownership verification sees a write to them.

### 22.2 Settlement

At `R >= 18` a step does three things that it does not do at version 17:

| When | What |
|---|---|
| Before the first closed day | It finds accounts: in every LEDGER slot whose `opening_day` is 0 and whose AUTH slot has `status` 1 it writes the opening day, formed from `stated_day` and the two ends of the window (`NC-GYM-CARD-ENGINE-TICK-231`) |
| At each closed day `d` | It closes a cycle only of accounts whose opening day lies before `d` (`NC-GYM-CARD-ENGINE-TICK-232`) |
| At the same day | It takes an account whose opening day lies after `d` as not open: nothing is added to a daily sum, and HISTORY gets what a closed account gets (`NC-GYM-CARD-ENGINE-TICK-238`) |

Everything else it writes is what it writes at version 17 (`NC-GYM-CARD-ENGINE-TICK-233`). For the documents that prescribe the whole step, those of the openings go before the others where they differ (`NC-GYM-CARD-ENGINE-TICK-239`). Below version 18 the two bytes have no influence and stay as they are (`NC-GYM-CARD-ENGINE-TICK-234`). The stated day it reads and never writes (`NC-GYM-CARD-ENGINE-TICK-237`).

- **Also at a step that closes no day.** The first TICK of a run closes none and finds the accounts that were open before the range. A program that looks only when a day closes gives those accounts the first day of the range (`NC-GYM-CARD-ENGINE-TICK-235`).
- **Before the days, not after them.** The opening day can lie before days that the step closes, and the step then closes cycles of the account that it finds. A program that finds accounts after the closes leaves those out.
- **The window begins at the TICK before.** `last_settle_ns` is read before the step writes its own timestamp there. After that it would give the end of the window for its beginning.
- **Not in an ignored TICK.** A TICK that is not effective returns before anything is read, as at every version.
- **Exact arithmetic.** The last day is `(S − 1) / DAY_NS`, formed in 64 bits from an `S` of at least `START_NS`, which is above 0. The stated day is formed in signed 64 bits, since a `stated_day` of 0 beside a `START_DAY` of 1 gives a day below 0. The value stored is at most `DAYS + 1`, 3,661, and fits `u16`. A table that no stream produces, for example one with 65,535 in `opening_day`, closes no cycle of the account and gives no panic (`NC-GYM-CARD-ENGINE-TICK-236`).

### 22.3 Which slots a step reads

A step at version 17 reads every AUTH and every LEDGER slot at each effective TICK, to close windows and to count days past due. Finding is a test in that pass, so it needs no index and no note of the `ACCOUNT_OPEN` records of a window. §4.1 is unchanged (`NC-GYM-CARD-ENGINE-SETTLE-271`).

**Restarts.** An opening between a TICK and a CHECKPOINT is committed with its `stated_day` and with `opening_day` 0, and the next step finds the account from the table, whichever process makes the step (`NC-GYM-CARD-ENGINE-SETTLE-272`). A program that keeps the accounts of a window in its own memory loses those that a restart separates from their step.

### 22.4 Interface

```rust
// layout
impl<S: SlotRead> LedgerSlot<S> { // from rules version 18 on
    /// 0 while no step has found the account open, else the days from START_DAY to the opening day, plus 2.
    pub fn opening_day(&self) -> u16; // 30
}
impl<S: SlotRead> AuthSlot<S> { // from rules version 18 on
    /// 0 while the account is not open, else the days from START_DAY to the day of the opening's timestamp, plus 2.
    pub fn stated_day(&self) -> u16; // 46
}
```

- **Slots.** At version 18 `fields`, `field`, `reserved` and `byte_name` know the new fields of LEDGER and AUTH, and every other byte as at version 17 (`NC-GYM-CARD-ENGINE-RUN-461`).
- **Records.** The kinds, the payload and the constants are those of version 17. `RecordKind::all(18)` equals `RecordKind::all(17)`.
- **Parameters.** Those of version 17, with the same bounds. No run parameter is added.

### 22.5 A process that applies another version

No change into or out of version 18 is defined (`../rules/account-openings-design.md` §9). Under a manifest that names 18 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-462`), and 18 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-463`). `unchecked_change` switches off neither refusal.

### 22.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who writes the opening day** | Settlement | An operator, when it applies the `ACCOUNT_OPEN` | The record reaches the AUTH slot and no LEDGER slot, and an operator knows the timestamp of a record but neither end of the window. |
| **Who writes the stated day** | `card.limit` | `card.issuer`, with two more bytes in its mask or in bytes `6..8` | `card.limit` owns the two bytes already. Another mask would change ownership at one version, and `6..8` are held for the account's rate. Given up: an operator named after the limit also keeps a day. |
| **How new accounts are found** | A test in the pass over all accounts | A note of each `ACCOUNT_OPEN` beside the noted approvals | The pass is made in any case. A note is state in memory, which a restart loses. |
| **Where the condition stands** | At the close of a cycle | A later start of the loop over the closed days for each account | The loop over the days is common to all accounts. |

## 24. Rules Version 20

Limits by entry method, and giving back to a virtual card, are the matter of `../rules/entry-limits-design.md`. A run of version 20 has the operators of version 18, in the same order, with the same slot masks and the same scratch bytes (`NC-GYM-CARD-ENGINE-OPS-421`). Five things differ: `card.network` tests one more kind of request and drops one, `card.issuer` knows one note more and sets one bit more, and settlement writes two AUTH fields that it left alone. The engine is as it is.

### 24.1 `card.network`

**First it drops what is out of reach.** For an `AUTH_DECIDE` whose `op_scratch[0]` is 2 and whose request number is `network_next + 16` or more, it returns `DROP` before it writes a byte (`NC-GYM-CARD-ENGINE-OPS-430`). The operators behind it skip the record, so `window_next`, the log and the count of the request limit stay as they were (`../rules/entry-limits-design.md` §2.4). The sum is formed in 32 bits (`NC-GYM-CARD-ENGINE-OPS-431`). It is the only record that `card.network` does not pass on.

**It cannot say so.** `REJECT`, which makes a dead letter, is valid for the first operator alone and before any write. `card.edge` is first and owns no byte of the slot, so it cannot compare the number. An operator at a later place that could reject a record it has not written for would turn the drop into a dead letter.

For an `AUTH_DECIDE` that is routed, in time and claimed, with no token or a good one, it makes the entry test of `../rules/entry-limits-design.md` §2.2 on `entry_points` (byte 39) and `network_next`, both in its own zone. Whether the request is claimed it reads from `op_scratch[0]`, where `card.edge` has put the result (§14.2). Its note has one value more (`NC-GYM-CARD-ENGINE-OPS-422`):

| `op_scratch[1]` | Meaning |
|---|---|
| 1 | routed and in time, and the entry limits let it pass or do not look at it |
| 2 to 6 | as at `R = 18` (§22) |
| 7 | routed and in time, and the entry limits refuse it |

A request that passes adds its cost to `entry_points` before the operator returns; nothing else changes the byte at intake (`NC-GYM-CARD-ENGINE-OPS-423`). A request with the note 7 is an answer in time like any other: it marks an open block of stand-in as one with the note 1 does. The sum is formed in 32 bits or more (`NC-GYM-CARD-ENGINE-OPS-424`).

**It does not know whether a request is fresh, and need not.** Only the decision log says that, in the issuer's zone. But every `AUTH_DECIDE` that it passes on raises `network_next`, routed or not. So a number that has been answered, or that lies below the window, is always below `network_next`. While points are limited such a request fails without a cost. While they are not, nothing is recorded. The note that it leaves is of no effect: `card.issuer` drops a repeat before it reads it.

### 24.2 `card.issuer`

For an `AUTH_DECIDE` that it logs, the order is virtual card good, open account, request limit, entry limit, controls of the virtual card, funds. On 7 it makes the first three of these tests as on 1, and where none refuses it logs code 11 (`NC-GYM-CARD-ENGINE-OPS-425`). Code 11 leaves `holds_window`, `card_left` and `card_word` alone (`NC-GYM-CARD-ENGINE-OPS-426`).

With the first `AUTH_RECORD` it sets bit 7 of `presentation` when the leg carries the virtual card's number and `posted` is 0 (`NC-GYM-CARD-ENGINE-OPS-427`). `posted` lies in its own zone of the slot. It reads the field and never writes it (`NC-GYM-CARD-ENGINE-OPS-224`).

`card_left` is read and compared as a signed number (`NC-GYM-CARD-ENGINE-OPS-428`). A compiler does not object to the unsigned reading, and it approves everything once the amount is below 0.

### 24.3 Settlement

The step that closes a cycle of an account sets `entry_points` of its AUTH slot to 0, where it sets `cycle_requests` to 0 already (`NC-GYM-CARD-ENGINE-TICK-271`). It is a write of one byte and not one of the network's eight.

`card_left` follows `../rules/entry-limits-design.md` §5.2. The step has the changes of an approval's use at hand when it changes `hold` and `posted`. It gathers the sum for each marked approval and applies them after the window close, in the order of the approval slots (`NC-GYM-CARD-ENGINE-SETTLE-302`). An amount that a window close gives back is applied at the close, before any of them. The sum is formed in 64 bits, and only the result is held between the two stops (`NC-GYM-CARD-ENGINE-SETTLE-303`): one change can be larger than the field.

The handler needs no memory for this beside the table (`NC-GYM-CARD-ENGINE-SETTLE-304`). A marked approval that is closed already when its decision arrives is found through the window, as the write of its `response` finds it. Approvals with code 11 are due as those with 10 are (`NC-GYM-CARD-ENGINE-SETTLE-301`).

### 24.4 Interface

```rust
// consts
pub const RULES_VERSIONS: [u32; 20] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 21];
pub mod response { pub const DECLINED_ENTRY: u8 = 11; } // from rules version 20 on
/// Bit 7 of `APPROVAL.presentation`: the approval was made with the virtual card. From rules version 20 on.
pub const PRESENTATION_VIRTUAL_CARD: u8 = 0x80;

pub struct EntryLimits { pub max_swiped: u32, pub max_keyed: u32, pub max_on_file: u32, pub max_online: u32, pub points: u32 }
impl RunConstants { /// `None` below rules version 20.
    pub fn entry_limits(&self) -> Option<EntryLimits>; }

impl<S: SlotRead> AuthSlot<S> { // from version 20 on
    pub fn entry_points(&self) -> u8;       // 39
    pub fn card_left_signed(&self) -> i32;  // 56, the bytes of `card_left`
}
```

- **Kinds.** `RecordKind::all(20)` is `RecordKind::all(18)` (`NC-GYM-CARD-ENGINE-RUN-491`).
- **Slots.** `fields`, `field`, `reserved` and `byte_name` know `entry_points` at version 20 and call byte 39 reserved below it. Bytes `56..60` keep the name `card_left` and get the type `i32` (`NC-GYM-CARD-ENGINE-RUN-492`).
- **Parameters.** Those of version 18 and the five of `../rules/entry-limits-design.md` §2.1, each refused outside its range under its own name (`NC-GYM-CARD-ENGINE-RUN-493`).
- **Versions.** No change of version to or from 20 is defined (`NC-GYM-CARD-ENGINE-RUN-494`, `NC-GYM-CARD-ENGINE-RUN-495`). `unchecked_change` switches off neither refusal.
- **Restart.** Points, mark and amount left stand in the table (`NC-GYM-CARD-ENGINE-OPS-429`).

### 24.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who counts the points** | `card.network` | `card.issuer`, which knows the answer | Bytes `0..32` and `56..64` of AUTH are full |
| **How the refusal travels** | A value of the note that is there | A scratch byte of its own | `card.issuer` reads the note for every request already |
| **Where a request out of reach is stopped** | `card.network` | `card.edge`; `card.issuer` | `card.edge` sees no slot. When `card.issuer` stopped it, `network_next` and the count of the request limit would have moved already |
| **Two readers of one field** | `card_left_signed` beside `card_left` | One reader with an `i64` for every version | The reader of version 12 stays as it is, and a caller has to say which version it means |
| **Where amounts are gathered** | One sum for each approval, applied after the postings | At each of the five changes of `hold` and `posted` | A step that confirms and posts would show an amount in between, and the stops would act on it |

## 25. Rules Version 21

Card numbers that are resolved in front of the engine are the matter of `../rules/card-numbers-design.md`. A run of version 21 has the operators, masks, scratch bytes and settlement of version 20. `card.edge` asks another form of a number (`NC-GYM-CARD-ENGINE-OPS-451`), and asks it by the function that the resolver uses (`NC-GYM-CARD-ENGINE-OPS-454`). It computes the evidence value of a leg from the resolved record, so the account comes first and the value second, and a leg that it rejects for its value has the account in its dead letter (`../rules/card-numbers-design.md` §5.3). What the other three do with a resolved record is what they do at version 20 with its twin (`../rules/card-numbers-design.md` §7.1; `NC-GYM-CARD-ENGINE-OPS-452`, `NC-GYM-CARD-ENGINE-OPS-453`). What is new stands between the source and the engine: a **resolver**, which gives each request its account, and its file `numbers.bin`. The engine is as it is; `../rules/card-numbers-design.md` §2 names the places in it that this rests on.

### 25.1 The order of the wrappers

```
engine → addressed approvals (§4.1) → resolver → the observer of start (§5.4) → the caller's source → ingress.bin
```

`assemble` puts the resolver around the source it is given, and the wrapper of §4.1 around the resolver (`NC-GYM-CARD-ENGINE-SETTLE-321`). That wrapper reads the approval's slot in `domain_id` of the record legs. In front of the resolver this field is 0 in every one of them, and no approval would ever be found due. At `R <= 20` there is no resolver (`NC-GYM-CARD-ENGINE-SETTLE-333`).

`SETTLE-078` said that the source which `assemble` builds returns the caller's records unchanged. It ends at version 20. From 21 on the outer wrapper still changes nothing, and the resolver changes the four fields of the rules on the two kinds of leg, and no other byte (`NC-GYM-CARD-ENGINE-SETTLE-322`). `RUN-069` and `RUN-129` end with it: they promised that each call of the engine reaches the caller's wrapper and brings back that wrapper's own result. At version 21 this holds between the resolver and what the caller gave, for the source as for the storage of the file (`NC-GYM-CARD-ENGINE-RUN-523`). The engine gets the records, the length and the errors of the resolver.

§1 says that nothing outside the table matters. At version 21 one thing does: the list of numbers. Like the table it is brought back from what a commit counted, and from nothing else.

### 25.2 A pull

The resolver has a buffer of one batch, allocated once. In `pull`:

1. When nothing is held back, it pulls the inner source once, for as many records as it was asked for.
2. It takes the records one after the other: judges a creation, resolves a leg, hands on.
3. It stops behind the first record whose `status_flag` is `0xFF`, whether or not the engine will accept it, and holds back the rest.
4. Behind such a record it writes and syncs the entries that are new, and returns (`NC-GYM-CARD-ENGINE-SETTLE-325`).

It never pulls the inner source while something is held back (`NC-GYM-CARD-ENGINE-SETTLE-323`, `NC-GYM-CARD-ENGINE-SETTLE-324`). So `sidecar_offset()` always speaks of exactly the records that were handed on (`NC-CORE-RT-074`). It returns 32 times the number of entries that are written and synced (`NC-GYM-CARD-ENGINE-SETTLE-326`).

A CHECKPOINT that the engine rejects also ends a pull and may write. That costs a sync and does no harm: the next commit counts the entries.

After an END_OF_STREAM that the engine accepts the resolver changes and writes nothing more (`NC-GYM-CARD-ENGINE-SETTLE-331`). The engine asks for nothing then, but a source must not rely on it.

A write or a sync that fails ends the pull with that error. No record of the pull is handed on, and the engine ends the run (`NC-GYM-CARD-ENGINE-SETTLE-329`).

*No write during a commit.* The first stage sends the barrier and waits until it is committed before it pulls again (`NC-CORE-RT-074` and the engine's barrier). `numbers.bin` and an image are never written at the same time.

### 25.3 A restore

Before `restore_sidecar` the engine calls `seek` and pulls one record, to compare it with the image. Until then the resolver hands records on as they come, and calls nothing on its file. `seek` drops what is held back (`NC-GYM-CARD-ENGINE-SETTLE-327`).

**The index of a record** is what an entry holds, so the resolver has to know where in the input it stands. After a restart that is not 0. The engine seeks to the record before the offset, pulls it, and seeks to the offset itself; on a fresh start it seeks to 0 alone. So the first record behind `restore_sidecar` has the index that the last `seek` named, and each record handed on after it one more (`NC-GYM-CARD-ENGINE-SETTLE-334`). A resolver that begins again at 0 finds every account and writes wrong entries (N16).

`restore_sidecar(L)` then does, in this order (`NC-GYM-CARD-ENGINE-SETTLE-328`):

1. open the file and ask for its length, and refuse when it is below `L`;
2. when `L` is not 0, read `L` bytes from offset 0, check each entry, and fill the list;
3. when the file is longer than `L`, `set_len(L)` and `sync_data`;
4. call `restore_sidecar(L)` on the inner source.

A file that is refused is left as it was, tail included, because nothing is cut before every entry has passed.

The call to the inner source is the last, because the probe of the proof leaf takes it for the end of the restore (`NC-GYM-CARD-PROOF-078`).

The sinks are cut before. A kill between the two leaves sinks that are cut and a file that is not. The next restore chooses the same image and cuts what is left. What a stopped and resumed run gives is what one gives that was never stopped (`NC-GYM-CARD-ENGINE-SETTLE-332`).

### 25.4 The file in the start sequence

`numbers.bin` is reached through a `Storage`, the engine's interface for the savepoint, and not through `std::fs`. It has a seam of its own, since the savepoint's storage is moved into the engine: `Seams::numbers`. The file lies in the directory of the savepoint's base path, beside the images. Whatever wraps the one can wrap the other, and that is how the fault injection of the proof leaf reaches it (`NC-GYM-CARD-ENGINE-RUN-517`).

The steps of §5.4 at `R >= 21`:

| Step | What is added |
|---|---|
| 7 | `numbers.bin`, when it exists, is a plain file (`NC-GYM-CARD-ENGINE-RUN-513`). A valid image whose `slab_write_offset` is no multiple of 32 or above `128 × A` is refused |
| 8 | When an image is valid, `numbers.bin` exists as the sinks do (`NC-GYM-CARD-ENGINE-RUN-514`) |
| 9 | `numbers.bin` is at least as long as the newest valid image counts, and its entries up to there pass the check of §25.3. Nothing is cut (`NC-GYM-CARD-ENGINE-RUN-515`) |
| 10 | Nothing: the sum stays a lower bound, and the list is not in it |
| `create_sinks` | creates `numbers.bin` with the two sinks by the same rule, and syncs the directory after all three (`NC-GYM-CARD-ENGINE-RUN-516`) |

These checks come before any wrapper is called and any sink is cut, like all others. The resolver makes them again, since `assemble` can be called without `start` (`NC-GYM-CARD-ENGINE-SETTLE-330`).

Among several refusals the first is given, as in §5.4. The new ones take these places in the order of `RUN-045` (`NC-GYM-CARD-ENGINE-RUN-524`): the kind of `numbers.bin` directly behind that of `dlq.bin`; the length that a valid image counts directly behind the check of the images; a missing `numbers.bin` directly behind a missing `dlq.bin`; its length and its entries directly behind the checks of the restore. A directory of that name, or a file that cannot be opened to be read and written, is `NC-E-IO` as for a sink (`NC-GYM-CARD-ENGINE-RUN-525`).

**Without `start`.** `assemble` opens no file. The resolver opens `numbers.bin` in `restore_sidecar`, to be read and written, and never creates it: that is the part of `create_sinks`, or of a caller that does without it. A file that is not there is refused, at length 0 as well (`NC-GYM-CARD-ENGINE-SETTLE-335`).

At `R <= 20` no step looks at the name, and a file that has it is left alone (`NC-GYM-CARD-ENGINE-RUN-521`).

**At the end of a run** the file may be longer than the last commit counts: entries behind the last accepted CHECKPOINT. `stream_digest` and every comparison take the first `slab_write_offset` bytes of it, as the sinks are read up to the counts of the image (`NC-GYM-CARD-ENGINE-RUN-518`). `Begun::check` (§5.5) therefore asks that it is there and not shorter than that, and does not ask for an exact length as it does of the sinks (`NC-GYM-CARD-ENGINE-RUN-526`).

### 25.5 Refusals

| Code name | Exit code | Refusal |
|---|---|---|
| `CARD-E-FILE-KIND` | 65 | `numbers.bin` is not plain |
| `CARD-E-SINK-MISSING` | 65 | `numbers.bin` is gone and a valid image counts it |
| `CARD-E-NUMBERS` | 65 | `numbers.bin` is shorter than a valid image counts, one of its entries is damaged or belongs elsewhere, or the image counts a length that no run writes |
| `CARD-E-VERSION` | 64 | 21 is to be applied to a run of another version, or another to one of 21 (`NC-GYM-CARD-ENGINE-RUN-519`, `NC-GYM-CARD-ENGINE-RUN-520`) |

`CARD-E-NUMBERS` is a new name.

### 25.6 Interface

```rust
// consts
pub const RULES_VERSIONS: [u32; 20] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 21];
pub const NUMBERS_FILE: &str = "numbers.bin";
pub const NUMBERS_ENTRY: usize = 32;

// record, from rules version 21 on
/// The number of this class and issuer with these eight drawn digits. `None` for a class above 3 or digits above 99,999,999.
pub fn drawn_number(class: u8, issuer: u16, digits: u32) -> Option<u64>;
/// The class of a number that has its form and this issuer.
pub fn drawn_class(number: u64, issuer: u16) -> Option<u8>;
/// What `card.edge` lets through as a creation, and the resolver enters: the one test of both.
pub fn creation(rec: &WireRecord, constants: &RunConstants) -> Option<Creation>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Creation { pub account_slot: u32, pub class: u8, pub number: u64, pub binds: bool }

// numbers
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry { pub number: u64, pub account_slot: u32, pub class: u8, pub bound: bool, pub record_index: u64 }
impl Entry { pub fn to_bytes(&self, run_tag: u64, place: u64) -> [u8; 32]; pub fn from_bytes(b: &[u8; 32], run_tag: u64, place: u64) -> Option<Self>; }
/// The list and the file, without a source: what the resolver and the image check share.
pub struct Numbers { /* private */ }
impl Numbers {
    pub fn read(bytes: &[u8], constants: &RunConstants) -> Result<Self, NcError>;
    pub fn account(&self, number: u64) -> Option<u32>;
    pub fn enter(&mut self, c: Creation, record_index: u64);
}
pub struct Resolver<S, Nu: Storage> { /* private */ }
impl<S: Source, Nu: Storage + Send> Source for Resolver<S, Nu> where Nu::File: Send { /* 25.2, 25.3 */ }

// run
pub struct Seams<S, E, D, St, Nu> { pub source: S, pub egress: E, pub dlq: D, pub storage: St, pub numbers: Nu }
```

A `Source` has to be `Send`, and the resolver keeps the open file. `Storage` asks nothing of its `File`, so `assemble`, `start` and `Wrappers` have to ask for `File: Send`, as `std::fs::File` is.

`Wrappers::storage` is called a second time for `numbers`, directly after the first (`NC-GYM-CARD-ENGINE-RUN-522`), so a caller that wraps the storage of the savepoint wraps this one without another method, and is told by the path which file a call concerns.

The parameters are those of version 20 (`NC-GYM-CARD-ENGINE-RUN-511`), and so are the record kinds and the names of the fields (`NC-GYM-CARD-ENGINE-RUN-512`).

### 25.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where the swap is made** | In a wrapper around the source | In `card.edge` | An operator is called when the slot is taken already, and is handed this one slot |
| | | A stage of the engine | A contract, a file format and a restore rule for every application, for one that needs it |
| **What ends a pull** | Every record with status `0xFF` | A CHECKPOINT that the engine will accept | The resolver does not know the last epoch. A pull that ends too often is right |
| **When the file is synced** | In the pull that ends with the CHECKPOINT | In a call of its own by the engine | The engine has none. The length must stand before `sidecar_offset` is asked |
| **How the file is reached** | A second `Storage` | `std::fs`; a `Sink` | Writes that the proof leaf cannot delay, tear or forget would be out of its reach. A `Sink` cannot be read back |
| **What the restore does with a bad file** | Refuses | Rebuilds the list from the ingress | Whoever damages a run should hear of it, as with a short sink |
| **When the file is cut** | After every entry has passed | Before it is read | A file that is refused would have lost its tail |
| **When the start looks at the file** | In step 9, before anything is changed | Only in `restore_sidecar` | The sinks would be cut by then |
| **The list in memory** | A hash map from number to slot, and two bits to a place | A sorted file that is searched | Four numbers to an account fit in memory where the slot table does |
