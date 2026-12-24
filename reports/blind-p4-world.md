# Blind reading: `world-specs.md` (NC-GYM-CARD-WORLD)

Read: that one file only. Line numbers below are the requirement numbers (`-140` = NC-GYM-CARD-WORLD-140).
"Notice" is a guess at how likely an implementer is to see the choice before coding.

## Counts

- Requirement lines read: 197.
- Forks: 17 (high impact 5, medium 7, low 5).
- Lines that need `world-design.md` or another absent document: listed after the forks; not counted.

## High impact

**F1. What an edit "names"** (-140, with -167, -168, -169, -170, -171, -172, -153)
"has moved, copied, changed or named a message ... that the target's own edit would move, copy, change or name".
- Build 1: "names" = any message whose slot the edit writes or refers to. `request_number_repeated` on (a, n) names request (a, n-1); `request_number_foreign` names (b, n); `wrong_account` names b's opening.
- Build 2: "names" = only the request that a clearing refers to (`early_clearing`, `orphan_clearing`).
- Build 1 has a further hole: in `wrong_account`, `request_number_foreign` and `request_number_beyond_log` the named slot comes from a draw made after the target was picked, so eligibility would depend on a later draw. And does copying or changing a clearing "name" its request?
- Input: `request_number_repeated:1` plus a second kind that can choose request (a, n-1). `E` differs by one, so `below(E)` picks another target and all later bytes and `applied` lines differ.
- Notice: medium. Most would pick one reading silently.

**F2. `base_ingress_sha256` when the base is itself mutated** (-187)
"the lines `base_ingress_sha256`, `base_kind` (`well-formed` or `mutated`)".
- Build 1: the `ingress_sha256` of the base manifest that was handed in.
- Build 2: the `base_ingress_sha256` line already in the mutated manifest (the well-formed root), carried over.
- Related: whether the base's `mutation_seed`, `mutation` and `applied` lines are dropped (build 1) or kept.
- Input: any edited stream whose base manifest has `kind = mutated`.
- Notice: low to medium.

**F3. Target directory of `world::mutate` that does not exist, or holds a stray `ingress.bin`** (-078, -083, -131)
"If the target directory of `world::generate` does not exist" and "If the target directory of `world::generate` holds no `ingress.manifest`" speak of `generate` only.
- Build 1: `mutate` creates the directory and replaces a stray `ingress.bin`, as `generate` does.
- Build 2: `mutate` fails with 74 (-082) on a missing directory, or refuses to overwrite a stray stream.
- Input: `mutate` into a path that does not exist: exit 0 against exit 74.
- Notice: high for the missing directory, low for the stray file.

**F4. Precedence when two refusals apply** (-004/-009 with -084; -130/-131/-133 with -132; -196 with -195)
No order is stated, and the exit codes differ.
- `generate`: `accounts` out of range and an unparsable `ingress.manifest` in the target: 64 or 65. The same for -009, which is only known after all attempts are drawn; a build that looks at the directory first never gets there.
- `mutate`: an unknown kind and a base stream with a wrong SHA-256: 64 or 65.
- `manifest_for_edited`: label `A_b` and a base of kind `edited`: 64 or 65.
- Notice: medium.

**F5. Which records count as requests on a broken stream** (-122, -129, with -121)
"the number of authorization requests in the stream"; "an account's authorization requests do not carry the request numbers `0, 1, 2, …`"; "the message numbers ... do not run `1, 2, 3, …`".
- Build 1: a request is an `AUTH_DECIDE` leg. Build 2: a request is a run (-121) that holds either leg.
- Input A: `drop_leg` that removes `AUTH_DECIDE`. Build 1 reports W10 (gap) and W16; build 2 reports neither.
- Input B: `split_by_tick`. The runs carry `s, s`. A build that numbers runs reports W10; one that ignores an adjacent repeat of the same number across a TICK does not.
- Input C: `wrong_account`. The request's account comes from `domain_id` in one build and from `account_slot` in the other, so W10 is reported or not.
- Notice: low.

## Medium impact

**F6. Base and unit of "position"** (-054, -110; contrast -148)
"shall name the record's position in the stream"; "report the position of the first record". Only -148 says "0-based".
- Build 1: 0-based record index. Build 2: 1-based ordinal, or the byte offset.
- Input: a stream whose third record is broken: 2, 3 or 256.
- Notice: medium.

**F7. Which record "breaks" a property that is an absence** (-110 with -116, -118, -120, -121)
- Build 1: the record that lacks its partner. Build 2: the first record found where another was expected.
- Input: a 00:00 TICK at position p with its CHECKPOINT missing: W6 at p or at p + 1. The same question arises for a missing TICK (W5), a missing opening (W8) and a message with one leg (W9). It is also open whether such a property counts as "broken at a particular record" at all.
- Notice: medium.

**F8. Kind of a data record with a bad status, in the checker's W1 count** (-111; contrast -191)
"its number of records in all or of any kind". The counting rule is stated in -191 for `manifest_for_edited` only.
- Build 1: the rule of -191: any non-control status, then `category_code`.
- Build 2: only status `0x01` counts as its kind; the rest go to `records_other`.
- Input: `status_poison:1`. Build 2 reports W1 besides W3; build 1 reports only W3 of these two.
- Notice: low.

**F9. Does the manifest reader check parameter ranges?** (-097, -084, -085, -108)
-097 names one ground for refusal, the round trip. A value such as `accounts = 0` or `settlement_period_s = 0` round-trips.
- Build 1: the reader accepts it. `generate` exits 64 (other parameters); `check` must survive a division by zero.
- Build 2: the reader refuses it. `generate` exits 65; `check` never gets a manifest.
- Input: a target directory whose manifest has `settlement_period_s = 0`.
- Notice: medium.

**F10. An input file that is missing or unreadable** (-082, -087, -132, -193)
-082 covers failures "while ... writes its output"; -132 covers a stream that "does not match".
- Build 1: a missing base `ingress.bin` or manifest is an I/O error, 74. Build 2: it does not match, 65 (as -087 rules for `generate`).
- Input: `mutate` on a base directory with a manifest and no `ingress.bin`. Also: `manifest_for_edited` with no edited stream; `generate` with a manifest it may not read.
- Notice: medium.

**F11. What is left of `ingress.bin` after exit 70** (-053, -055, -083)
"shall leave no `ingress.manifest`". Nothing is said about `ingress.bin` or the temporary file.
- Build 1: records are streamed to a temporary file; on a dead letter it is deleted and an older `ingress.bin` survives.
- Build 2: the temporary file, or a partial or complete new `ingress.bin`, stays in place.
- Input: a directory with an old `ingress.bin` and no manifest, and a run that dead-letters.
- Notice: medium.

**F12. Moves and insertions that share a place** (-142 with -153, -157, -158, -171, -180)
"When several applications ... insert records at one place" against "move its `AUTH_RECORD` leg to directly after the next TICK".
- Build 1: a moved leg counts as inserted; all follow table order.
- Build 2: -142 covers only new records; the moved leg stands directly after the TICK and the insertions follow it.
- Input: `duplicate_message:1` and `split_by_tick:1` with targets in one window (if the table has the order of this file, build 1 puts the copy first).
- Notice: low.

## Low impact

**F13. First `BASKET` draw of a burst attempt** (-034, -039, -041)
"`x` and `y` are the second and third draws". In a burst the merchant comes from the `BURST` stream, so the first `BASKET` draw has no use.
- Build 1: draw it and discard it. Build 2: never draw it, so the amounts use the first two values. This strains the words, but follows from code that calls `below(merchants)` only for ordinary attempts.
- Input: any burst; every burst amount differs.
- Notice: medium. One clause ("the first draw is made and discarded for burst attempts") closes it.

**F14. Stale temporary files** (-079, -083)
"replacing an `ingress.bin` or temporary file left there". The temporary name is not given.
- Build 1: a fixed name, so a leftover is overwritten and renamed away. Build 2: a unique name (process id), so an older leftover stays unless it is searched for.
- Input: a directory left by a killed run; the file list after success differs.
- Notice: medium.

**F15. A refused call and a directory that does not exist** (-006, -134 with -078)
"without creating, changing or removing a file"; "it shall write no file".
- Build 1: the directory is created only after all checks. Build 2: it is created first, and an empty directory stays after exit 64.
- Input: `mutate` with no eligible target (-133), or `generate` with too small `approvals_per_account` (-009), into a new path.
- Notice: medium.

**F16. Two requests with one approval slot, in W14** (-127 with -168)
"differs from that request in amount or payload".
- Build 1: the first request with that slot. Build 2: the latest one before the clearing. Build 3: any that matches.
- Input: `request_number_repeated` on a declined request n, where the clearing of n-1 stands after it. Build 2 reports W14; builds 1 and 3 do not.
- Notice: low.

**F17. Which message, when several refusals share code 64** (-005, -007, -010, -011, -086)
- Build 1: look at the directory first; the message names the directory. Build 2: draw the attempts first; the message names the smallest sufficient `approvals_per_account`.
- Input: a directory with a manifest of other parameters, and a request whose `approvals_per_account` is too small. Read strictly, both -010 and -086 bind the one message.
- Related: the number that -010 names may itself break the `slot_count` limit of -007; the text does not say whether to mention it.
- Notice: low.

## Terms used without a definition, and values never stated

- `splitmix64_once` (-013): is it the first `next()` of a generator seeded with the argument (gamma added first), or the output mix alone? Every byte depends on it. Probably fixed by `nc_datagen`; one formula or one test value would settle it.
- "kind number `k`" (-138): the numbers, and whether they start at 0 or 1, are not here.
- "data record" (-113, -117, -121): presumably every record whose status is not TICK, CHECKPOINT or END_OF_STREAM; never said.
- "small reference stream" (-023): no parameters, name or location.
- "temporary name" (-079, -081): not given.

Lines that cannot be built from this file, with the missing fact:
- -001, -002, -004: all other defaults and every accepted range (`world-design.md` §2.1, §2.2), including whether `settlement_period_s` must divide 86,400 (-069, -071 and -116 assume it).
- -017, and through it -033, -036 to -039, -060, -061: keys and draw order of each concern (§3.1); for `BURST`, where size, hour, milliseconds, merchant and gaps stand.
- -091, -101: names and order of the manifest lines (§6.1).
- -109, -137, -142, -147, -151: the W list (§7) and the kind table with its "Breaks" column (§8.3).
- -075, -113, -114, -123: zero fields and slot per kind (rules leaf §3.1, §3.2); -046, -047, -165: `auth`, `approval` and the slot plan (rules leaf).
- -050, -079, -191: record layout, status bytes and CRC coverage (ABI); -051 to -057: the model's interface and the meaning of "in egress" (rules, engine or proof leaf).

## What I would have had to ask before starting

1. For each mutation kind, which messages does its edit "name" for eligibility, and do slots drawn after the target count?
2. In what order are refusals checked in each of the three writing functions, and what is the exit code for a missing input file or a missing `mutate` target directory?
3. How does the checker classify and count records, requests and message numbers on a broken stream, and is a reported position a 0-based record index?
