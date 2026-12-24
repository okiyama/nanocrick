# Inspection: `world-design.md` (`NC-GYM-CARD-WORLD`), Phase 2

11 BLOCKING, 13 NON-BLOCKING. "Fork" marks text that admits two readings; both are given and none is chosen.

Line numbers in "Section" refer to `world-design.md`.

## Blocking

**1. `split_by_checkpoint` can produce a stream that `run` refuses.** §8 no. 7 (line 325).
Evidence: the eligible windows are those "that end at 00:00 UTC", which includes the last window of the range. The moved leg then lies between the final CHECKPOINT and END_OF_STREAM. `proof-design.md` §2.2 refuses such a stream with exit 65, and its §16 request 6 asks for this exclusion. The `hostile` fixture applies every kind twice, so a draw can hit it. `split_by_tick` in the last window is safe: the leg lands between TICK and CHECKPOINT.
Fix: in no. 7's Eligible, add "except the last window of the range".

**2. Fork: "the request's day" for a burst request that runs past midnight.** §4.3, §4.4 step 4, §5.1 (lines 173, 190, 224).
- Reading A: the UTC day of the request's timestamp.
- Reading B: the key day, i.e. the day the burst starts on (§3.1 keys `BASKET` and `CLEARING` by it).

The clearing instant "00:00 UTC of the request's day, plus the lag" differs by a day. Under B, lag 1 and submission time 00:00 put the clearing at the midnight the request has already passed, which breaks W14.
The same word is used in the tie-break "account, day, candidate". With the timestamp's day, candidate `N+i` of yesterday's burst and `N+i` of today's burst of one account in the same millisecond have equal keys, so the key is not unique. With the key day it is unique.
A hand model of the default draws found no such request in the slice at the default seed, so a slice golden would not expose the difference.
Fix: define two terms, for example "key day" (used in §3.1 and in the rank 3 order) and "timestamp day", and name one in §4.4.

**3. The accepted values of the behaviour parameters, and how a permille is decided, are missing.** §2.2, §2.3, §3.1 (lines 65-90, 121).
Evidence: §2.1 has an "Accepted values" column; §2.2 has none, yet §2.3 refuses "an unaccepted value". Several values reach `below(0)`, which is a division by zero: `burst_gap_max_s = 0`, `prompt_max_s = 0`, `candidates_per_day = 0`. `limit_step = 0` and `submission_step_s = 0` divide by zero in §4.1 and §4.2. Also open: `burst_permille` or `prompt_permille` above 1000, `burst_size_min = 0`, `cycle_day_min = 0`, `hour_weights` without exactly 24 entries, a weight sum or `1000·N` that overflows.
"With probability `burst_permille / 1000`" (and `prompt_permille`) never says which draw values mean yes. `below(1000) < p` is the natural form and matches the "happens" rule, but only that rule is written out.
`below(1)` is well defined: it consumes one draw and gives 0.
Fix: add an accepted-values column to §2.2, and one line in §3.1: "an event of permille `p` happens when `below(1000) < p`".

**4. The bytes of a mutated stream are not defined.** §3.1, §8 (lines 117, 313, 317-341).
Two correct implementations write different bytes, while `proof-design.md` §3 commits golden digests for `hostile`. Open points:
- whether application numbers start at 0 or 1 (they are part of the key);
- the draw and its order within a kind: drawn leg, bit, value;
- the bit numbering in the `corrupt_…` kinds, and how the excluded `CRC_PRESENT` bit is skipped (1,023 candidates with a shift, or a redraw);
- the range and mapping of the drawn unknown kind (no. 13), the drawn id "of another slot kind" (14) and "another account's" (16);
- the order of the offered values in 12, 15, 17 and 21, which the index selects;
- the fields of an `orphan_clearing` other than amount, timestamp and message number (approval index, account, merchant, category);
- what a kind listed twice in the request means.

Fix: add a "Draws after the target" column giving each `below(n)` in order and its mapping; state "applications are numbered from 0 within a kind"; state that an orphan clearing copies every other shared field from the request; refuse a repeated kind.

**5. The "used" rule does not cover everything it claims.** §8 (line 313).
- Partners. It takes the drawn target "or, if it is already used, the next unused one". For `swap_messages` (partner message), `ordinal_repeated` (previous request) and `early_clearing` (request), the target can be unused while the other message is used. Fork: only the target is tested, so two applications touch one message; or the target is skipped when any message it involves is used. The sentence "so no two applications touch the same message" holds only under the second.
- Control records. Only messages count as used, and §1.1 defines a message as an opening, a request or a clearing. Two `corrupt_tick` (or `corrupt_checkpoint`) applications may therefore pick the same record, and two equal bit draws would restore it.

Fix: "A target is eligible for selection only when it and every record the edit would move, change or name are unused; TICKs and CHECKPOINTs that are changed count as used."

**6. Edits that insert at the same place have no order.** §8 nos. 2, 6, 19 (lines 320, 324, 337).
Evidence: `duplicate_message`, `split_by_tick` and `orphan_clearing` all write "directly after" a TICK. Applications on different messages of one window share that TICK, and "used" does not separate them. (`split_by_checkpoint` writes after the CHECKPOINT and has at most one target per window, so it does not collide.)
Fix: "Records inserted at one place appear in the order of application (table order, then application number)."

**7. `swap_messages` does not always break W4.** §8 no. 5 (line 323).
Evidence: the edit swaps with the account's *next* message, but eligibility asks for *a* later message with a later timestamp. When the next message has the same timestamp and a further one is later, the target is eligible and the swap leaves timestamps in order. Clearings of one merchant and day share a timestamp by design (§4.4), and other coincidences on a quarter hour occur. A hand model of the default draws, treating every purchase as approved, found 1,313 such messages in the slice and 45 with 40 accounts.
Fix: Eligible becomes "authorization or clearing whose account's next message has a later timestamp".

**8. Fork: the target of `split_by_tick`.** §8 no. 6, inherited by no. 7 (lines 324, 325).
"The last message of two or more legs in a window":
- Reading A: the window's last message, eligible only when it has two or more legs.
- Reading B: the last among the window's messages that have two or more legs, whatever one-leg messages follow it.

The eligible lists differ, so the targets and bytes differ.
Fix: state one of them.

**9. The record counts of a mutated manifest are undefined.** §6, §8 (lines 276-279, 311).
Fork on "the slot plan and all numbers stay those of the base":
- Reading A: the manifest's counts also stay those of the base. Then W1 (`ingress_bytes = 128 · records_total`, counts per kind) is broken by every kind that adds or removes a record.
- Reading B: only slot plan, message numbers, approval indexes and ordinals stay, and the counts describe the new file.

Under B it is also open how a damaged record is counted. `corrupt_checkpoint` can flip a status bit and `unknown_kind` removes the record kind. `proof-design.md` §1 computes `E = records_checkpoint − corrupt_checkpoint applied`, which double-subtracts if a CHECKPOINT with a damaged status is no longer counted as one. The world counts (`requests`, `clearings`, …) have the same question.
Fix: "Counts describe the mutated file; a record is counted under the kind it had in the base, and an inserted copy under the kind of its original. World counts stay those of the base."

**10. The manifest is not canonical as specified.** §6 (lines 269-279).
The stream identity is the SHA-256 of this text, so any freedom in it changes the identity. Open points:
- `seed`: with or without `0x`, zero-padded to 16 digits or not;
- `mutation_seed`: by the letter decimal, although `seed` is hexadecimal;
- tables of tuples: `limit_bands`, `activity_classes` and `categories` have several columns, and "comma-separated" does not say how rows and columns are flattened or whether the category's kind text is included;
- the syntax of the `mutation` and `applied` lines, and the order of the `applied` lines;
- "the target's record position": 0-based or 1-based, first leg or drawn leg;
- whether the last line ends in LF, and whether the parameters follow the order of the §2 tables.

Fix: add a short grammar and one complete example manifest.

**11. W9 is not always broken by the mutations that name it, and no property requires a known record kind.** §7 W3 and W9, §8 nos. 1 and 13 (lines 293, 299, 319, 331).
Evidence: the document allows one-leg messages (nos. 3, 4 and 6 require "two or more legs"). `duplicate_leg` on such a message gives two complete, consecutive messages with one message number, which breaks W10, or W9 only if a message is delimited by its number. `unknown_kind` on a one-leg message leaves no rule for how many legs it should have. W3 checks status and layout id only. The promise that `check` "must report" the named property then fails.
Fix: in W3 add "and a record kind the rules leaf defines", and let no. 13 break W3; in W9 add "a message is the maximal run of consecutive data records with one message number, and holds each of its kind's legs exactly once".

## Non-blocking

**12. Properties the generator guarantees but §7 omits.** §7.
- END_OF_STREAM has `sequence_id` zero and is stamped with the end of the range. W4 only bounds it from below, W7 only places it, and the ABI zero rule does not cover `sequence_id`.
- `slot_count = 1 + 2·A + A·C + H`, `statements_per_account` equals the months touched, and `approvals` equals the number of requests in the file. A wrong slot plan would pass `check`.
- The first tick id. W5 asks only for consecutive ids; §5.3 says they follow the rules leaf's numbering.
- A clearing's account and merchant equal its request's. W14 covers the amount only.
- Every data field the rules leaf leaves unused is zero, if the rules leaf wants that.

Fix: extend W1, W5, W7 and W14 by those clauses.

**13. END_OF_STREAM has no rank.** §5.1, W15. It shares its timestamp with the last TICK and CHECKPOINT. §5.3 fixes its place, so bytes are not at risk. Fix: add "END_OF_STREAM last" to the table.

**14. The time unit is implied.** §4.3. Times are in milliseconds, and the ABI field is `timestamp_ns`. Fix: "a record's `timestamp_ns` is the time in milliseconds times 1,000,000". The largest accepted date, and `bad_timestamp`'s 366 days beyond it, fit in 63 bits.

**15. Key widths are implied.** §3.1. Fix: "every key component is an unsigned integer zero-extended to `u64`". No component is a pair and the day is never negative, so nothing else is open.

**16. "Appends it to that decision's list" does not work for `BURST`.** §3.1. Its list ends in a variable number of gaps, so an appended draw shifts with the burst size. Fix: say that a new burst decision takes a new concern.

**17. "Holds one day of purchase attempts" fails for long bursts.** §9 (line 374). A burst runs past midnight, and nothing bounds `burst_size_max · burst_gap_max_s`. Fix: "one day of purchase attempts and the burst requests that run past it", plus a bound in the accepted values (finding 3).

**18. "Equal streams have byte-identical manifests" is too strong.** §6 (line 269). Two parameter sets can give the same bytes with different manifests, and the Stream identity decision (§11) relies on that. Fix: "equal parameters give byte-identical manifests".

**19. `approval_capacity` as a bound or an allocation.** §4.5. The generator passes nearly `2^32`. `proof-design.md` §9 has the same model return the whole slot region as bytes, which at 64 bytes per slot is about 256 GiB if it is allocated from the capacity. Fix: "the capacity is a bound; the model allocates approvals as they arrive".

**20. A cycle date on the final boundary.** §5.2 (line 238). `C` counts the months the range touches. The last TICK is at 00:00 of the day after the range, which for the slice is 1 February. If the rules leaf closes a statement at the 00:00 that *begins* the cycle day, accounts with cycle day 1 close on 1 January and 1 February and need two statement slots with `C = 1`. If it closes at the end of the cycle day, one is enough. Fix: settle it with the rules leaf and state here which boundary counts.

**21. Streams the proof leaf builds itself have no manifest rule.** `golden-cut(g)` (`proof-design.md` §3) and N1, N3 and N9 (§10, "a manifest made to match") are neither `generate` nor `mutate` output, while `kind` has only two values. A cut stream with the base's `end_date` also breaks W5 and W6. Fix: give the module a function that writes a manifest for a given edited stream, with a third `kind`; or say those manifests belong to the proof leaf.

**22. Two rows of the §9 knob table are slightly wrong.** `merchants` is given as "none", but the merchant sets category, amount and submission time, hence which purchases are approved and which clearings fit the range. Halving `settlement_period_s` also changes suppression and approvals (§3.2 says so). Fix: "no direct effect" and "adds `D·K` TICKs, apart from the effect of §3.2".

**23. A change in the oracle changes the stream.** §3.4, §5.4. The bytes depend on the model, yet reuse is decided by parameters, generator version, length and hash. A corrected oracle with an unraised version keeps an old stream in use, and the small reference stream may not show the change. Fix: say that a change to the oracle's approval decision also raises `GENERATOR_VERSION`.

**24. "The first record position that breaks it" is undefined for whole-file properties.** §7 (line 287). W1 (length, hash, counts), a missing TICK or a missing opening has no such record. Fix: "the first record position where there is one".

## Mutations: result of the walk through 1 to 21

- None makes the engine refuse the stream. A bad record is dead-lettered, and a corrupted CHECKPOINT only skips its epoch, because the next epoch need only be greater.
- Only no. 7 can make `run` refuse the stream (finding 1). No. 10 spares the last CHECKPOINT, and no kind targets END_OF_STREAM.
- A single flipped bit always breaks the CRC, the CRC field's own bits included, and the `CRC_PRESENT` exclusion is needed and present.
- These break the property they name on every eligible target: 2, 3, 4, 6 to 12, 14, 15, 17 to 21. For 3, 4, 6 and 7 this assumes a message is delimited as in finding 11. No. 16 does so only if the leg names its account outside its slot id (see the rules list). Nos. 1, 5 and 13 do not always (findings 7 and 11).
- Several kinds also break properties they do not name (for example no. 6 breaks W4, and W6 at midnight). That agrees with "one property the mutation always breaks".

## Scale formulas (§9)

Checked and correct: `(D·K + 1)` TICKs, `(D + 1)` CHECKPOINTs, one END_OF_STREAM, `slot_count`, state bytes, the approval capacity (`slot_count ≤ 2^32 − 1`), halving `P` adding `D·K` TICKs with the old `K`, and `E[H]`. For the defaults `r = 940` and `s = 9`, so `E[H] ≈ 0.985 · A · D`. The limit bands divide evenly by `limit_step`, `hour_weights` has 24 entries, and the default seed spells `CARDYEAR`.

## Engine and `nanocrick-datagen` claims

| Claim | Verdict | Evidence |
|---|---|---|
| `nc_datagen::SplitMix64` with `new(u64)` | CONFIRMED | `crates/nanocrick-datagen/src/lib.rs:16`; library name `nc_datagen` in its `Cargo.toml` |
| `next()` yields the draw | CONFIRMED | `lib.rs:21` |
| `nc_datagen::splitmix64_once(u64) -> u64` | CONFIRMED | `lib.rs:31` |
| It matches `conformance-design.md` §4.1 | CONFIRMED | multiplier `0xBF58476D1CE4E5B9` in both, `lib.rs:24` |
| "The `zoo/` copies use a different multiplier" | CONFIRMED | `0xBF58476D1CE5E4B9` at `zoo/petri/src/prng.rs:23`, `zoo/ants/src/prng.rs:23` |
| Each key step is a bijection | CONFIRMED | by reasoning: an addition, two xor-shifts with odd multipliers, a final xor-shift |
| A TICK, CHECKPOINT or END_OF_STREAM may carry a timestamp | CONFIRMED | `crates/nanocrick-core/src/validate.rs:39-46` does not test it; `abi-design.md` §4 "`timestamp_ns` is free" |
| The zero rule | CONFIRMED | `validate.rs:39-46`: layout, domain, category, primary, secondary, payload. `sequence_id` is not in it |
| CHECKPOINT `sequence_id` need only exceed the last committed epoch; steps of one are not required | CONFIRMED | `validate.rs:76` |
| TICK `sequence_id` is the tick id given to the handler | CONFIRMED | `crates/nanocrick-core/src/pipeline/exec.rs:533-534`; `runtime-design.md` §4. The engine does not check that ids are consecutive |
| The CRC of a control record is checked when `CRC_PRESENT` is set | CONFIRMED | `validate.rs:53`, before the status check |
| Without a CRC, a damaged CHECKPOINT can commit a wrong epoch and later ones are dead-lettered | CONFIRMED | `validate.rs:53, 76` |
| The golden fixtures stamp END_OF_STREAM zero | CONFIRMED | `lib.rs:197, 317` |
| Restore accepts another stream with a CHECKPOINT of the same epoch at the same position | CONFIRMED | `crates/nanocrick-core/src/restore.rs:11-12, 32-46`: only that record is examined, and its timestamp is not compared |
| Restore refuses another `slot_count` | CONFIRMED | `crates/nanocrick-core/src/savepoint.rs:852-854`, `NC-E-SAVEPOINT-CONFIG` |
| `slot_count` within a `u32` | CONFIRMED, stricter than the engine | the builder accepts up to `2^32` (`pipeline/mod.rs:633`) |
| A control record with a non-zero reserved byte is refused | CONFIRMED | `validate.rs:64-69` |

No claim was FALSE.

## Facts assumed from the rules leaf

1. Record kinds for opening, authorization and clearing; the legs of each kind and their order. An authorization has an account leg and an approval leg; at least one kind may have a single leg.
2. An authorization's account leg is keyed to the account's authorization slot and its approval leg to approval slot `h`.
3. Slot kinds and counts: one world slot, two slots per account, `C` statement slots per account, one approval slot per request, with the approval range last. `slot_count = 1 + 2·A + A·C + H`.
4. The slots of declined requests: the approval index counts approved and declined requests alike.
5. The field that holds the message number, shared by all legs, and which other fields legs share (amount, ordinal, timestamp).
6. Every leg names its account, and its approval index where it has one, outside its slot id. Otherwise W11 cannot be checked and `wrong_account` cannot be seen.
7. The per-window limit of 16 requests per account, the window ordinal starting at 0, and the ordinal field being wide enough to hold a value at or above 16.
8. Windows are half-open `[B, B + P)`, and a message stamped on a boundary belongs to the window it opens.
9. The numbering of windows, hence the tick ids, the id of the TICK at `start` included.
10. An opening is effective at the latest at the TICK that closes the opening window.
11. A request is approved exactly when its account leg goes to egress. `proof-design.md` §8 further assumes one egress record per approval.
12. The amount bound, below the largest `i64`, and amounts of at least 1.
13. One full clearing per approval. A clearing names approval index `h`, may arrive before settlement confirms the approval, and carries the amount.
14. A clearing after the end of the stream is not needed: approvals may stay open.
15. At most `C` statements per account, `C` being the calendar months touched (finding 20).
16. Where the credit limit, cycle day, merchant number and category are carried, and that a cycle day is 1 to 28.
17. Layout id `0xA0` (from `hld-gym.md`), and that undefined kind values exist for `unknown_kind`.
18. A `rules_version`, and record codecs usable by the generator.
19. The outcome of every mutated stream, unsealed records included.
20. No record of a well-formed stream is dead-lettered (§4.5 turns that into exit 70).

## Coverage

I looked hardest at the draw keys and event order, the mutation table applied edit by edit, and the manifest as the input of the stream identity. The two counts in findings 2 and 7 come from my own throwaway model of the draws, which treats every purchase as approved; they show that the cases occur, not their exact number in a real stream. I did not build or run any repository code, did not review the oracle or `proof-design.md` beyond where they touch this document, did not judge the realism of the parameter values, and did not open the drafting briefs in `card-year-run`. On form, I found no status markers, no measured performance numbers, no real bank or brand, and no drafting history.
