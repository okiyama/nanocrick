# Rules for every lane that builds payments (rules version 2) into the card year

Read `~/projects/card-year-run/briefs/lane-rules.md` first, completely. It binds you. This page adds what is
particular to this wave and changes four things in it.

## What is being built

The card year (`gym/card-year`, crates `nc-gym-card` and `nc-gym-card-oracle`) is implemented, tested and attacked
at **rules version 1**: purchases are approved or declined, cleared, posted and billed on statements, and nobody
ever pays. This wave adds **rules version 2**: a fifth record kind `PAYMENT`, a minimum payment on every statement,
a due test and a past-due mark. The rules version `R` of a run is the value of the manifest's line
`rules_version`. Designs and requirement lines for version 2 are finished and inspected, in your worktree under
`docs/intent/gym/card-year/` (parent `card-year-design.md`; leaves `rules/`, `engine/`, `world/`, `proof/`).
Your dispatch names the lines you implement.

## The four changes to the lane rules

1. **Integration branch.** Where the lane rules say `cc/card-year`, this wave uses the side branch
   **`cc/card-year-pay`** (worktree `~/projects/nanocrick-card-year-pay`, read-only for you). Merge with
   `git merge --no-edit cc/card-year-pay` when told to. Your worktree is `~/projects/nanocrick-pay-<lane>`, your
   branch `cc/pay-<lane>`.
2. **Version 1 keeps every byte. This is the first law of this wave.** A run at `R = 1` must produce, in a program
   that also knows version 2, the same manifest text, the same `ingress.bin`, the same slot bytes at every barrier,
   the same egress, dead letters and digest, and the same text on stdout from every command, as the program does
   today. The guards are the existing tests, the committed goldens in `gym/card-year/fixtures/` and the four
   committed texts of `fixtures/golden/`. Therefore:
   - You do not change, weaken, re-pin or delete an existing test, golden, pinned digest or expected text, with
     one exception: a test that your dispatch lists by name, or one that no longer compiles because a signature
     changed, or one whose own requirement line the delta reworded. Adapt such a test with the smallest change
     that keeps what it tested at version 1, and list every one in your reply (file, test name, what changed, why).
   - If an existing test or golden fails after your change and it is not such a test, your code is wrong. Never
     "update" it.
   - Every new behaviour is behind `R = 2`. At `R = 1` the new slot bytes stay reserved: zero, and named as reserved
     by every command that names a byte.
3. **Stale binaries.** The wall clock of this machine steps backwards under load, and cargo then runs stale
   binaries. Before every test run whose result you report: `rm -rf target/*/.fingerprint/nc-gym-card-*`. Take
   durations from `/proc/uptime`, never from `date`.
4. **Reply lengths.** Stop 1 and Stop 2 replies: at most 250 words each, in the form the lane rules give.

## Unchanged, and worth repeating

- Tests first: failing tests for every line in your scope, each annotated `// @spec <ID>`, then **STOP 1**. A
  zero-context inspector reads your tests before you write code. Do not write the implementation before you are
  told to continue.
- A line that admits two readings is reported as a fork with both readings; never choose silently.
- An engine finding (anything under `crates/` behaving wrongly or surprisingly) is reported with its shortest
  reproduction, never worked around quietly, never fixed.
- Edit only the files your dispatch gives you. Nothing under `crates/`, `conformance/`, `zoo/`,
  `gym/fraud-velocity/` or `docs/` changes. The oracle crate (`gym/card-year/oracle/`) is written from the rules
  text alone: if you are not an oracle lane, do not read its source beyond its public interface, and never copy
  from it; if you are an oracle lane, do not read `gym/card-year/src/` at all.
- `export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0;` before every cargo command; one cargo command at a time.
- Commit on your own branch when told to; never push; end the message with your harness's `Co-Authored-By:` line.
- Synthetic data only; no real bank, network or brand name anywhere.
