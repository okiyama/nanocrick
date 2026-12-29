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
