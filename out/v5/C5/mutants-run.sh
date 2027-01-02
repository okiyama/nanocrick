#!/usr/bin/env bash
# mutants-run.sh WORKTREE [SIZE] : the whole list of mutants of WORKTREE in parts of at most SIZE (26), each part a turn
# with the machine alone, so that other lanes get in between. A part is one of the four ignored tests of
# tests/proof-evidence/mutants.rs with NC_CARD_MUTANTS naming its mutants. Logs WORKTREE/target/c5/mutants/part-<n>.log;
# at the end `mutants-tally.py` holds the parts against the list. Start it detached; it takes about a minute a mutant and
# about 24 minutes more for each part (the fast tier over the scratch copy, before the first mutant): use SIZE 52, 4 parts.
set -u
W="$1"; SIZE="${2:-26}"; D=~/projects/nanocrick-notes/out/v5/C5; L="$W/target/c5/mutants"; mkdir -p "$L"
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"; export CARGO_BUILD_JOBS=4
python3 -I "$D/mutants-tally.py" parts "$W/gym/card-year/mutants/mutants.txt" "$SIZE" > "$L/parts.txt" || exit 2
echo "mutants of $W at $(git -C "$W" rev-parse HEAD), status $(git -C "$W" status --short | wc -l), $(wc -l < "$L/parts.txt") parts of at most $SIZE; clock $(tail -1 ~/projects/clock.log)" | tee "$L/run.txt"
n=0
while IFS='|' read -r test ids; do n=$((n+1)); [ -s "$L/part-$n.done" ] && continue
  flock ~/projects/turnstile.lock flock ~/projects/machine.lock prlimit --core=1:1 bash -c '
    cd "$1" && echo "part $2: $3; head $(git rev-parse HEAD); clock $(tail -1 ~/projects/clock.log)" && NC_CARD_MUTANTS="$4" timeout 3h cargo test -p nc-gym-card --test proof-evidence -- --ignored --exact "mutants::$3" --nocapture; echo "part exit $?; clock $(tail -1 ~/projects/clock.log)"' _ "$W" "$n" "$test" "$ids" > "$L/part-$n.log" 2>&1
  grep -E '^part exit|^test result' "$L/part-$n.log" | tr '\n' ' ' | tee -a "$L/run.txt"; echo | tee -a "$L/run.txt"; grep '^part exit' "$L/part-$n.log" > "$L/part-$n.done"
done < "$L/parts.txt"
python3 -I "$D/mutants-tally.py" tally "$W/gym/card-year/mutants/mutants.txt" "$L" | tee -a "$L/run.txt"
