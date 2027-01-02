#!/bin/bash
# pack.sh TREE PLANTS=FILTER[+FILTER...] ... : several short runs of the built test program in one turn of a slot, a log of
# each in fixes/plant-PLANTS.log. Called as `slot.sh timeout 595 pack.sh ...`.
S=~/projects/cy-scratch/fixchange.QBJc; F=~/projects/nanocrick-notes/out/v5/P5d/fixes
tree=$1; shift; cd $S/$tree/gym/card-year || exit 1
BIN=$(ls -t $S/$tree/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
for job in "$@"; do
  plants=${job%%=*} filters=${job#*=}; log=$F/plant-$plants.log
  echo "head $(git rev-parse HEAD) and plants.py, plants on: $plants, tests $filters; clock $(tail -n 1 ~/projects/clock.log)" > $log
  PLANT=$plants timeout 250 $BIN ${filters//+/ } >> $log 2>&1; echo "exit $?" >> $log
  echo "$plants: $(tail -n 1 $log) $(grep -aE '^test result' $log | cut -c1-60) | $(grep -aE '^test .*FAILED' $log | cut -d' ' -f2 | tr '\n' ' ') | $(grep -a -A3 ' panicked at ' $log | tr '\n' ' ' | cut -c1-500)" >> $F/plants-summary.txt
done
