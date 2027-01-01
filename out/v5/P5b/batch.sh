#!/bin/bash
# batch.sh : one turn under the lock: the three test targets whole, then the command line.
N=/home/julian/Projects/nanocrick-notes/out/v5/P5b
$N/tests.sh ${1:-whole} all
$N/first-run.sh > $N/logs/first-run.log 2>&1
