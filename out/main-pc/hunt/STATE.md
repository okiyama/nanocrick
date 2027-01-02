# Break hunt: working state

Started 2027-01-01 about 22:20 (clock.log: `back 0` in the last five minutes before the start).

- Clone: `~/projects/cy-scratch/hunt.nYWK/repo`, detached at `791b015f` (`main`). Scratch for runs: `~/projects/cy-scratch/hunt.nYWK/w/`.
- Built there: `target/release/{card-year,nc-rust,nc-datagen}`, `target/fault/debug/nc-rust` (`--features fault-inject`), debug test programs of `nanocrick-core` and `nanocrick-dst`, release `sim` test program of `nanocrick-dst`.
- `BREAKS.md` read: B-001 to B-107 on `main` (title, class, status, root cause of each; B-108 to B-111 exist on `cc/v5` only, titles read).

## Read so far (whole files)

`crates/nanocrick-core/src/`: `savepoint.rs`, `state.rs`, `restore.rs`, `validate.rs`, `pipeline/exec.rs`, `pipeline/io.rs`, `pipeline/mod.rs`, `pipeline/ring.rs` (to the tests). `crates/nanocrick-cli/src/cli.rs`. `crates/nanocrick-ingress/src/`: `engine.rs`, `eval.rs`, `ticket.rs`, `mapping.rs` to line 330. `docs/intent/core/state/state-specs.md`. `gym/card-year/README.md` to "Rules version 2".

## Running

- DST property suite at seeds 20270101, 990001, 0xC0FFEE11, 31337, 8675309, 3000 cases each (`target/dst-seeds.sh`, log `target/dst-seeds.log`).
- Two readers of my own: the judge `check` (scratch `w/sub-check/`) and the judge `compare` plus small worlds at edge parameters (scratch `w/sub-compare/`).

## Suspicions, not yet run

1. `nc-rust savepoint export B --out F` with `F.tmp` a symbolic link to `B.a`: `write_synced` opens `F.tmp` with create and truncate and follows the link, so the older image is overwritten with the newer one's bytes (NC-CORE-STATE-045 says export never writes `B.a`); both files then hold one epoch and the next run ends with `NC-E-INVARIANT`.
2. `nc-rust run --in` on a pipe or FIFO: `FileSource::open` takes the length from `metadata`, which is 0, so the run reads nothing and exits 0.
3. `nc-rust run` with `--in`, `--out`, `--dlq` or the savepoint naming one file: nothing compares them; a fresh start truncates the sinks.
4. Ingress sidecars (`slab.bin`, interner, rejects) are created by `restore_sidecar` with no directory sync (B-010's shape for the slab).

## Confirmed by running (22:30 to 22:35), to be written up in HUNT.md

Tiny `nc-rust` / `nc-ingest` / `nc-datagen` probes were run directly under `nice -n 19 timeout`, not through a queue: they
are no test and no `card-year` program, each is one thread for under two seconds. Everything of `card-year` and every test
program went through `slot.sh`.

- **H-1** `nc-ingest transcode`: one JSONL line with 20,000 nested `[` (40 KB) → `thread 'main' has overflowed its stack`,
  SIGABRT, exit 134, no stop line, `out.bin.tmp` and `rej.jsonl.tmp` left. 3 of 3. Depth 9,000 passes; memory grows with
  the square of the depth (31 MB at 5,000, 388 MB at 20,000). Cause: `from_raw` in `crates/nanocrick-ingress/src/json.rs`
  recurses per level and re-parses the rest of the text at each. Script `h1/repro.sh`.
- **H-2** `nc-ingest transcode` that fails at publish (`--slab` names a directory; or two outputs name one file) exits 74 but
  has already replaced `--out` and leaves a `.tmp` (NC-INGRESS-CLI-004). `w/ingest` T1 to T4.
- **H-3** `nc-rust run --in` on a pipe or FIFO: exit 0, `records_in 0`, nothing read (length from `metadata`). `w/e3`.
- **H-4** `nc-rust savepoint export sp --out F` with `F.tmp` a symbolic link to `sp.a`: exit 0, `sp.a` overwritten with the
  bytes of `sp.b`, `F` becomes the link; next run `NC-E-INVARIANT ... both hold epoch 4` (NC-CORE-STATE-045). `w/e1`.
- **H-5** (small) `nc-rust run` with one path for two files: `--out X --dlq X` exit 0 and a resume cuts the shared file to
  the DLQ offset; `--in X --out X` empties the input; `--out sp.a` exit 0 with the egress gone. `w/e2`.
- `nc-rust` under `ulimit -n 6..8`: clean `NC-E-IO` exit 74 or success. Nothing.
- DST property suite, 3,000 cases each: seeds 20270101 and 990001: mismatches 0.
