# Card numbers resolved in front of the engine: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- 28 December (`out/rulings/RULINGS-LIST.md` 4.2, T1; register entry D-163): for tokens it is enough that the software checks a number against the account the stream names; **nothing may say the pipeline swaps a token for the account**. A true swap was set aside as needing a stage in front of the engine.
- Julian then asked (30 December) for every set-aside item to be covered by the final version (`out/vfinal/PLAN.md`). Real card numbers are left out for good (`out/vfinal/NEVER.md`): all numbers here are invented.
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The text is written now on `cc/v12-text` at `ace46660` (versions 1 to 5, the texts of version 6, stand-in, version 10, the front of the path, and version 12, tokens and virtual cards, just finished and not yet inspected). Versions 7 to 9, 11 and 13 to 19 are not under it; they reach it later by merges.
- The source is the decision draft `decisions/card-numbers.md` on `cc/sk-entry-limits` at `05fed9db`, written in the revision after an independent review (`out/sk-entry-limits/REVIEW.md`, point 1; `out/sk-entry-limits/REPORT.md`, section "Revision"). Nobody but its author has read it.
- 4 questions, all taken as the draft recommends; none is marked "specialist first".
- **The first draft's claim that this needs an engine change was false.** A reviewer read the code: the card year's own source wrapper can resolve a number to its account before the engine looks up the slot.
- **Two readings.** The reviewer would have kept "check only" (cost and small yield; the same kind of failure tokens already bring). The coordinator took it as an area to build: the list is the first state beside the one table, so a kill can lose something new.
- The source keeps a list from number to account. The eight account digits of a number are drawn at random. The list is kept in a side file `numbers.bin` (32 bytes for each settled place) whose committed length stands in the savepoint; a restart cuts the file to it.
- A request with a number nobody has is a dead letter with no answer (a real issuer would answer "invalid card number"). A request that names an account is a dead letter too. A number leads to one account for the whole run.
- It reopens four settled things, each to be said in the text: the wrapper returned records unchanged; nothing outside the table mattered; egress and dead letters repeated the input record; a `CREDENTIAL` was judged once. Resolver and `card.edge` call one test.
- The attack must include a number used before it is created, both behind the last commit, with a kill after the creation: a file that is never cut shows nothing otherwise.
- The entries are on disk before the pull that ends with a CHECKPOINT returns.
- **Not closed, stated.** No resolver was tried. Clearings, refunds and payments still name the account; numbers are not secret in the input; a number is never replaced; no limit or counter per number (an operator may not read a second slot).
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 21, after tokens; the allotment gives no record kind, response code, slot kind or slot byte, and the draft asks for none. `ACCOUNT_OPEN` carries the card's number in `secondary_value` (the allotment gives that field to tokens). `slot_count` does not change, and still no run changes into this version in mid-year: accounts opened earlier would have no number.
- **Later and neighbouring areas, stated as needs and not written.** It needs tokens before it; nothing needs it. Tokens: the number stops containing its account, so the test that it does is replaced; the rules for credentials otherwise stay. The oracle builds the same list from the input with no file. The engine leaf of the card year gets the second wrapper, outside which the wrapper for addressed approvals must stand. The proof: the file is written through the same storage interface as the savepoint.
