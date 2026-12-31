#!/bin/bash
S=/tmp/claude-1000/s/932045526554/scratchpad/l6
exec > $S/turn1.log 2>&1
echo "start $(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg)"
nice -n 5 python3 $S/runplants.py > $S/plants.out 2>&1; echo "plants exit $?"
echo "plants done $(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg)"
[ -x $S/turn1b.sh ] && $S/turn1b.sh
echo "end $(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg)"
