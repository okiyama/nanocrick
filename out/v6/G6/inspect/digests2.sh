#!/bin/bash
# Both digest tables at the head, each in a directory of its own, to be run with the machine alone. digests2.sh CLONE LOGDIR
T=~/projects/nanocrick-notes/tools-main-pc; W=$1; L=$2
for t in v5 v4; do
  rm -rf "$W/target/move"
  { echo "== table $t"; tail -1 ~/projects/clock.log; } >> "$L/digests-$t.log"
  bash $T/digests.sh "$W" "$T/digests-$t.table" >> "$L/digests-$t.log" 2>&1; echo "== exit $?" >> "$L/digests-$t.log"
  tail -1 ~/projects/clock.log >> "$L/digests-$t.log"
  cp "$W/target/move/digests.txt" "$L/digests-$t.txt"
done
rm -rf "$W/target/move"
echo "== DIGESTS DONE" >> "$L/digests-v4.log"
