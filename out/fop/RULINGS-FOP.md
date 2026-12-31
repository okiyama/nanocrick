# The front of the path (how a card was presented): what is settled

Source of the rulings: `out/rulings/RULINGS-LIST.md` items 4.1 (F1 to F6) and 5, accepted by Julian on 28 December 2026; on 30 December he asked for every later version to be designed at once, on the coordinator's recommendations (`out/vfinal/PLAN.md`). "Working" marks a reading by the coordinator that Julian has not seen.

## Ruled

- The area is built after stand-in and before disputes. Taken with these conditions: **the refusal test under stand-in is in the first slice** (as drafted, a forged request on a late issuer would be approved, because only `card.issuer` refuses it and under stand-in the network decides without reading the verdict); `secondary_value` goes into the keyed message now, so that tokens need no second layout; the key is a named constant and not a run parameter; the acquirers are split off, with both documents saying so.
- F1 an outcome model with evidence: the generator plays outcomes and attaches a keyed value that `card.edge` recomputes; no card commands or authentication messages. F2 the hot path checks a house-made keyed hash, labelled as neither EMV nor secure, its cost measured. F3 a request without proof may be approved on credit alone, recorded as "claimed". F4 it moves ahead of disputes and tokens. F5 a failed online authentication sends no request and is counted in the manifest. F6 it takes payload `20..32` and APPROVAL byte `1`.
- The order of the decline tests (4.1): route, credential, open account, presentation, request limit, credential control, funds.
- Numbers (5): one response code, **8**; one rules version; no record kind, slot or AUTH byte.

## Working (coordinator's readings)

- The rules version is **10** (after merchant refunds, 9; disputes then take 11 and tokens 12). Numbers go by landing order; if the order changes, only the number does.
- The text is written now on `cc/v6-text` at `11759274` (version 6's text, under inspection), because the stand-in rule is what its first slice needs. Versions 7, 8 and 9 reach it later by merges; it writes "10 or higher" and bounds old lines only where it changes them.
- The acquirers are an area of their own, planned with limits by entry method and a card counter as a later version (`out/vfinal/PLAN.md`, 17). This text says what that version will need and writes none of it.
- The source is the decision draft `decisions/front-of-path.md` on `origin/claude/sk-front-of-path` (`463002be`); no rules text exists. The text author writes design, requirement lines, examples and models from the draft and the rulings.
- The costs the ruling names are stated in the design: two HMACs per authorization in the pipeline, a change to `NC-GYM-CARD-ENGINE-OPS-003` (`card.edge` declares no scratch), a hand-written SHA-256 in the dependency-free oracle. The keyed value does not cover `mcc`, issuer or timestamp; the design says what a forger can therefore change.

## After the fix round and its second look (30 December, 21:10; MERGE at `cc/fop-text` `6f4a22e4`)

Coordinator's working reading, which Julian has not seen: **a leg that fails the keyed check is a dead letter, in time or late.** The first operator rejects it before any account state is touched; it makes no log entry, moves no request number and uses none of the request limit; the response code the issuer used for it is free again. This replaces the decline order above wherever that order had such a request refused with a code and logged; the old reading is the other side of the text's fork 1. The inspector confirmed from the code that operator 0 can reject before any slot access, with no engine change.

The price: a genuine card whose value is faulty gets no answer at all. What stays open without a key: a typed or swiped request with a high request number kills all lower numbers (sixteen typed requests block the account until the next settlement step; one with a number far ahead leaves every lower one unapproved). The entry-limits text (version 20) is asked whether it can close that.
