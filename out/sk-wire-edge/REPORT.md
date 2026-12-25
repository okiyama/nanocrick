# sk-wire-edge

Branch `claude/sk-wire-edge`, commit 453bcc7, one file: `docs/intent/gym/card-year/decisions/wire-edge.md`. Nothing built, nothing pushed.

## Recommendation

A documented field mapping now (no rules version, no code). A converter between files for ATICA-shaped messages after areas 9 and 10, then ISO 8583 through the same middle form, tested against moov-io/iso8583. No listener.

## The three questions that matter most

1. Is a documented mapping enough for now, with the first converter waiting for card numbers and acquirers?
2. When code comes, which goes first: ATICA (the published source) or ISO 8583 (what engineers recognise)?
3. Is a live listener part of the showpiece, given that it ends "a run is a function of one finished file"?

## Verified

- Wire records against `rules-design.md` 3 and 4; egress holds approvals only.
- `moov-io/iso8583` a94a3c2, `specs/spec87ascii.go`, read. It packs and unpacks a 0100 here (113 bytes, Go 1.27.5): `evidence/moov-pack.go.txt`, run in `scratch/sk-wire-edge/gotry`. Its 1987 table has fields 0 to 64 and 90 only.
- ATICA element names in `rust_iso20022` 0.1.6 (generated code; states the SHA-256 of its source schemas).

## Not verified

- ISO schemas and the definition report: curl got HTTP 403 from iso20022.org, the fetch tool returned unreadable binary. So element meaning, cardinality and response code values are unknown.
- The function code ADVC (an advice expecting a response) comes from a republished code list (npm package @taprsvp/iso20022_external_codes 1.0.1, via jsdelivr). It bears on the open advice question in `atica-messages.md` and on the stand-in draft.
- None of the Rust crates was compiled.

## Decisions taken, and notes

- Not opened: the network-named field tables inside `iso8583-codec-rs` (`visa_base1.json`, `mastercard_mip.json`) and the PDFs in moov's `docs/`; their origin is unclear. The draft rules that crate out.
- The converter is placed outside the run, and reads only the card year's own identifiers at first: matching foreign messages to slots needs a stateful dictionary.
- Placed as area 11 of the landing order.

Breaks found: none.
