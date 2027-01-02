#!/bin/bash
# slot-job.sh WORKTREE : one turn in a shared slot: the suite as built beside the plants
# (PLANTS_DIR/at6-build.log), if its log is not there yet, with what the barrier tests met, then as
# many plants as fit.
W=$1; N=~/projects/nanocrick-notes/out/v6/O6; P=$(cat "$N/late/plants-dir.txt")
if [ ! -f "$N/logs/late/baseline.log" ]; then
  "$N/late/run-bins.sh" "$W" "$P/at6-build.log" "$N/logs/late/baseline.log"
  exe=$(grep -o 'Executable tests/standin.rs (.*)' "$P/at6-build.log" | sed 's/.*(\(.*\))/\1/')
  (cd "$W/gym/card-year/oracle" && timeout 120 "$exe" barriers:: --nocapture) > "$N/logs/late/barriers.out" 2>&1
fi
"$N/late/run-plants2.sh" "$W" "$N/logs/late/plants" 400
