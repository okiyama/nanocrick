#!/bin/bash
# run-alone.sh CLONE LABEL=PLANT[,PLANT...] ...: the whole test program `proof-change` of a planted clone, once for each
# entry, each run by itself with the machine alone (RULES-main-pc.md: a run that a time limit cut in a shared slot is run
# again with the machine alone before it counts). With several plants on at once, a green run shows that none of them is
# noticed; a red one is read by its messages.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
clone=$1; shift
cd $S/$clone/gym/card-year || exit 1
BIN=$(ls -t $S/$clone/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
for entry in "$@"; do
  label=${entry%%=*}; plants=${entry#*=}
  log=$I/plantx-$label.log
  echo "plants $plants, clone $clone, binary $BIN, clock: $(tail -n 1 ~/projects/clock.log)" > $log
  PLANT=$plants flock ~/projects/turnstile.lock flock ~/projects/machine.lock timeout 400 $BIN --skip what_the_judge_answers >> $log 2>&1
  echo "exit $?" >> $log
  echo "$label: $(grep -E '^test result' $log | cut -c1-90) $(tail -n 1 $log)"
done
