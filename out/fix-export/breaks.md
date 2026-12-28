# Break entries of lane fix-export, for `gym/card-year/BREAKS.md`

The entries B-075, B-076, B-082 (second half), B-085 and B-089 stand as written in `reports/fix-export-breaks.md` of the branch `origin/notes/card-year-run`. One way that B-076 left open was found afterwards. Add to B-076:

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

Add to B-076, fourth pass. `d` is a finished run, `card-year run --fixture short --dir d`:

- Left open by the fix above: a run directory that stands in the place of another run's own directory.
  `mkdir outer; cp d/ingress.manifest outer/; cp -a d outer/images; echo precious > outer/images/epoch-1.img; card-year export outer/images --out outer/images/epoch-1.img`.
  Expected, a refusal (64). Observed, exit 0, and the kept image of `outer` is replaced. The same with
  `cp -a d outer/kill-7-1; echo precious > outer/kill-7-1/kills.txt; card-year export outer/kill-7-1 --out outer/kill-7-1/kills.txt`, and with a file `x` in `outer/base` and in `outer/compare.tmp`.
- A second way: a link of `DIR` to a directory that holds `DIR`.
  `mkdir store; cp -a d store/run; mkdir -p store/run/images store/run/sub; ln -s ../../../store store/run/images/up; echo precious > store/run/sub/kept; card-year export store/run --out store/run/sub/kept`.
  Expected, 64, since everything in `store/` is reached. Observed, exit 0, and `kept` is replaced.
- Root cause: the names in `DIR` were left out for every run that has `DIR` inside it, `DIR` itself included, so that a run kept in `kill-<K>-<M>/killed/` can be exported into itself. That needs the exception only for another run that finds `DIR` as an entry of a directory it lists.
- Fix: the exception holds for such entries alone; a run's directories by name, links, and `DIR` for itself have none (NC-GYM-CARD-PROOF-573, 1009).
- Guard: `gym/card-year/tests/proof-core/files.rs`: `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name`, `export_into_dir_is_refused_where_a_link_of_dir_leads_to_a_directory_that_holds_it`
- Accepted and stated as False in `proof-design.md` §13.2, besides those above: a relative link that climbs out of a directory with two mounts is followed only from the mount that `DIR` or `FILE` gives. In a new directory, `d` made there as above:
  `cp -a d run; mkdir -p d/images cold far/deep/d far/deep/cold; ln -s ../../cold/f d/images/epoch-1.img; echo precious > cold/f`, then in a namespace of its own (`unshare --user --map-root-user --mount sh`) `mount --bind d far/deep/d` and either
  `card-year export far/deep/d --out cold/f` (`DIR` is the second mount) or
  `card-year export run --out far/deep/d/../../../cold/f` (the path passes the second mount).
  Observed for both: exit 0, and `cold/f`, which `d` reads as its kept image, is replaced. Control: `card-year export d --out cold/f` exits 64.

No seed takes part in any of these; the commands are the whole reproduction.

