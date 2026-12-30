#!/bin/bash
# One lock hold in the scratch clone run/: whatever next.sh says when the lock is had. $1 = log name.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
S=/tmp/claude-1000/s/932045526554/scratchpad/join.3XiF
L=/home/julian/Projects/nanocrick-notes/out/v5/join/$1.log
cd $S/run || exit 1
{ git log --oneline -1; echo "start $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)"; } > $L
timeout 5000 bash $S/next.sh >> $L 2>&1
echo "end $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)" >> $L
