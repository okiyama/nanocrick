#!/bin/bash
# green1.sh : in the clone, the named test of every mutant on it, then the new tests of the suites, and both scales of kills and matrix.
N=/home/julian/Projects/nanocrick-notes/out/v5/P5c; S=$(cat $N/scratch-dir.txt); export CARGO_TARGET_DIR=$S/t
python3 $N/pre.py $S/w $S/t run; cp $S/t/bins/none $S/t/debug/card-year
cargo test -p nc-gym-card --lib --no-fail-fast -- proof::kills proof::matrix proof::determinism proof::mutants
cargo test -p nc-gym-card --no-fail-fast --test proof-kill --test proof-matrix --test alloc --test proof-compare
for s in fast release; do for x in kills matrix determinism; do t=$EPOCHREALTIME; echo "== $x $s"; $S/t/release/card-year attack $x --scale $s; r=$?; echo "exit $r after $(awk -v a=$t -v b=$EPOCHREALTIME 'BEGIN{printf "%.1f",b-a}') s"; done; done
