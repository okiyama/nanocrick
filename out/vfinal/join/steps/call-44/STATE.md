# Call 44: state

For an agent that continues cold. Worktree `~/projects/nanocrick-line`, branch `cc/line`, never pushed. Scratch `~/projects/cy-scratch/call44.KPMH` (`out/` has every run's output, `out/checks/LIST-*` the check lists, `checks44.sh GROUP BASE` runs a group).

## Where it stands (2 January, 05:00)

- **Committed, not pushed:** `ed28d56a`, `c96d3c0a`, `11bcd1bf` (Part 2, a second agent's; `PART2.md`, `PART2-STATE.md`, `part2/`) and on them `5cd61a91` (Part 1). The tree is clean.
- **Checks at `5cd61a91`:** eight groups of `checks44.sh`, 88 lines, 86 end 0; the two that do not are known (`pay-mis`, `acq-dropped`). `out/checks/LIST-*` and `c-*.txt` in the scratch folder. `copyscan.py`: 0 runs.
- **Report:** `REPORT.md` beside this page; its section 9 has the word RUST where the result of the Rust run goes, and `../../STATE.md` has RUSTLINE for the same.
- **The Rust run** (`rust44.sh` in the scratch folder: the build in a shared slot, then `proof-core`, `proof-errors`, `proof-evidence` once under the exclusive form) writes `~/projects/nanocrick-line/target/line-call-44.txt`; the build log is beside it with `.build`.
- Scripts beside this page, in the order applied on a tree at `76e6a964` plus Part 2: the two model edits (REPORT section 2, point 1), `text44a.py`, `text44b.py`, `examples44.py`, `examples44b.py` (its PB27 was taken off again by hand, with the plant for it), `text44c.py`, `breaks44.py` (two sentences of B-138 were corrected by hand after it). Runs: `ret44.py`, `wrong44.py`, `cure44.py`, `n8.py`, `six44.py`, and the investigator's `wrong8_*.py` with `WRONG8.md`. `HAND.md` has every hand sheet.

## Left to do

1. Read `target/line-call-44.txt`; put its counts where RUST and RUSTLINE stand.
2. Hand back.
