#!/bin/bash
# slot-job.sh WORKTREE : one turn in a shared slot: the suite as built (target/at6-build.log), if its
# log is not there yet, then as many plants as fit.
W=$1; N=~/projects/nanocrick-notes/out/v6/O6
if [ ! -f "$N/logs/late/baseline.log" ]; then
  "$N/late/run-bins.sh" "$W" target/at6-build.log "$N/logs/late/baseline.log"
fi
"$N/late/run-plants2.sh" "$W" "$N/logs/late/plants" 400
