#!/bin/bash
# soak.sh WORKER TURNS: one of two workers. In each turn of a shared slot the clean clone of a worker runs the whole program
# `proof-change` three times and the test of PROOF-1303 alone ten times. A whole run has 185 s; one cut off counts for nothing.
S=~/projects/cy-scratch/fixchange.QBJc; export F=~/projects/nanocrick-notes/out/v5/P5d/fixes w=$1 tree=run$1
cd $S/$tree/gym/card-year || exit 1
export BIN=$(ls -t $S/$tree/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1) T=a_life_of_the_version_before
export D=$S/$tree/target/soak-$w; mkdir -p $D
echo "head $(git rev-parse HEAD), status lines $(git status --short | wc -l), $BIN, clock $(tail -n 1 ~/projects/clock.log)" > $F/soak-$w.log
turn() {
  for i in 1 2 3; do
    timeout 185 $BIN > $D/out 2>&1; r=$?
    echo "whole: exit $r $(grep -aE '^test result' $D/out) load $(cut -d' ' -f1 /proc/loadavg) $(grep -aE '^test .*FAILED' $D/out | tr '\n' ' ')" >> $F/soak-$w.log
    [ $r = 0 ] || cp $D/out $F/soak-$w-red-$(date +%s).log
  done
  bad=0; for i in $(seq 10); do timeout 30 $BIN $T > $D/out 2>&1 || bad=$((bad+1)); done
  echo "alone: $bad of 10 failed, load $(cut -d' ' -f1 /proc/loadavg)" >> $F/soak-$w.log
}
export -f turn
# The tests write below target/tmp, so each worker has a clone of its own: run1 and run2.
for n in $(seq $2); do ~/projects/slot.sh timeout 595 bash -c turn; done
echo "clock $(tail -n 1 ~/projects/clock.log)" >> $F/soak-$w.log
