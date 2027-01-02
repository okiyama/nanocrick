#!/bin/bash
# whole.sh: the inspector's one turn with the machine alone (the coordinator allowed it on 2 January:
# the whole suite first, then hand cases, plants, the 37 runs and the listings; fifteen minutes in all).
# Called as: flock turnstile flock machine prlimit --core=1:1 whole.sh > logs/whole-exclusive.log
# Part 1 writes to that log alone. Part 2 writes to logs/alone-rest.log and to each piece's own log.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4 WHERE=alone
S=~/projects/cy-scratch/insp-o6-U3rnVZ; I=~/projects/nanocrick-notes/out/v6/O6/inspect
T0=$SECONDS; LIMIT=840
# Take back what waits in slot.sh for the same pieces: the driver and everything under it.
if [ -s $S/driver.pgid ]; then kill -- -"$(cat $S/driver.pgid)" 2>/dev/null; : > $S/driver.pgid; fi
# ---- part 1: the whole suite, from no target directory ----
cd $S/g || exit 1
echo "head $(git rev-parse HEAD); changed files $(git status --short | wc -l); target: $(ls -d target 2>/dev/null || echo none)"
echo "alone from $(date +%F\ %T)"; echo "clock before: $(tail -1 ~/projects/clock.log)"
cargo test -p nc-gym-card-oracle 2>&1
echo "exit $?"
echo "suite ended $(date +%F\ %T)"; echo "clock after: $(tail -1 ~/projects/clock.log)"
# ---- part 2: the other pieces, each once, while time is left ----
exec >> $S/logs/alone-rest.log 2>&1
echo "part 2 from $(date +%F\ %T), $((SECONDS - T0)) s into the turn; clock: $(tail -1 ~/projects/clock.log)"
piece() { # NAME CMD...
  local l=$((LIMIT - (SECONDS - T0)))
  [ $l -lt 15 ] && { echo "$1: no time left"; return 1; }
  $I/once.sh "$1" timeout $l "${@:2}"; echo "$1: exit $? at $((SECONDS - T0)) s"
}
piece hand $I/run-hand.sh
for d in $S/plants/I* $S/plants/M01; do id=$(basename $d); piece plant-$id $I/plants-run.sh $S/plants $id; done
piece e0 $S/run-e.sh $S/plants E0
piece e1 $S/run-e.sh $S/plants E1
piece names-base $S/list.sh $S/base $S/logs/names-base.txt
piece names-head $S/list.sh $S/g $S/logs/names-head.txt
piece c1 $S/run-c1.sh
for d in $S/plants/X*; do id=$(basename $d); piece plant-$id $I/plants-run-whole.sh $S/plants $id; done
echo "turn ends $(date +%F\ %T), after $((SECONDS - T0)) s; clock: $(tail -1 ~/projects/clock.log)"
