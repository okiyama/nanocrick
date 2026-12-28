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

Add to B-076, fifth pass. All of these are accepted, and stated as a class in `proof-design.md` §2.1 and §13.2: the search of `export --out` goes by the text of paths. Nothing is promised for a file that a run reads only by way of something that a mount shows at more than one place, or of a path whose text does not lead where the system goes. Each case is run in a new directory with `d`, a finished run (`card-year run --fixture short --dir d`). `mount` is run in a namespace of its own, `unshare --user --map-root-user --mount sh`, together with the export. Observed each time: exit 0, and the file, the only copy, is replaced.

- One run that reaches an archive by two mounts:
  `mkdir -p near/ar near/cold x/far/ar x/far/cold; ln -s ../cold/f near/ar/l; ln -s ../near/ar d/images; ln -s ../x/far/ar d/base; echo precious > x/far/cold/f`, then
  `mount --bind near/ar x/far/ar; card-year export d --out x/far/cold/f`. `d/base/l` reads that file. Control: `near/cold/f`, behind the mount listed first, is refused (64).
- `DIR` and a passed run `o` share the archive, and a link in `DIR` takes the protection of `o` away:
  `cp -a d o; mkdir -p near/ar near/cold x/far/ar x/far/cold; ln -s ../cold/f near/ar/l; ln -s ../x/far/ar o/images; ln -s ../near/ar d/images; echo precious > x/far/cold/f`, then
  `mount --bind near/ar x/far/ar; card-year export d --out o/../x/far/cold/f`. Control: without the link `d/images`, 64.
- Both paths of a run on the command line:
  `cp -a d run; mkdir -p d/images cold far/deep/d far/deep/cold; ln -s ../../cold/f d/images/l`, then `mount --bind d far/deep/d` and one of
  `card-year export d --out far/deep/d/../cold/f`, `card-year export far/deep/d --out d/../cold/f`, `card-year export run --out d/../far/deep/d/../cold/f`, with `echo precious >` that file before it. Control: `card-year export run --out far/deep/d/../cold/f`, 64.
- `DIR` through `/proc/<pid>/root`:
  `mkdir -p c/run cold d/images; echo precious > cold/f; ln -s "$PWD/cold/f" d/images/epoch-77.img`; in another namespace `mount --bind d c/run; echo $$ > pid; exec sleep 20`; outside it
  `card-year export "/proc/$(cat pid)/root$PWD/c/run" --out cold/f`. Control: `card-year export d --out cold/f`, 64.
- The current directory below a later mount:
  `mkdir -p cold empty d/images; ln -s ../../cold/f d/images/l; echo precious > cold/f`, then `cd d; mount --bind ../empty "$PWD"; card-year export . --out ../cold/f`. Control: without the mount, 64.
- A file mounted on any name of the run: `mkdir st; echo precious > st/f`, then `mount --bind st/f d/dlq.bin; card-year export d --out st/f`.
- The lower layer of an overlay: `mkdir -p lo up wk d/images; echo precious > lo/epoch-1.img`, then `mount -t overlay overlay -o lowerdir=lo,upperdir=up,workdir=wk,userxattr d/images; card-year export d --out lo/epoch-1.img`.

- `export` writes at the place that the text of the path leads to. With `d` and a second directory, `mkdir -p c/run; echo precious > c/run/mine.img`; in another namespace `mount --bind d c/run; echo $$ > pid; exec sleep 30`; outside it
  `card-year export d --out "/proc/$(cat pid)/root$PWD/c/run/mine.img"`. The path leads into `d`. Observed: exit 0, the path is printed as given, `d` holds no `mine.img`, and `c/run/mine.img` of the caller's own namespace is replaced.
  The same without `--out`: `card-year export "/proc/$(cat pid)/root$PWD/c/run"` writes `c/run/export.bin` and not `d/export.bin`. The same for a relative `FILE` below a later mount: `mkdir g empty`, then `cd g; mount --bind ../empty "$PWD"; card-year export ../d --out mine.img` writes into `empty`.
  Root cause: the directory part is resolved by the text of links and of the current directory's path. Stated in NC-GYM-CARD-PROOF-009, in `proof-design.md` §2.1 and as False in §13.2.

`close4/breaks-commands.sh` runs all of the fifth pass but the last case, `close4/where-written.sh` that one; no seed takes part.

Add to B-076, sixth pass. Accepted, and stated in `proof-design.md` §13.2: the search of `export --out` knows only what is mounted at the time of the command, and reads links from the root of its own process. In each case `d` is a finished run (`card-year run --fixture short --dir d`) with `mkdir -p d/images cold`, the file is made with `echo precious >` before the export, and `mount` runs with the export in a namespace of its own (`unshare --user --map-root-user --mount sh`). Observed each time: exit 0, and the file, the only copy, is replaced; the run reads it again once the mount is made or undone.

- A mount covers the link: `ln -s ../../cold/f d/images/l`, then `mount -t tmpfs t d/images; card-year export d --out cold/f`.
- A mount covers the file, reached by way of a mount of the parent: `echo precious > d/images/e.img; mkdir m`, then `mount --bind . m; mount -t tmpfs t d/images; card-year export d --out m/d/images/e.img`.
- An archive that is not mounted at the time: `mkdir ar at; ln -s ../at d/images/more; ln -s ../cold/f ar/l; card-year export d --out cold/f`. `d/images/more/l` reads that file once `ar` is mounted at `at`.
- A run made under another root, no mount: `mkdir -p jail/arch; mv d jail/d; ln -s /arch/f jail/d/images/l; card-year export jail/d --out jail/arch/f`. Only the export from outside was run, not a chroot.

`inspect5/mounts.sh BIN TEMPLATE NEW-SCRATCH` runs these (C1 to C4); no seed takes part.
