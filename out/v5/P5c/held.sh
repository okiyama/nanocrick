#!/bin/bash
# held.sh NAME LIMIT COMMAND... : one run under the machine lock, its output in logs/NAME.log and its record in logs/turn.txt.
R=/home/julian/projects/nanocrick-v5-suites; L=/home/julian/projects/nanocrick-notes/out/v5/P5c/logs
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
name=$1 limit=$2; shift 2
cd "${AT:-$R}" || exit 1
exec 9>>/home/julian/projects/machine.lock; flock 9
say() { echo "$1 $name $(date -Is) head $(git rev-parse --short=8 HEAD) dirty $(git status --porcelain | wc -l) suspends $(journalctl -k 2>/dev/null | grep -c 'PM: suspend') load $(cut -d' ' -f1 /proc/loadavg)" >> $L/turn.txt; }
say start; s=$SECONDS
timeout "$limit" "$@" > "$L/$name.log" 2>&1 9>&-; r=$?
{ echo "$name exit $r $((SECONDS-s)) s: $(grep -E '^test result' "$L/$name.log" | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored"}')"; } >> $L/turn.txt
say end; tail -3 $L/turn.txt; grep -aE '^test .*FAILED' "$L/$name.log" | sort -u; exit $r
