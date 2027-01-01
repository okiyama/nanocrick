#!/bin/bash
# held2.sh: as held.sh, and starts nothing after BEFORE (hhmm). Was held.sh NAME LIMIT COMMAND... : one run under the machine lock, its output in logs/NAME.log and its record in logs/turn.txt.
R=/home/julian/Projects/nanocrick-v5; L=/home/julian/Projects/nanocrick-notes/out/v5/P5d/logs
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
name=$1 limit=$2; shift 2
cd "${AT:-$R}" || exit 1
exec 9>>/home/julian/Projects/machine.lock; flock 9
[ "$(date +%H%M)" -lt "${BEFORE:-0810}" ] || { echo "$name not started: the lock came at $(date -Is)" >> $L/turn.txt; exit 75; }
say() { echo "$1 $name $(date -Is) head $(git rev-parse --short=8 HEAD) dirty $(git status --porcelain | wc -l) suspends $(journalctl -b 2>/dev/null | grep -c 'PM: suspend') load $(cut -d' ' -f1 /proc/loadavg)" >> $L/turn.txt; }
say start; s=$SECONDS
timeout "$limit" "$@" > "$L/$name.log" 2>&1 9>&-; r=$?
{ echo "$name exit $r $((SECONDS-s)) s: $(grep -E '^test result' "$L/$name.log" | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored"}')"; } >> $L/turn.txt
say end; tail -3 $L/turn.txt; grep -aE '^test .*FAILED' "$L/$name.log" | sort -u; exit $r
