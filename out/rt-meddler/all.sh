#!/bin/bash
for c in "compare short 5" "runagain short 9" "runresume short 13" "runagain hostile-short 23" "runresume hostile-short 23" "compareall short 23" "runfresh short 29"; do
  LIMIT=${LIMIT:-560} python3 -I /home/claude/nc/out/rt-meddler/sweep.py $c; done
