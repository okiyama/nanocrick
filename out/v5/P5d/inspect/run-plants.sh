#!/bin/bash
# run-plants.sh NAME...: the whole test program `proof-change` of the planted clone, once for each plant, each run in a
# shared slot of its own (RULES-main-pc.md). "none" is the run without a plant. The inspector's own test is left out.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
cd $S/repoB/gym/card-year || exit 1
BIN=$(ls -t $S/repoB/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
for plant in "$@"; do
  log=$I/plant-$plant.log
  { echo "plant $plant, binary $BIN, clock: $(tail -n 1 ~/projects/clock.log)"; } > $log
  PLANT=$([ $plant = none ] && echo "" || echo $plant) ~/projects/slot.sh timeout 590 $BIN --skip what_the_judge_answers >> $log 2>&1
  echo "exit $?" >> $log
  echo "$plant: $(grep -E '^test result' $log | cut -c1-90)"
done
