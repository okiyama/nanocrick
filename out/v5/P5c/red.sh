#!/bin/bash
# red.sh : one turn of under 15 minutes. First the new tests in a clone of the commit of the tests, where the code is missing: each has to fail for its
# own reason (logs/red-own.log). Then the same tests and the suites in the clone, which has the code (logs/green-own.log).
N=/home/julian/projects/nanocrick-notes/out/v5/P5c; S=$(cat $N/scratch-dir.txt)
[ "$(date +%H%M)" -lt 0836 ] || { echo "too late for a turn"; exit 3; }
tests() {
  cargo test -p nc-gym-card --lib --no-fail-fast -- proof::kills proof::matrix proof::determinism proof::mutants
  cargo test -p nc-gym-card --no-fail-fast --test proof-kill -- killed_around_a_count over_limits the_suite_kills_passes_at_scale_fast
  cargo test -p nc-gym-card --no-fail-fast --test proof-matrix
  cargo test -p nc-gym-card --no-fail-fast --test proof-evidence -- mutants::the_ mutants::each mutants::every mutants::no_two
  cargo test -p nc-gym-card --no-fail-fast --test alloc -- each_defective nothing_allocates
  cargo test -p nc-gym-card --no-fail-fast --test proof-compare -- without_a_stop
}
export -f tests
cd $S/r; CARGO_TARGET_DIR=$S/rt timeout 400 bash -c tests > $N/logs/red-own.log 2>&1; echo "red $? $SECONDS s"
cd $S/w; export CARGO_TARGET_DIR=$S/t; cp $S/t/bins/none $S/t/debug/card-year
timeout 250 bash -c tests > $N/logs/green-own.log 2>&1; echo "green $? $SECONDS s"
{ for s in fast release; do for x in kills matrix determinism; do t=$EPOCHREALTIME; echo "== $x $s"; timeout 100 $S/t/release/card-year attack $x --scale $s; r=$?; echo "exit $r after $(awk -v a=$t -v b=$EPOCHREALTIME 'BEGIN{printf "%.1f",b-a}') s"; done; done; } > $N/logs/suites1.log 2>&1
echo "suites $SECONDS s"
