# Inspection of `cc/wire-edge` `9a9a3948` on `c73a4fde`

## Verdict: FIX

Five blocking findings, each an edit of a sentence or a few cells. The structure, the element names and the round-trip design stand.
"Mapping" is `docs/intent/gym/card-year/rules/wire-edge-mapping.md`. "Manual" is `/home/julian/Projects/mc-tpr-2026-06-09.txt`, with its line numbers.

## Blocking

**B1. Mapping line 110 (`primary_value` of `CLEARING`): "The issuer posts what is billed to the cardholder, DE 6 (M)".** The manual does not say this. DE 6 occurs four times (manual 2746, 5953, 8263, 8330): once as the amount by which a *hold is released* for a clearing marked 1403, three times as the amount of a partial approval. No passage says what the issuer posts. Say what 2745-2747 says, or drop the mark M.

**B2. Mapping lines 108 and 112, and 279-285, 327-328: grade P for DE 11, DE 37 and DE 62 in a 1240.** P is a table of the 1987 edition (`specs/spec87ascii.go`). By the mapping's own §2 (line 36) a 1240 is of the 1993 edition, and elements change meaning between the two; DE 25 and DE 26 are its examples. The manual never mentions DE 11 or DE 37, and no source read places DE 62 in a 1240. Line 109 says this honestly for DE 7 alone, so a reader takes the others as supported. HR-W1 and HR-W2 rest on all three. Say in the rows and in §9.3 that no source read has these elements in a 1240.

**B3. Mapping §9.1 (lines 237-245) leaves out `issuer`.** The section says it lists what no message carries. By §4.1 and §4.4 `issuer` has no ISO 8583 element, yet §9.1 neither lists it nor says how a reader gets it. Concrete stream: `A = 2`, `I = 4`, a request of account 0 with `issuer = 2` (right would be 1). It satisfies every property of `rules-design.md` §9, the section that the mapping cites. A reader can only compute `1 + (a mod I)`, so it writes 1: the bytes differ and the request is no longer declined with code 4 (`inspect/roundtrip.py`, last line `False`). For the generator's streams the round trip holds, because `world-design.md` §7, W11, fixes the issuer. Needed: a row for `issuer` ("computed; right only for streams with W11"), and the well-formedness that is meant. A consequence to state: in ISO 8583 no message can lead to `DECLINED_NO_ROUTE`, although §4.3 gives it the value 92.

**B4. Mapping §10, lines 294 and 299-300, treats record kinds that do not exist as existing.** `ADVICE` and `REVERSAL` are named in code type, and line 300 says "The card year's record holds the total reversed so far", with a formula built on it. Nothing in the tree says so: `rules-design.md` §12 line 1095 has "a record kind … given when the area lands", and `decisions/approval-life.md` line 17 says that no other document specifies reversal. Put it as a question to the area, without the names and the present tense.

**B5. `card-year-design.md` line 166: an existing rule has changed its reference.** "A figure from a source of the last two grades may be mentioned only with the word 'reported' … and is never the basis of a behaviour" meant *Reported* and *Read as a summary*, the last two of three. Three grades now follow it in the same paragraph, so the last two are *Names from a generated copy* and *Secondary*. The closing example (the settlement period) is cut off from its rule as well. Name the two grades, or put the new ones before the sentence.

## Non-blocking

1. **Line 88, "so the same values are written there, unread".** The generated type `Iso8583ResponseCode` has no length and no value list, and nothing read says which edition it follows. The word "so" claims more than G gives. "Assumed to be" would do.
2. **M marks carry no rule number.** The registry grade says "the passages named were read", but none is named. A specialist cannot find the place. Rule numbers would do (2.10.1.1, 2.11, 2.13.2, 4.5.5, 6.1, Transaction Date).
3. **Lines 117 and 64.** The manual's matching instruction (manual 2725) is for clearings with 1403 or 1404. The mapping gives it as the general way.
4. **Line 119** has "exactly 15 in cain.003". That is also so in cain.027 and cain.028, which §10 uses.
5. **`card-year-design.md` line 189** still says for tiers 0 to 2 "no document retrieved, SHA-256 not obtained", while the manual's text was read. The hash of the text file is in the report only.
6. **Line 265, a changed message.** `manifest_for_edited` refuses a base of kind `edited` (`world-design.md` §8.4), so a second edit has no manifest. The label itself is valid: 64 hexadecimal characters.
7. **Decision line 17** lists "response" among what a request and its clearing carry; it is the answer's. The decision's table of cases asks for a change of "each mapped field", which cannot include `issuer` in ISO 8583 (B3).
8. **House form.** The four other decision pages end with *Selection*; this one adds a section on a future attack. It reads well and is current intent. The mapping has no *Decisions & Alternatives* section; §11 has the alternatives.

## The seven forks

The document says plainly in §4.3 that the DE 39 values are names read in lists made for other purposes. §11 does not repeat it. All seven recommendations are defensible as house rules.

| Fork | Stated fairly? | Where a specialist would object |
|---|---|---|
| 14 for not open | In part | The manual, read for this, bars any further attempt after 14 (2518-2522, 5968) and ties it to a card number that is invalid (8002). An account that opens tomorrow would be approved then. The mapping should say so. 72 is no easy way out: the global table has it as unrecoverable |
| 92 for the wrong issuer | Yes | An issuer that receives a foreign account would say 14; 92 is what a network or acquirer says. In the card year the issuer's operator does the routing test |
| 65 for the request limit | Yes | Declined requests count too. In favour, and not mentioned: the manual has 65 as a value after which a retry is allowed (2513), which suits a limit that resets |
| No answer for `UNLOGGED` | Yes | In a real network silence leads to stand-in or to 91 for the merchant. Area 4 will reopen it |
| Approval named by slot number | Yes | DE 37 is assigned by the acquirer, and B2 |
| Companion file | Yes | None expected |
| 1240 | Yes | None expected; the manual supports the split |

## 1. Completeness

`inspect/complete.py` takes the fields from `WireRecord` and the design documents. All 6 kinds, 3 control records, 13 envelope fields, all payload fields, codes 0 to 5 and 15 (6 to 14 as reserved) and dead-letter reasons 1 to 11 have a row. `payload` has no row of its own and `PAYMENT` none for `domain_id`; the first is covered by the kind tables, the second by the general row of §3. Not misses. Names without a counterpart in the tree: `ADVICE`, `REVERSAL` (B4).

## 2. Weaknesses named by the ruling

| Weakness | State |
|---|---|
| Names from a generated copy | Graded in every row; the eight hashes match the headers of the package's files |
| Past 999,999 messages | Answered. Numbers 999,999, 1,000,000, 1,000,007 and 2^64 − 1, and 29 February with nanoseconds, survive the ISO 8583 form as written. Open and named: the precision of the ATICA time |
| Run parameters | Answered: the manifest as header |
| Side file | Answered: §9.2, with content. TICK, CHECKPOINT and END_OF_STREAM follow from W5 to W7 |
| Fields with no home | Provisional fields answered. `issuer` in ISO 8583 not (B3) |

## 3. Tests that read the edited files

None, by search of `gym/card-year` (tests, `src`, oracle, third model). The documents read are `world-specs.md` (`tests/proof-core/versions.rs:606`), `proof-design.md` (`tests/proof-errors.rs:164`) and the two examples files. All are unchanged. `evidence.rs:425` walks the tree but reads `.rs` files only. No test was run.

The edits of `rules-design.md` change no rule. The sentence at line 1155 is weaker than before and true.

## Rows checked

"Yes" is source says it, "no" is source says otherwise, "silent" is source is silent. P and G were opened in my own downloads: `moov-io/iso8583` at `a94a3c21…`, and `rust_iso20022` 0.1.6 with the SHA-256 and commit the author gives.

| # | Row | Source | Result |
|---|---|---|---|
| 1 | Message type digits, 0 = 1987, 1 = 1993 | P `mti.md` | yes |
| 2 | Request 0100, cain.001 root `AuthstnInitn` | M, P, G | yes |
| 3 | DE 11, 6 digits | P | yes |
| 4 | `Hdr/XchgId`, 35 | G | yes |
| 5 | DE 7, 10 characters | P | yes |
| 6 | DE 4, 12 digits; `TxAmts/Amt`, implied currency | M, P, G | yes |
| 7 | DE 2, up to 19; `Card/PAN` 19; `AcctFr/Id` 70 | M, P, G | yes |
| 8 | DE 37, 12 characters | P | yes |
| 9 | `TxId/LifeCyclId`: up to 36 in 001, 002, 004, 005, 006; exactly 15 in 003 and in the original's data | G | yes |
| 10 | DE 42, 15; `Accptr/Id`, 35 | M, P, G | yes |
| 11 | DE 18 in a 0100 | M 10426, 11968 | yes |
| 12 | DE 26 in a 1240 | M 10455, 11968 | yes |
| 13 | `Issr/Id`, 11 digits | G | yes |
| 14 | Answer 0110, cain.002 root `AuthstnRspn`; `OrgnlDataElmts` | M, P, G | yes |
| 15 | DE 38 and `PrcgRslt/ApprvlCd`, 6 | M, P, G | yes |
| 16 | 00 and 51, names | M 3144, 3150 | yes |
| 17 | 14, 72, 46, names | M 7950-7970 | yes |
| 18 | 92 and 15, names | M 7928-7955 | yes |
| 19 | 65 and 61, names | M 2513 | yes |
| 20 | 91 and 96, names | M table 23 | yes |
| 21 | `RspnCd` takes the same values | G | silent |
| 22 | First presentment 1240; root `FinInitn` | M, G | yes |
| 23 | DE 11 in a 1240 | M, P | silent (B2) |
| 24 | DE 7 in a 1240 | M, P | silent, and the row says so |
| 25 | DE 12 is the date goods change hands or are shipped | M 14999 | yes |
| 26 | The issuer posts DE 6 | M | silent (B1) |
| 27 | DE 37 in a 1240 | M, P | silent (B2) |
| 28 | Match by DE 63 subfield 2, DE 15, DE 105 subelement 001 | M 2725-2734 | yes, for 1403 and 1404 |
| 29 | 1403 and 1404 in DE 25, partial amounts | M 2700-2705 | yes |
| 30 | Payment Transaction 28, refund 20, purchase 00 | M 11964, 3066, 1963 | yes |
| 31 | File actions 03xx, reconciliation 05xx | P | yes |
| 32 | cain.023 `CardManagementInitiation`, V04 | G | yes |
| 33 | `Rcncltn/Dt`, `Rcncltn/ChckptRef` | G | yes |
| 34 | 30, format error; `ErrDtl` in a response | M, G | yes |
| 35 | `ERNO`, `ADVC` ("requires a response"), `REQU` | L | yes |
| 36 | Hold released after a period, no message named | M 2582 | yes |
| 37 | DE 61 subfield 7; DE 48 subelement 61 subfield 5 | M 2421-2423 | yes |
| 38 | Partial approval 10 with DE 6 | M 5953 | yes |
| 39 | DE 48 subelement 84; DE 104 cryptogram | M 5997, 2625 | yes |
| 40 | DE 28, DE 54 | M, P | yes |
| 41 | DE 64; `SctyTrlr` holds a MAC | P, G | yes |
| 42 | DE 62, reserved (private), room for 33 | P (1987) | yes; in a 1240 silent (B2) |
| 43 | DE 95 remaining amount, zero or absent for the whole; DE 90; DE 48 subelement 63 | M 2775-2781 | yes |
| 44 | 32, 06, 17 for reversals | M 2824-2835 | yes |
| 45 | `PresntmntSeqNb`, `PresntmntSeqCnt`, two digits | G | yes |
| 46 | 51 not valid for a refund; link recommended | M 3146-3150, 3125 | yes |
| 47 | Chargeback 1442; cain.027; `DsptData` in cain.003 | M 16339, G | yes |

47 rows: 41 yes, 0 contradicted, 6 silent (21, 23, 24, 26, 27, and 42 in part). Beyond these, every ATICA path of the mapping was found by `inspect/atica.py` in the message it is named for.

## Not checked

- The published ISO 20022 schemas and the text of ISO 8583; I did not try the publisher's site, so the author's two refusals stand on his word.
- The manual's PDF, and whether the text file is a faithful extraction. That the author read files "whole".
- Whether DE 11, DE 37 and DE 62 exist in a real 1240. Only that no source read here says so.
- The specialist's objections above are my judgement, beyond what the cited lines say.
- No Rust was built or run.
