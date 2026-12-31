#!/bin/bash
# One hold of the machine lock: plants, whole leg, release settlement test.
R=/home/julian/Projects/nanocrick-v4; W=/tmp/claude-1000/s/932045526554/scratchpad/step0.EZFS; O=/home/julian/Projects/nanocrick-notes/out/v4/step0b
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
L=$O/logs; T=$L/turn.txt
n() { journalctl -b 2>/dev/null | grep -cE "suspend (entry|exit)"; }
say() { echo "$1 $(date -Is) head $(git -C $R rev-parse --short=8 HEAD) dirty $(git -C $R status --porcelain | wc -l) suspends $(n) load $(cut -d' ' -f1 /proc/loadavg)" >> $T; }
run() { # name, limit in seconds, command...
  name=$1 limit=$2; shift 2; say "start $name"; s=$SECONDS
  timeout $limit "$@" > $L/$name.log 2>&1; r=$?
  echo "$name exit $r $((SECONDS-s)) s: $(grep -E '^test result' $L/$name.log | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored"}')" >> $T
  grep -E '^test .*FAILED|^failed: ' $L/$name.log | sort -u | head -20 >> $T
  say "end $name"; return $r; }
cd $R || exit 1
run plants 1800 nice -n 5 python3 $O/plants.py $W/plant0b run
run leg 7200 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast
run settle-release 1200 cargo test --release -p nc-gym-card --test settle
echo done >> $T
