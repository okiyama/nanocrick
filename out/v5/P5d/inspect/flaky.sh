#!/bin/bash
# flaky.sh: the test of PROOF-1303 from a clean clone at 78a4db83 (repoC), many times: as it is, and with the process tree
# bound to one processor (`taskset -c 0`), where the threads of the stages start late. First in a shared slot, then with
# the machine alone.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
cd $S/repoC/gym/card-year || exit 1
BIN=$(ls -t $S/repoC/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
T=a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four
loop() { # loop LABEL N PREFIX...
  local label=$1 n=$2 bad=0; shift 2
  for i in $(seq $n); do "$@" $BIN --exact $T > $S/logs/flaky.out 2>&1 || { bad=$((bad+1)); grep -A3 'panicked' $S/logs/flaky.out | head -n 4 | tr '\n' ' '; echo; }; done
  echo "$label: $bad of $n runs failed; load $(cut -d' ' -f1 /proc/loadavg)"
}
export -f loop; export S I BIN T
{
echo "head $(git -C $S/repoC rev-parse HEAD), status lines $(git -C $S/repoC status --short | wc -l), binary $BIN"
echo "clock: $(tail -n 1 ~/projects/clock.log)"
~/projects/slot.sh bash -c 'loop "shared slot, as it is" 60; loop "shared slot, taskset -c 0" 60 taskset -c 0'
flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash -c 'loop "machine alone, as it is" 100; loop "machine alone, taskset -c 0" 60 taskset -c 0'
echo "clock: $(tail -n 1 ~/projects/clock.log)"
} > $I/flaky.log 2>&1
