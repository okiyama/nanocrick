# wire-edge: the card year's records beside ISO 8583 and ATICA

Branch `cc/wire-edge`, commit `9a9a3948` on `c73a4fde`. Documents only; not pushed.

## Written

- `docs/intent/gym/card-year/rules/wire-edge-mapping.md` (new): tables per record kind of versions 1 to 5, the answer, response codes, control records, dead letters; missing fields; companion file and message number; rows owed; house rules HR-W1 to HR-W8; non-claims.
- `docs/intent/gym/card-year/decisions/wire-edge.md` (new): the decision, current intent only.
- `rules-design.md` §3.2, §13, §17: three pointers and one grade. The sentence that no ISO 20022 path is "used or claimed" now says that no rule uses one.
- `card-year-design.md` §6, §8: one paragraph; three grades (read in part, generated copy, secondary); registry rows for ATICA, `moov-io/iso8583` and the function codes; the Mastercard row extended. **Merge point:** the lanes of versions 6 and 7 may edit that same Mastercard row.

## Sources

| Source | How read | Grade |
|---|---|---|
| Manual text `/home/julian/Projects/mc-tpr-2026-06-09.txt`, sha256 `2ee30b7d18da09651e96b8057e3d350ebccf29fc6d33fece00d1dcc165ea370f` | Searched whole for data elements and message types; read rules 2.2.2, 2.3, 2.8 to 2.11.2, 2.13 and the response code tables in part. The PDF itself was not opened, so its hash was not checked | M, read in part |
| `moov-io/iso8583` `a94a3c21` | `specs/spec87ascii.go`, `docs/mti.md`, `docs/data-elements.md` whole. The two PDFs in its `docs/` were not opened: origin unclear | P, secondary |
| iso20022.org | Two scripted requests, both HTTP 403. The first sent the client name `Mozilla/5.0 (compatible; doc-fetch)`, the second curl's own. Stopped there | not opened |
| `rust_iso20022` 0.1.6 (crate sha256 `6927fb6e90fb4e6758d302ff5898fd3708e7d8fc63ed3bcae35a499516f36afb`, commit `760787ff` as its package states) | Types parsed by script, not compiled | G, generated copy |
| `@taprsvp/iso20022_external_codes` 1.0.1 | The message function file only | L, republished |

The Rust package says that its schema inputs stay in its repository. That may be a second copy of the schemas; not looked for, because the publisher had refused.

## Found on the way

- **`LifeCyclId` is exactly 15 characters in cain.003 and up to 36 in the others** (generated copy). The earlier draft counted on 36. HR-W1 uses 15.
- **The merchant category is DE 18 in a 0100 and DE 26 in a 1240**, and DE 25 changes its meaning too.
- **A reader could cheat**: the manifest in the companion file holds the seed, so a "reader" could regenerate the stream. Named in the decision's attack section.
- The engine's record codec (`gym/card-year/src/wire/`) has versions 1 to 4 on this base. `LIMIT_SET` is checked against the design documents; the oracle has it.

## The draft's weaknesses

| Weakness | Now |
|---|---|
| Names rest on a generated copy | Still so; graded in every row; eight schema hashes given |
| Round trip past 999,999 messages | Settled: the whole number travels, with year and nanoseconds in ISO 8583's private DE 62 |
| Where run parameters come from; what the side file looks like | Settled on paper: a companion file, the stream's manifest as header, one line per opening, payment and limit |
| Provisional fields | Need no carrier: they stand on no record and are rebuilt from the first record |
| Open | How finely ATICA states time and how it writes cents; which elements are mandatory; which function code a presentment has; which ATICA element holds what remains after a partial reversal |

## Forks for Julian and the payments specialist

All are written into the documents with the recommended reading. Until a converter exists each costs an edit of the mapping to reverse; after that, the converter and its files too, never a digest.

1. **Request for an account not opened yet: 14 (invalid card number) or 72 (account not yet activated)?** Recommended 14: the issuer knows nothing of the account before it is opened.
2. **Message sent to an issuer that does not hold the account: 92 (unable to route) or 15 (invalid issuer)?** Recommended 92: the issuer named exists, it is the wrong one.
3. **More requests in a cycle than the account's limit: 65 (exceeds withdrawal count limit), 61 or 05?** Recommended 65: the only value read that speaks of a count, though of withdrawals.
4. **A request nobody decided (`UNLOGGED`: more than 16 for an account in one settlement window): no answer, or 91/96 (system fault)?** Recommended no answer: none was given.
5. **How a message names its approval: the slot number, or account and request number?** Recommended the slot number: the same rule fits the 12 characters of DE 37 and the 15 of cain.003.
6. **Openings, bill payments and limits: a file of our own, or the nearest card message?** Recommended our own: the nearest messages mean something else.
7. **Clearing as 1240 (authorize first, clear later) or 0220 (one system for both)?** Recommended 1240: the card year holds first and posts later.

Values 1 to 4 rest on the *names* of codes in tables the manual prints for other purposes, not on definitions.

## Files to fetch by hand, if it is little work

From https://www.iso20022.org/iso-20022-message-definitions, in a browser, kept outside every repository:

1. Schemas `cain.001.001.05` to `cain.006.001.05` (`.xsd`). The first three matter most.
2. Schemas `cain.027.001.04` and `cain.028.001.04` (chargebacks, for the disputes area).
3. The message definition report of the ATICA set: meanings, mandatory elements, minor units, response codes.
4. The external code sets file, for `ExternalMessageFunction1Code`.

`sha256sum` on 1 and 2 against §11 of the mapping confirms the element names at once.

## Checked by script (`check.py`, `tree.py` in this folder)

- From the design text it takes the 6 record kinds, the envelope and payload fields and the 6 response codes, and asks for a row for each in the section of its kind; also for TICK, CHECKPOINT and END_OF_STREAM. None missing. Kinds named in `record.rs` are compared as well.
- With rows removed from a copy, it reported each one.
- Every DE number exists in the source its grade names; every slashed ATICA path exists in the generated types; all eight schema hashes are those the package states.
- It does not check that a meaning is right. That was reading.

## Not verified

- No test was run. By a search of the sources, the tests that open the documents directory read only `world-specs.md` and `proof-design.md`, which are unchanged; none walks the directory. The third model reads the two examples files, also unchanged.
- No message was built, parsed or validated; no crate was compiled.
- No second reader has inspected the two new documents.

Breaks found: none; no number taken in `BREAKS.md`.
