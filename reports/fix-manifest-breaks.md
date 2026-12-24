## B-083 A digit changed in the manifest before the first run gave the run another digest, and every check passed

- Class: card year
- Status: fixed
- Claim: none of R1 to R14; the promise that a digest names a stream, and the tie of a run to its manifest
- Found by: red team rt03-flips, by hand, with every single-bit flip of one manifest; reproduced as R21 of `redteam-verify.sh`
- Reproduce: `card-year generate --fixture short --dir D; sed -i 's/^clearings_beyond_range = 60$/clearings_beyond_range = 61/' D/ingress.manifest; card-year run --dir D`
- What happened: expected, a refusal. Observed, exit 0 and the digest `ab310008...` instead of `f689d401...` over the
  same `ingress.bin`; `check`, `compare` and `check-stream` passed too. 919 of the 10,536 single-bit flips of the
  manifest did this. After the first commit every flip was refused. `check-stream` and `mutate` refused a damaged
  manifest without a code name.
- Root cause: the run tag is a hash of the manifest, and nothing covered the manifest itself. Lines such as
  `clearings_beyond_range` and `seed` can be compared with nothing else (related: B-037).
- Fix: `abd258e`: the last line of every manifest, `identity`, states the SHA-256 of all bytes before it. The reader compares
  the two before it judges any other line and refuses with 65, `CARD-E-MANIFEST`, in every command (NC-GYM-CARD-WORLD-321
  to 327, 332 to 339, NC-GYM-CARD-ENGINE-RUN-187). The run tag stays the hash of the lines before the last one, so no
  identity, digest or golden changed. A manifest without the line is refused, and its stream has to be generated again
  into another directory.
- Guard: `a_manifest_of_any_kind_and_version_with_any_one_bit_inverted_is_exit_65` in `gym/card-year/tests/world-params.rs`;
  `a_digit_changed_in_the_manifest_before_the_first_run_is_refused_by_every_command_that_reads_the_directory` in
  `gym/card-year/tests/proof-core/manifests.rs`; both seen to fail before the fix, at `e479f4d`.

## B-084 `generate` replaced the stream of a finished run whose manifest was gone

- Class: card year
- Status: fixed
- Claim: none of R1 to R14; "no command replaces a finished stream" (proof design §2.2)
- Found by: red team rt02-rundir, by hand; reproduced as R11 of `redteam-verify.sh`
- Reproduce: `card-year run --fixture short --dir D; rm D/ingress.manifest; card-year generate --dir D --world payments`
- What happened: expected, a refusal, as `run` gives in the same directory. Observed, exit 0 and another `ingress.bin`
  beside the savepoints and outputs of the run, which `run` then refused for good. `mutate --dir D` did the same.
- Root cause: `generate` took a directory without a manifest for one without a run. Only `run` looked for savepoints
  and `epoch` lines (NC-GYM-CARD-PROOF-484).
- Fix: `abd258e`: `generate` and `mutate` refuse with 65, `CARD-E-STREAM-LOST`, a directory without a manifest that holds
  anything `run --fresh` removes, name the entry and change no file but `command.lock`. The target of a mutated fixture
  is judged before its base is written (NC-GYM-CARD-WORLD-328 to 331, 335). `334ea15`: that judgement includes the hash
  of the base, and a manifest that is a directory or a link that leads to no file (dangling, looping, through a file, to
  a directory) counts as none. What `run` itself does beside leftover sinks without savepoint or `epoch` line is not part of this fix.
- Guard: `generate_writes_no_stream_beside_any_result_of_a_run_that_lost_its_manifest`,
  `mutate_writes_no_stream_beside_the_results_of_a_run_and_judges_its_base_first` and
  `a_manifest_that_leads_to_no_file_is_none` in `gym/card-year/tests/proof-core/manifests.rs`; all seen to fail
  before the fix, at `e479f4d`; the last one again, with `the_target_of_a_mutated_fixture_is_judged_before_its_base_is_made`,
  at `aa1ccd3`, before `334ea15`.
