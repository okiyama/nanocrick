#!/bin/bash
# run-facts.sh: the inspector's wrong facts for the judge, and the oracle from a table of zero bytes, in a shared slot.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
cd $S/repoB/gym/card-year || exit 1
BIN=$(ls -t $S/repoB/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
PLANT= ~/projects/slot.sh timeout 590 $BIN --nocapture --test-threads 1 what_the_judge_answers n3_from_a_table > $I/facts.log 2>&1
echo "exit $?" >> $I/facts.log
