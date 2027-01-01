#!/bin/bash
# held.sh NAME LIMIT COMMAND... : one run, its output in main-pc/NAME.log and its record in main-pc/turn.txt. The caller takes the slot or the machine (RULES-main-pc.md).
# AT is the directory of the run. The seconds come from /proc/uptime, which a step of the wall clock does not touch.
L=/home/julian/projects/nanocrick-notes/out/v5/P5d/main-pc
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
name=$1 limit=$2; shift 2
cd "${AT:-/home/julian/projects/nanocrick-v5-change}" || exit 1
up() { cut -d' ' -f1 /proc/uptime; }
say() { echo "$1 $name $(date -Is) up $(up) head $(git rev-parse --short=8 HEAD 2>/dev/null) dirty $(git status --porcelain 2>/dev/null | wc -l) load $(cut -d' ' -f1-3 /proc/loadavg) | clock: $(tail -1 /home/julian/projects/clock.log)" >> $L/turn.txt; }
say start; s=$(up)
timeout "$limit" "$@" > "$L/$name.log" 2>&1; r=$?
echo "$name exit $r $(echo "$(up) - $s" | bc 2>/dev/null || python3 -c "print(round($(up)-$s,2))") s: $(grep -aE '^test result' "$L/$name.log" | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored"}')" >> $L/turn.txt
say end; tail -3 $L/turn.txt; grep -aE '^test .*FAILED' "$L/$name.log" | sort -u; exit $r
