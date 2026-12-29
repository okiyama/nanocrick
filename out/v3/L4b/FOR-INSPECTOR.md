# L4b, for the inspector

Claims to check, each with where to look. Paths are under `gym/card-year/`.

1. **The stated values come from the text.** `src/proof/compare/payments/stated.rs` has no `use` and no path outside
   itself. `the_module_of_the_stated_values_names_nothing…` scans it. Pick any ten rows of rules §10.3 and §10.4 and look
   them up there. Look at `due_day` of F2 S2 to S8 and F19 S2 and S3: worked out from §6.4, not written out in the text.
2. **The barrier of a value.** `stated.rs` puts a value stated after a TICK at the first 00:00 at or after it, unless a
   later record has changed it by then. T8's `payments_window` 1,000 is the one non-zero window at a barrier.
3. **Each program by itself.** `value_failures` gets the outputs of one program. Tests: `tests/worked.rs`, which change
   every value by one up and down, for each program.
4. **The oracle suite counts its streams** (28 and 15) when it runs whole, and not for `--case`.
5. **Runs of version 3 go without `--check-invariants`** (`CHECKED_UP_TO` in `payments.rs`) because the checker on this
   branch does not follow version 3. Joining the lanes means raising it to 3; that is 1073 and 1183.
6. **The floors are read from the stream alone** (1186): `is_accepted` in `tests/proof-matrix/fees.rs` is a reading of the
   rules of its own, and the test compares it with the oracle's verdict on every PAYMENT of the stream.
7. **`fees` and `hostile-fees` are compared at every scale** (1083). The line stays `[ ]` as the joined row says; the
   comparison and its tests are there.
8. **`hostile-fees` is made under mutation seed 3** (PROOF-1085, `proof-design.md` §3), so that the floor of PROOF-1186 holds
   in both halves. The floor's text and its test are as they were; only the seed and an `#[ignore]` went. Check: seed 1 put
   back into `fees_over` turns the test of the second half red (`seed1.log`). `payments` and every version 1 and 2 fixture keep
   seed 1.
9. **`Model::new` and its lines (206, 597, 1065 to 1067)** were met before this lane; it added the citation of 206 and tried a
   plant for each. No byte of `oracle/src` differs from the base.
10. **The stop of 1184.** The table at epoch 11 is the image the stopping life left; those of 12 to 61 are kept by the second
    run. The check that the second run began at epoch 11, and did not start over, reads `epochs.tsv`.

Where I would dig:

- `differing_field` in `compare.rs`: the first field that holds the byte **and** differs in value. For slots that differ only
  in a reserved bit inside a field's bytes it would say `reserved`; no layout has such a bit today.
- `versions_2_and_3` lets the pipeline differ in the run tag and the oracle in nothing.
- `streams_ran` counts a stream only when both programs ran to the end, so a case that errors also fails the count.
