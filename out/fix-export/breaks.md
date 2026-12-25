# Break entries of lane fix-export, for `gym/card-year/BREAKS.md`

The entries B-075, B-076, B-082 (second half), B-085 and B-089 stand as written in `run-notes/reports/fix-export-breaks.md`. One way that B-076 left open was found afterwards. Add to B-076:

- Left open by the second fix: a link *inside* a directory of the run. NC-GYM-CARD-PROOF-573 and 1009 now name it.
- Reproduce (`d` is a finished run with kept images, `card-year run --fixture short --dir d --keep-images all`):
  `mkdir archive; mv d/images/epoch-1.img archive/; ln -s ../../archive/epoch-1.img d/images/epoch-1.img; card-year export d --out archive/epoch-1.img`
- What happened: expected, a refusal (64). Observed, exit 0, and the only copy of the image of epoch 1 is replaced by the last state.
- Root cause: only the names at the top of a run directory were followed when they were links.
- Fix: links at any depth inside `images/`, `base/`, `compare.tmp/` and the kill directories are followed; links are not walked into.
- Guard: `gym/card-year/tests/proof-core/files.rs`: `a_link_inside_a_directory_of_a_run_directory_protects_what_it_leads_to`

No new number is asked for (no `B-NEW`).

Add to B-076, second pass:

- Left open by the fix above: a link in a directory that is itself reached through a link (`d/images -> ../archive/images`, `archive/images/epoch-1.img -> ../../cold/epoch-1.img`, `card-year export d --out cold/epoch-1.img`), an `images/` that cannot be listed (mode 0311, not as root), and a link on the way of another (`--out hop`). Observed each time: exit 0; in the first two the only copy is replaced.
- Fix: every name a run directory reaches is collected and refused; a place that cannot be read ends the command with 74 (NC-GYM-CARD-PROOF-573, 1009, 1140).
- Guard: `export_replaces_no_name_that_a_run_reaches_through_links_and_directories_in_any_order`, `export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches`

Add to B-076, third pass:

- Left open by the fix above: a run directory that the path of `FILE` enters and leaves at once by `..` was not judged. `other` is a run whose `images/epoch-1.img` is a link to `cold/epoch-1.img`, the only copy: `card-year export d --out other/../cold/epoch-1.img`, and the same through `l -> other` (`l/../cold/…`), `up -> other/..` (`up/cold/…`), and `--out ../cold/epoch-1.img` from inside `other`. Observed: exit 0, and the only copy is replaced.
- Root cause: the walk reported the directory it stood in for a name and not for `..`.
- Fix: the walk reports it at every lookup, before it tells the kinds of parts apart (NC-GYM-CARD-PROOF-1009).
- Guard: `export_judges_a_run_for_exactly_the_paths_that_the_system_looks_a_part_up_in_it_for`
- Accepted and stated as False in `proof-design.md` §13.2: a kept image that is a bind mount of a file, an `images/` that is an overlay, the directory of a run that is not passed seen through a mount, `export` without `--out` when a file of the run is a link to `export.bin`, a passed run without its manifest.
