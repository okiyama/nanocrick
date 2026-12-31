#!/bin/bash
S=/tmp/claude-1000/s/932045526554/scratchpad/l6
exec >> $S/turn2.log 2>&1
echo "== lock had $(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg)"
for i in $(seq 30); do [ -x $S/turn2-work.sh ] && break; sleep 10; done
[ -x $S/turn2-work.sh ] || { echo "nothing ready, lock given back $(date -Is)"; exit 3; }
$S/turn2-work.sh
echo "== end $(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg)"
