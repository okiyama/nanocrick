#!/bin/bash
cd /home/julian/Projects/nanocrick-v5a; r=0
for scale in fast release; do for suite in invariants oracle kills matrix determinism; do
  s=$(date +%s.%N); target/release/card-year attack $suite --scale $scale > /home/julian/Projects/nanocrick-notes/out/v5/m2/logs/$suite-$scale.log 2>&1; x=$?
  echo "$suite $scale: exit $x, $(echo "$(date +%s.%N) - $s" | bc) s; $(grep -m1 '^suite' ../nanocrick-notes/out/v5/m2/logs/$suite-$scale.log); $(grep -m1 'cases:' ../nanocrick-notes/out/v5/m2/logs/$suite-$scale.log)"; [ $x = 0 ] || r=1
done; done; exit $r
