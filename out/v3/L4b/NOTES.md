# L4b, notes

Branch `cc/v3-compare` from `52b06114`. `cc/v3-check` stood at `52b06114` too when I began (no commit of L4a).

## Where things are

- `src/proof/compare/payments/stated.rs`: the transcription of rules §10.3, §10.4 and proof §9.4 (wide cases). By hand,
  no script. No `use`, no path outside itself.
- `src/proof/compare/payments/worked.rs`: streams from it, check of the values.
- `src/proof/compare/payments/tests/worked.rs`: second list of streams; the tables of both texts are read from the
  documents by the test and compared cell by cell with `stated.rs`; the sentences are entered a second time.
- `tests/proof-matrix/fees.rs`: fixtures and floors.

## Red logs

- `red-1-lib.log`: 21 red against stubs that find nothing and an attack without the new cases. One count in a test of
  mine was wrong (48 rows for the first table of §10.4; the text has 51), corrected from the text.
- `red-2-*.log`: naming (1177), fixtures, floors, program-level tests.

## Decided on the way

- A barrier's epoch is its day of the range plus one also where CHECKPOINTs are left out (F12, F13, F17, F18), so ids
  have gaps there. The rules ask only for rising ids.
- Streams of version 3 run without `--check-invariants` until the checker follows version 3: `CHECKED_UP_TO` in
  `payments.rs`. 1073 and 1183 stay `[ ]`.

## Check of the transcription by hand

After transcribing I read `stated.rs` once more beside the rules text, value by value: all prose and both kinds of table
of §10.3 (F0 to F22, dates, "The end of each run"), the three tables of §10.4 and the table of the wide cases in proof
§9.4. That is over 400 single values, more than the 30 asked for. No difference. `due_day` of the later statements
(F19 S2 21,572 and S3 21,603; F2 S2 to S8) are not written out in the text; I worked them out from "`cut_day` is
`closing_day + 1`, and `due_day` is that of §6.4".

## Two target directories

The red tests were built into `target/debug` and run from there as built; the code was built into `target/impl`, so that
sources could go on while the lock was held by other lanes.
