Lines: 237 as written / 0 differ / 0 not found (one guard behind line 132 can be passed, B1). BLOCKING 1, NON-BLOCKING 7, FORK 0. Shown 5 (B1, 1 to 4), suspected or by reading 3 (5 to 7).

Part `world`, commit 84745a5. "As written" means I read the code against each line; where I also ran something it is said below. Probes are in
`~/projects/card-year-run/scratch/code-world/probe/`. `target/` and the generated streams are deleted.

## BLOCKING

**B1. `mutate` hashes the base stream, then opens it again and mutates what it finds the second time.** (shown)
`src/world/mutate.rs:164` (`file_facts`) and `:138` (`read_records`); lines WORLD-132 and WORLD-147.
- Shown with `probe/toctou.c`, an `open64` interposer that renames another seed's stream over the base's `ingress.bin` just before the second open.
  `card-year mutate --from w/tb --dir w/tm --mutation clear_crc_flag:1 --mutation-seed 0000000000000001` exits 0. The new manifest says
  `seed = 4341524459454152`, `base_ingress_sha256 = 261be291…`, `records_total = 1208`. The base with that hash has 1,358 records and this kind
  adds or removes none, so the mutated stream comes from the other file.
- Reach: it needs an outside writer during the call. `generate` never replaces a finished stream, but `mutate` takes no lock on `--from` (PROOF-539).
  I rate it BLOCKING because the brief names "a check made on one thing and acted on another"; downgrade it if outside writers are out of scope.
- Smallest fix: read the base once and compare length and SHA-256 of the bytes in memory. `mutate` holds the whole base anyway.
- Same shape in `edited.rs:48-50`: facts from one open, `File` counts from a second. Suspected there, not run.

## NON-BLOCKING

1. **`check` does not notice a wrong approval split or a wrong `clearings_beyond_range`.** (shown) `check.rs:405-412`, WORLD-129.
   On `short`, `requests_expected_approved - 1` with `requests_expected_declined + 1`, and separately `clearings_beyond_range + 1`, both give
   "well formed", exit 0. The code does what line 129 says, but `world-design.md` §5.4 says "`check` finds a manifest whose counts are wrong".
   `run` compares the approvals with the egress count (seen: `EgressRecords: required 1, found 419`). I found nothing that catches a wrong
   `clearings_beyond_range`. Fix: lines 56, 62, 63 and 103 together give `approved = clearings + clearings_beyond_range` for a well-formed
   manifest; it held in all streams I recounted. Add it to W16, or correct the design sentence.
2. **WORLD-235 (order of refusals) has no test.** (shown) I moved the `slot_count` check before the table checks and `merchants` before `issuers`
   in `params.rs`; all 266 tests of `--lib world::`, `world-params`, `world-gen` and `world-check` still pass. The code itself is right: 8 command
   lines that each break two or more rules were refused for the right one.
3. **WORLD-235, 236 and 237 are cited by no `@spec`, in source or tests.** (shown by grep) 237 is tested all the same: with the directory removal
   taken out, `world-gen` fails. For 236 the `edited` tests cover only failures before the rename; the shared `write_manifest` is tested through `generate`.
4. **No property W1 to W16 constrains when a clearing is stamped, beyond order.** (shown) Of 2,421 random single edits of `short`, 7 passed the
   checker, all a clearing moved by 1 ns. Such a stream breaks lines 60 and 61. Also "well formed": a clearing left out with messages renumbered,
   one purchase's amount changed in all its legs, another `seed` or version in the manifest. Only the hash pins and `generate` itself guard these.
5. **The parents of a directory that `generate` or `mutate` creates are not synced.** (suspected) `files.rs:152`. The operation trace shows a sync of the
   run directory only. After power loss a new run directory could be gone although the command returned 0. No line promises otherwise.
6. **`mutate` is quadratic in the number of applications.** (cost read, not measured at scale) `mutate.rs:214` filters all remaining targets for every
   application. On `slice` 51,046 applications took about 2 s; a like share of `year` would cost roughly 100 times that.
7. **`check.rs:354` still says `FORK:`** for a reading that WORLD-127 now states outright.

## The seven questions

- **(a) Determinism.** `slice` twice, with different working directory, `TZ`, `LANG`/`LC_ALL`, environment and CPU affinity: both files byte-identical,
  and equal to the design's digest. The module has no clock, float, hash map or thread; heap keys are unique; draws and hashes use `u64`, `usize` only indexes.
  `probe/gen.py` is my own generator written from the design (it takes only *which* requests were cleared from the file). Its bytes equal the
  program's for `slice`, `golden`, `short`, `dense`, `year` and 40 random worlds. I found no way for one seed to give two streams.
- **(b) Checker.** It makes its own pass and calls nothing of the generator or the oracle. It shares the `wire` module with the generator (codecs, id plan,
  dates, CRC), so an error there is common to both; the oracle in the loop decodes on its own and would dead-letter. `probe/w.py`: 146 hand-made
  violations covering W1 to W16, each expected to be named with exit 1. All were, but for three: the two of finding 1, and an `mcc` changed to another
  listed one for a merchant, where no other request of that merchant appears to contradict it, so I count it as no violation.
- **(c) Mutations.** 33 kinds, counts 1 and 3: 1,320 streams on `short` (20 seeds) and 330 on `golden` (5 seeds). Every one breaks what "Breaks" names.
  Many break more, which §8.3 allows. Repeats under another `TZ` were identical, and so were all 33 kinds listed in reverse; on `short` that stream has
  the pinned digest. A count beyond the targets exits 64 and names kind and application, for all 33. The base stayed unchanged.
- **(d) Manifest.** About 85 malformed manifests (unknown, repeated, missing and swapped lines; sign, leading zero, range, CRLF, BOM, trailing bytes, tab,
  bad `mutation`/`applied`/`edit` lines): all exit 65. `parse` ends by comparing `to_bytes()` with its input, so an accepted manifest re-serialises to itself.
- **(e) Counts.** Recounted from the bytes for `slice`, `golden`, `short`, `dense`, `year`: all agree. `slice`: 81,955 records, 30,131 requests,
  19,915 clearings, 20,734 expected approvals. The approvals come from the oracle in the loop. The engine's egress was 20,734 for `slice` and 882 for
  `golden`, as expected. If the model were wrong, the stream would clear the wrong requests and still be "well formed"; the end-of-run egress count
  would show it when the engine disagrees, and nothing here would when both are wrong alike.
- **(f) Bounds.** 33 extreme command lines: exit 0, 64 or 70, never a panic. `slot_count` is computed in 64 bits. The largest accepted plans
  (1,073,741,823 accounts with N = 1; 65,000 with N = 65,535) ended with 70, "cannot be allocated", under my 6 GB limit: line 207 as written, but
  whether such parameters work depends on the host. N = 143 and 30,225, named as smallest sufficient, do suffice.
  Debug build: 379 damaged streams through `check-stream` and `mutate`, no panic.
- **(g) Durability.** Traced: write tmp, fsync, rename, fsync directory, then the same for the manifest. I failed each of the 13 operations in turn: always 74,
  never a manifest or temporary file left. A second `generate` writes no stream file; tampered or missing stream 65, junk manifest 65, another stream 64;
  leftovers without a manifest are replaced.

## Where I looked hardest, and what I did not check

Hardest: the bytes of the stream (independent generator), the checker's holes, `mutate`'s index on damaged bases, the order of file operations.
Not checked: the oracle's rules; a real power loss; the positions `check` reports, beyond reading the code and looking over the probe output;
each kind's exact edit and draws, beyond reading and the pinned digest; `world-mutate` under the mutant of finding 2; the source scan's own strength.
All unmodified world tests passed in a debug build (143 in the library, 53 + 18 + 52 + 2 in the four files; 1 ignored helper).
