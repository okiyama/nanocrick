#!/bin/bash
# run-packed.sh CLONE PREFIX SKIP NAME...: as run-plants.sh, but three plants one after another in each shared slot (each
# run at most 185 s, so a slot is held under ten minutes): the queue for the slots had twenty waiters.
# A run that ends by its time limit (exit 124) does not count and is run again.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
clone=$1; prefix=$2; skip=$3; shift 3
cd $S/$clone/gym/card-year || exit 1
BIN=$(ls -t $S/$clone/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
one() { # one PLANT
  local log=$I/$prefix-$1.log
  echo "plant $1, binary $BIN, clock: $(tail -n 1 ~/projects/clock.log)" > $log
  PLANT=$1 timeout 185 $BIN --skip $skip >> $log 2>&1
  echo "exit $?" >> $log
  echo "$1: $(grep -E '^test result' $log | cut -c1-90) $(tail -n 1 $log)"
}
export -f one; export S I BIN prefix skip
while [ $# -gt 0 ]; do
  ~/projects/slot.sh bash -c 'for p in "$@"; do one $p; done' _ ${@:1:3}
  shift $(( $# < 3 ? $# : 3 ))
done
