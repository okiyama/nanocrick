#!/bin/bash
bad=0
for s in fast release; do for x in kills matrix determinism oracle invariants; do t=$EPOCHREALTIME; echo "== $x $s"; target/release/card-year attack $x --scale $s; r=$?; [ $r = 0 ] || bad=1; echo "exit $r after $(awk -v a=$t -v b=$EPOCHREALTIME 'BEGIN{printf "%.1f",b-a}') s, load $(cut -d' ' -f1 /proc/loadavg)"; done; done
echo "bad $bad"; exit $bad
