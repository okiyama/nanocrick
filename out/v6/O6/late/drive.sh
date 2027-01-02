#!/bin/bash
# drive.sh WORKTREE : feeds the shared slots one turn at a time until every built plant has run.
W=$1; N=~/projects/nanocrick-notes/out/v6/O6
while :; do
  todo=0; for d in "$(cat "$N/late/plants-dir.txt")"/*/; do [ -f "$d/BUILT" ] && [ -f "$d/RUN" ] && [ ! -f "$d/DONE" ] && todo=$((todo+1)); done
  [ $todo = 0 ] && [ -f "$N/logs/late/baseline.log" ] && break
  ~/projects/slot.sh timeout 570 "$N/late/slot-job.sh" "$W" >> "$W/target/drive.out" 2>&1
  echo "turn ended $(date +%T), $todo plants were to do" >> "$W/target/drive.out"
done
echo "all done $(date +%T)" >> "$W/target/drive.out"
