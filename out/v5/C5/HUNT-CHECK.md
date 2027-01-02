# The fifteen entries of the break hunt (`NOTES/out/main-pc/hunt/HUNT.md`), as entered

Numbers: H-1 … H-15 are B-112 … B-126, in the order of the H numbers. Drafts of the entries: `~/projects/cy-scratch/c5.zBDt/hunt/entries-*.md`.

## How each was checked

| Entry | Is | Read against its script and the code | Run at my head |
|---|---|---|---|
| B-112 (H-1) deep JSONL aborts `nc-ingest` | engine | read-only agent; I checked a sample of its findings | `hunt-engine.job` (shared slot), depth 20,000 and 1,000; the pipeline form needs a test file built into the tree: not run |
| B-113 (H-2) `transcode` failing at publish | engine | same | `hunt-engine.job` |
| B-114 (H-3) `nc-rust run` from a pipe | engine | same | `hunt-engine.job` |
| B-115 (H-4) export through a link at `OUT.tmp` | engine | same | `hunt-engine.job`, both kinds of link |
| B-116 (H-5) one path for two files | engine | same | `hunt-engine.job` |
| B-117 (H-6) abort when memory is refused | engine | same | `hunt-engine.job` |
| B-118 (H-7) sidecar directory entries | engine | same | not run: a test file built into `crates/` |
| B-119 (H-8) Parquet footer bit | engine | same | not run: a test file built into `crates/` writes the input |
| B-126 (H-15) export beside a committing run | engine | same | not run: five minutes and about 21 GB of writes a run |
| B-120 (H-9) `compare` and a foreign last image | card year | by me | `hunt-cy.job` before the fix; the test of the fix red, then green (`h9.job`) |
| B-121 … B-125 (H-10 … H-14) | card year | by me | `hunt-cy.job` |

The engine's sources are the same at `791b015f` and on `cc/v5` (`git diff --stat 791b015f..HEAD -- crates conformance` is empty), and every place the entries name exists there.

**Results (shared slots, 2027-01-02, programs of the clone `rep` at `51f4bcac`, before the fix of H-9).** `logs/hunt-cy.log`: H-9 to H-14 each behave as their entry says (H-9: exit 0 for `--epochs 1` and `1,…,8` with the other run's image and with one of another slot count, 65 for `--epochs 9`, 1 without the file; H-10: 66, 66 and the kill run 1, and 0 with an absolute link; H-11: `violations 0` then V18 on slot 49 without `sp.b`; H-12: 66 and nothing on stdout, 1 for an empty file; H-13: 66 for `epoch-07.img` and `epoch-+7.img`; H-14: 124 three times, 74 for a directory). `logs/j12.log`: H-1 (134 at depth 20,000 with both `.tmp` files left; exit 0 at 1,000), H-2 (four cases, exit 74, `out.bin` 384 bytes, `.tmp` files left), H-3 (pipe and FIFO: `records_in` 0, `NC-OK`), H-4 (both kinds of link: `sp.a` gets the hash of `sp.b`, next run exit 70), H-5 (A 8,192 then 1,280 bytes; B input emptied, 74; C and D exit 0 with files of an image's length), H-6 (three aborts 134, `verify` 74, control resumes) each behave as their entry says. Once each.

**A mistake of mine, repaired.** The coordinator's message said to run reproductions that abort under `ulimit -c 0`; I removed the scripts' own `prlimit --core=1:1` and set `ulimit -c 0`. On this machine core dumps are piped to `/wsl-capture-crash`, and for a piped handler the kernel ignores a limit of 0; only a limit of 1 stops the dump. Four dumps were written to `C:\Users\Julian\AppData\Local\Temp\wsl-crashes` at 05:00 (one of 396 MB from `nc-ingest`, three under 1 MB from `nc-rust`). I removed exactly those four (named after my clone `c5.zBDt/rep`); nothing else in that folder was touched. `hunt-engine.job` now leaves the scripts' `prlimit --core=1:1` in. The entries B-112 and B-117 give `prlimit --core=1:1` and say why.

## What the entries say less than the hunt's proposals (nothing more)

By the read-only agent's list, each checked by me against the proposal's text:

- All: class `engine` (the file's list has no `engine (ingress)`); "none of R1 to R14"; `Fix: none. A fix would …`; the root cause names its file through *Found by*; *Reproduce* stands without the hunt's directory (the commands in full, or "no command: shown by a test of the hunt (kept outside the repository)" with the case described, as B-020 and B-021 do).
- B-112: no memory figures (nothing measured them); no nested object; "a restart was not run; by the code it reads the same line again"; NC-INGRESS-SRC-003 is not cited (the unit is valid JSON).
- B-113: what the published files hold in the cases of one path for two flags "was not looked at".
- B-114: NC-CORE-RT-025 is not given as violated: no requirement names an input that is no regular file. No character device (not run).
- B-115: no epochs of `sp.a` and `sp.b` before the export (the script prints hashes); not the sentence on a newer `sp.a`; not the two observations made once by hand (`nc-ingest`, a run's creation commit). The fix would change NC-CORE-STATE-038, which has the export overwrite a stale `F.tmp`, not -046.
- B-116: B-021 is "the nearest entry", open, not "guarded there"; the files' lengths, not their contents; not the `nc-ingest` cases run once by hand.
- B-117: NC-CORE-STATE-074 only as one of two things one could expect; "No file was created or changed" is left out (only the first case lists its directory); "Not run without the limit on the address space".
- B-118: the reason of the refusal is the code name alone; "the blobs its alerts point at are gone" is left out.
- B-119: only what `repro.sh`, `drop.sh` and the footer sweep show: not the counts 120, 8,191 and 99, not the unfinished sweep of the whole file; the root cause says what a missing signed value becomes and leaves strings and bytes out; the requirement for exit 74 is NC-INGRESS-CLI-007.
- B-126: "no requirement speaks of a reader beside a run that commits in place; NC-CORE-STATE-038 is met as written"; the mechanism of the two torn reads is "by the code"; the share of failing `verify` calls is left out.
- B-120 to B-125: the proposals' words, with "a break hunt by hand" for the finder and the seed of the fixture added.

## H-9 and H-11

- **H-9 → B-120, fixed.** `[x]` lines NC-GYM-CARD-PROOF-536 and -537 were untrue for the kept image of the last epoch, which `compare` reads to see whether the final state is held. Failing test `another_runs_image_at_the_name_of_the_last_epoch_is_refused_whichever_epochs_are_compared` (`tests/proof-compare.rs`: another run tag, slot count, profile; `--epochs 1` and `1,2,…,8`; and the control without the file), then the fix in `src/proof/compare_cmd.rs` (`RunDir::keeps`: `check_belongs` on that image).
- **H-11 → B-122, open.** No line is untrue: NC-GYM-CARD-PROOF-185 says "the latest of them" and is silent on two images of one epoch; no run leaves such a directory. In README *Open breaks* and here. A fix is small (equal roots, or V18 against both) but needs a line first: which of the two is right is a design question.
- H-10, H-12, H-13, H-14 → B-121, B-123, B-124, B-125, open, in README *Open breaks*.

## Not mine

The engine's nine stay open; a lane on a branch from `main` takes them.
