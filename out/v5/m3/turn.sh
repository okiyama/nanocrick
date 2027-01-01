#!/bin/bash
# turn.sh : one turn of the machine lock: the touched tests, settle at release, the README's commands, then the whole leg
# unless it is later than LEG_BEFORE (hhmm). Output in logs/, record in logs/turn.txt. Build with --no-run first.
R=/home/julian/Projects/nanocrick-v5m3; L=$(dirname "$(readlink -f "$0")")/logs
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd $R || exit 1
exec 9>>/home/julian/Projects/machine.lock; flock 9
one() { # NAME LIMIT COMMAND...
  local name=$1 limit=$2 s=$SECONDS r; shift 2
  note() { echo "$1 $name $(date -Is) head $(git rev-parse --short=8 HEAD) dirty $(git status --porcelain | wc -l) suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1 /proc/loadavg)" >> $L/turn.txt; }
  note start; timeout "$limit" "$@" > $L/$name.log 2>&1 9>&-; r=$?
  echo "$name exit $r $((SECONDS-s)) s: $(grep -aE '^test result' $L/$name.log | awk '{p+=$4; f+=$6; i+=$8} END {print p+0" passed, "f+0" failed, "i+0" ignored"}')" >> $L/turn.txt; note end
}
late() { [ "$(date +%H%M)" -ge "$1" ] && echo "$2 not started, $(date -Is)" >> $L/turn.txt; }
late "${BEFORE:-0820}" touched && exit 75
one touched-lib 600 cargo test -p nc-gym-card --lib --no-fail-fast -- proof::measure proof::kills
one touched 900 cargo test -p nc-gym-card --no-fail-fast --test proof-measure --test proof-matrix --test proof-evidence
one settle 300 cargo test --release -p nc-gym-card --test settle
one demo 120 bash $L/../demo.sh
late "${LEG_BEFORE:-0816}" leg && exit 75
one leg 1500 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast
