# Tokens and virtual card numbers: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled (28 December 2026, `out/rulings/RULINGS-LIST.md` 4.2 and item 5; register D-163 to D-167)

- The provisional draft was **sent back**: rule it after the front of the path, on which its channel, domain test and cryptogram hang. Its answers T1 to T5 are accepted.
- T1: checking a number against the account the stream names is enough, said plainly; nothing may say the pipeline swaps a token. T2: two tokens and one virtual card per account, accepting that AUTH is then full; earlier versions' masks stay, only this version's widen. T3: when the issuer is late, the network declines a virtual card. T4: what a virtual card approved is gone for good in this version. T5: the front of the path first; its entry method replaces the channel byte.
- For the front of the path (4.1): `secondary_value` goes into the keyed message there, so that tokens need no second layout (`out/fop/RULINGS-FOP.md`).
- 30 December: every set-aside item is to be covered by the final version (`out/vfinal/PLAN.md`). Real cryptography is only a proposed line for the never list (`out/vfinal/NEVER.md`).
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The text is written now on `cc/fop-text` at `8834ce61` (versions 1 to 5, the text of version 6 before its fix round, and the text of version 10, the front of the path, just finished and under inspection). Versions 7 to 9 and 11 are not under it; they reach it later by merges.
- The source is the decision draft `decisions/tokens-and-virtual-cards.md` on `origin/claude/sk-tokens-vcn` at `d3dcc9c5`. It is a draft, not a rules text, and **no independent review has read it**. It stands on the front of the path's text (version 10).
- 5 questions, answered by T1 to T5; none is marked "specialist first". The token framework was not opened: every number rule is a house rule.
- Two token words and one virtual card in AUTH `48..64`; a 16-digit number that contains its account, with a check digit. Kinds: device wallet, merchant's file, online checkout; card: reusable or single use, each also at one merchant.
- The network checks a token (and refuses a bad one before stand-in's timer); the issuer checks and spends the virtual card; settlement ends what is past its last good month. Issue and end only move forward.
- A virtual card is used up at the decision, only by an approval; its amount left only falls, and a single-use card ends.
- The entry modes of version 10 take the channel's place (payload `32` stays free). From the triage (item 229): a keyed value for the token, as version 10 checks one for the chip.
- **Not closed, stated.** No credential is replaced or suspended; numbers hide nothing; a clearing carries no number, so two tokens cannot be cleared against each other; an expired one stays usable until the next settlement step when one is missed (235); run settings needing a ninth account digit are refused (236). A test, not the engine, holds the widened masks to AUTH.
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 12; record kind 12 `CREDENTIAL`; response codes 9 and 10; AUTH `48..64`; envelope `secondary_value`; payload `38..64` held for tokens and later; invariants VT. No slot kind: the slot count stays.
- **Later areas, stated as needs and not written:** an account that changes (suspend and resume a token or virtual card); entry limits (the amount left becomes signed and comes back; it takes the last bit of APPROVAL byte `1`); card numbers (the account digits are drawn and found by a list).

## Decided by the coordinator at launch (30 December; Julian has not seen these)

The pages left four points open with no recommendation. Each is taken as below and stated in the text as a fork with the other reading.

- **Ending and reissuing a card's own number: not in this version.** `CREDENTIAL` touches only the two tokens and the virtual card. A card's own number is the subject of a later area (card numbers resolved in front of the engine), and that draft says a number is never replaced: stated here as a need and as left out.
- **A record without a number is a request by the card itself**, under the account the stream names, as in versions 1 to 11. So every earlier stream stays well formed, and a stream with no credential gives the same results at versions 10 and 12 wherever the text says so. The other reading (every authorization must carry a number) would make every earlier stream malformed.
- **A `CREDENTIAL` for an account that is not open has no effect and is counted**, by the rule versions 1 to 5 already have for a record that names an account that is not open (the text finds that rule on its base and cites it; it invents no second one). Where its data sits in the record's payload is the author's to lay out: a new record kind has a payload of its own.
- **A virtual card declined by the network for a late issuer (T3) takes stand-in's own refusal code**, the one version 6 gives a request the network refuses in the issuer's place; no new code. Response codes are nearly used up (`out/vfinal/ALLOCATION.md`), and the cause can be told only from the data stream (corrected on 30 December after the text: an earlier wording here said it can be read from the approval's place and the stand-in mark; it cannot, since the approval keeps no number. Case from the text: 20 on a good virtual card and 200.01 on the card itself both get code 7). The text names the code and says what an observer cannot tell apart because of it.

## Corrected after the text (30 December, 17:35)

- The third point above rested on a rule that does not exist. The text's author found that the tree has no rule by which a record for an account that is not open "has no effect and is counted": `LIMIT_SET` and payments take effect there, and the network cannot read whether an account is open. **A `CREDENTIAL` for an account that is not open therefore takes effect**, as those records do (the text's fork 1). The coordinator takes the author's reading: one rule for all such records, and nothing built moves. The other reading (no effect) would need a new rule and a reader of the open mark at the network.
