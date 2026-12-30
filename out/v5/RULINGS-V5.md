# Rules version 5 (request limit, the mid-year rule): what is settled

Source of the rulings: `out/rulings/RULINGS-LIST.md` items 2.2, 2.6, 4.1 (the order of declines only) and 5, all accepted by Julian on 28 December 2026 ("Go ahead with your recommendations"). "Working" marks a reading by the coordinator that Julian has not seen; each is to be listed for him.

## Ruled

- The request limit is **rules version 5**, one version for the area. It lands after expiry (4) and before stand-in (6).
- Taken with these conditions (2.2): new requirement ids in a facet of its own (`LIMIT`; the facet `SWITCH` keeps its name); where the provisional text says "version 3" for the old version it says "the version before"; R4 ("a savepoint survives a changed pipeline") is worded as "attested" wherever it is claimed; a test on the assembled chain shows that a life of the old version has three operators; a hold that is open at the change and expires after it is a floor; the successor manifest stays the named next step and is not built.
- M1 limit requests, not money. M2 the limit begins by a record per account, not on a date. M3 one manifest for the year. M4 the new rule may touch edge, issuer and settlement by a few lines. M6 a leg repeated from before the limit may use it up. M7 a program may refuse a harmless change after any record of kind 6. M8 a pass has every floor, every kill kind and all five runs that must differ. M9 a year-long stream has a hold and a late fee at its July change. M10 the refusals are switched off in all runs of a comparison.
- Numbers (5): record kind 6 is `LIMIT_SET`; response code 5 is the limit's decline (stand-in later takes 6 and 7); invariants are named VL1 to VL5, not V26 to V30 (expiry holds V26 to V30); house rules are HR-M; requirement ids that collided with interest move to the facet `LIMIT`.
- The order of the decline tests is the one of 4.1: route, credential, open account, presentation, request limit, credential control, funds. Version 5 has only those of them that exist (presentation and credential control do not yet).
- LEDGER `40..48`: the limit writes only AUTH there, but its operator mask covers those bytes on every slot kind, so a test must show it writes AUTH only.
- The recorded digests, pins and texts of versions 1 to 4 do not move.
- Every corrected text gets one fresh inspection before code.

## Working (coordinator's readings)

- Version 5 stands on version 4 as `cc/v4` has it at `7c39fd22` (late fee, overtaken payments, expiry of a hold with `HOLD_DAYS`, V26 to V30), not on the older base the provisional branch `origin/claude/sk-mid-year-rule` (`5835ebf`) was written against. "After expiry the second half-year must also find holds that fall due" (2.6): the text must say what happens to a hold approved under the old version that expires after the change, with a worked example.
- The pair "limit and stand-in" (count the request, and let the network's answer stand) is written when stand-in lands, not now.
- Requirement numbers outside the facet `LIMIT` are the next free ones on the base. Version 3's and version 4's remaining lanes add no new numbers; if one does, it takes numbers after version 5's.
- Break numbers follow `BREAKS.md` on the branch (its test forbids gaps); the coordinator renumbers at merges.

## Forks the text author took (29 December), waiting on Julian

The eleven forks are listed in `out/v5/text/FOR-INSPECTOR.md` under "Forks taken, for Julian". The three that depart furthest from the rulings:

- `ENGINE-RUN-045` and `ENGINE-RUN-134` went from `[x]` to `[ ]`, because version 5 puts new start checks into the order they fix. The alternative is to split each into an old line that stays `[x]` and a new `[ ]` line.
- `SWITCH-052` is a floor for a payment owed across the change. The ruling names only the hold.
- The generated year alone gives "incomplete"; the comparison passes only beside the hand-made stream `Z`.

The zero-context inspection (`out/v5/text-inspect/INSPECT.md`) is asked for a view on each fork.

## State on 29 December, evening

- The text passed its zero-context inspection (`out/v5/text-inspect/INSPECT.md`, MERGE, no blocking finding) and a fix round. Accepted head `c4abb633`; pushed as `cc/v5-text` and as `cc/v5`, the branch the code lanes merge into.
- Fork 12, new, for Julian: a life started with `--life-record` gets no expected record counts, so the runs N1 to N5 that must differ still have to exit 0 (`PROOF-1316`, `PROOF-1317`).
- The inspector's view on forks 1 to 11 is in its report; I proceed on them as working readings.
- Code lanes follow `out/v5/text/FOR-BUILDERS.md` part B. Started: oracle (`cc/v5-oracle`) and wire plus pipeline (`cc/v5-pipe`). The world lane starts from the wire commit named in `out/v5/pipe/WIRE-DONE.md` once the oracle lane has landed too.
- Open: nobody has timed `attack change` and the 25 new matrix cells against the five-minute fast tier.
- Note for the owner of the engine's documents: `docs/high-level-design.md` line 20 and `docs/intent/core/core-design.md` line 14 say a chain runs in one to three stages; version 5 of the card year runs four. The core already tests four. Not changed on a card-year branch.

## State on 30 December, early

- Oracle lane handed back (`cc/v5-oracle` `c73a4fde`), inspection running. Pipeline lane handed back (`cc/v5-pipe` `45d1614a`; its wire commit is `d02f46f6`), inspection running. World lane started on `cc/v5-world` from `5d980e3e`, my merge of `c73a4fde` and `d02f46f6`; neither parent was inspected when it started.
- For the join, from the pipeline author: `PROOF-530` and `PROOF-711` rely on `Options::validate`, which under `RUN-134` now accepts partitions of four; the early refusal stayed in `card-year run`, and the text should say so. `LIMIT-001` is `[x]` on the run constants alone. `RUN-210`, `225`, `226` stay `[ ]` until a version 5 manifest exists. The harness still plans partitions of three only.
- From the oracle author, for a decision after its inspection: `PROOF-206`, `597`, `1065`, `1205`, `1206` may hold at the oracle now; left `[ ]`.
- `cargo fmt --check` and `cargo clippy` are not legs of the gate in `AGENTS.md`; two lanes reported that the base fails them. My briefs wrongly asked for them. Nothing reformatted.
