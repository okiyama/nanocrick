#!/bin/bash
# turn2.sh : after the second merge (791b015f): proof-matrix alone, one turn of the lock. Nothing starts at or after BEFORE (hhmm).
R=/home/julian/Projects/nanocrick-v5m3; L=$(dirname "$(readlink -f "$0")")/logs
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd $R || exit 1
exec 9>>/home/julian/Projects/machine.lock; flock 9
[ "$(date +%H%M)" -ge "${BEFORE:-0836}" ] && { echo "matrix2 not started, $(date -Is)" >> $L/turn.txt; exit 75; }
note() { echo "$1 matrix2 $(date -Is) head $(git rev-parse --short=8 HEAD) dirty $(git status --porcelain | wc -l) suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1 /proc/loadavg)" >> $L/turn.txt; }
note start; timeout 240 cargo test -p nc-gym-card --test proof-matrix > $L/matrix2.log 2>&1 9>&-; r=$?
echo "matrix2 exit $r: $(grep -a '^test result' $L/matrix2.log)" >> $L/turn.txt; note end
