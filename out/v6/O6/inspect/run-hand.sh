#!/bin/bash
# run-hand.sh: the inspector's hand cases (tests/insp_hand.rs), the program built from eddd4645.
S=~/projects/cy-scratch/insp-o6-U3rnVZ
cd $S/hand && prlimit --core=1:1 timeout 120 ./insp_hand.bin --test-threads=2 --nocapture > $S/logs/hand.log 2>&1
rc=$?; echo "exit $rc" >> $S/logs/hand.log; exit $rc
