# hunt-fixes: state

Worktree `~/projects/nanocrick-m-hunt-fixes`, branch `cc/m-hunt-fixes`, made from `main` at `791b015f`.
Scratch: `~/projects/cy-scratch/hf.VbeI` (`base/target/release/` holds `nc-rust`, `nc-ingest`, `nc-datagen`
built at `791b015f`; `run.sh NAME CMD...` runs CMD in a shared slot with `ulimit -c 0`, `TMPDIR` in the
scratch and the log at `logs/NAME.log`; `fix/cl/*.md` are the changelog entries, `fix/cl/add.py CHANGELOG.md ENTRY`
appends one under `### Fixed`).

Head: `bcb5b6f6` (five commits of failing tests over `791b015f`). **The fixes are in the working tree,
uncommitted and not built**: `crates/nanocrick-core/src/savepoint.rs` (H-4 `write_synced`, H-6 `read_through`),
`crates/nanocrick-ingress/src/json.rs` (H-1), `cli.rs` (H-2 `Outputs::publish`), `parquet.rs` (H-8 `load`).
Do not build before `logs/red.log` is complete: the red run uses the test programs in `target/debug`.
Untracked `crates/nanocrick-ingress/tests/hunt_pq.rs` and `hunt_slabdir.rs` are the hunter's helpers for the
H-8 and H-7 reproductions: remove them when `logs/h8-base.log` and `logs/h7-base.log` are complete.

## By finding

| Id | Reproduced at head | Line | Outcome | Commits |
|---|---|---|---|---|
| H-4 | queued (`logs/h4-base.log`) | `NC-CORE-STATE-045` (`[x]`, untrue) | fix: remove a stale `F.tmp` by name, create it exclusively | test `18eab176`; fix uncommitted |
| H-1 | queued (`h1-base`) | `NC-INGRESS-CLI-005`, `-004`, `-SRC-003` (all `[x]`) | fix: convert and drop a unit without recursion | tests `e06472bb`; fix uncommitted |
| H-3 | queued (`h3-base`) | none | proposal P-1 | |
| H-2 | queued (`h2-base`) | `NC-INGRESS-CLI-004` (`[x]`, untrue) | fix: look at every target before the first rename | test `99e4b6d3`; fix uncommitted |
| H-8 | queued (`h8-base`) | more rows declared than held: `NC-INGRESS-CLI-007` / ingress LLD §8 row 10; fewer: none | fix the first, proposal P-4 for the second | test `62ee6149`; fix uncommitted |
| H-5 | queued (`h5-base`) | none | proposal P-2 | |
| H-6 | queued (`h6-base`) | image: `NC-CORE-RT-041`, `NC-CORE-STATE-074`; table: needs a public item | fix the image, proposal P-3 for the table | test `bcb5b6f6`; fix uncommitted |
| H-15 | running in the light queue (`logs/h15-base-{1,2,3}.log`) | none | proposal P-5 | |
| H-7 | queued (`h7-base`, model only) | none | proposal P-6 | |

`PROPOSALS.md` beside this page holds P-1 to P-7 in full (P-7 is the `nc-ingest` half of H-4).

## Next commands

1. Wait for `logs/red.log` (the five tests at `bcb5b6f6`, each must fail for its reason), then
   `CARGO_BUILD_JOBS=4 nice -n 10 cargo test -p nanocrick-core -p nanocrick-ingress -p nc-cli --no-run`.
2. Commit each fix alone with its changelog entry, in the order H-4, H-1, H-2, H-8, H-6; run the five
   tests and the suites of `nanocrick-core`, `nanocrick-ingress`, `nc-cli` through `run.sh` (green).
3. `rm crates/nanocrick-ingress/tests/hunt_*.rs`; `cargo clean`; the gate with the machine alone:
   `flock ~/projects/turnstile.lock flock ~/projects/machine.lock ~/projects/nanocrick-notes/tools-27-dec/gate.sh WORKTREE LOGDIR`;
   then `tools-main-pc/digests.sh` with `digests-v4.table`.
4. `FOR-OWNER.md`.

## Not verified

No run has completed yet: the slot queue held ten waiters and two exclusive legs from 03:01 to 03:23.
