#!/bin/bash
# Turn B, in the clone r: the suites at release recorded, the runs of version 4, the timing of the look.
S=/home/julian/Projects/nanocrick-notes/out/v4/step4; R=$S/logs/final; rm -rf $R; mkdir -p $R
B=target/release/card-year; D=target/card-year
stamp() { echo "$(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg) suspends $(journalctl -b 2>/dev/null | grep -c 'PM: suspend') $*"; }
bad=0
for s in kills matrix determinism oracle invariants; do a=$(date +%s.%N)
  timeout 1200 $B attack $s --scale release --record > $R/$s.txt 2>&1; x=$?; [ $x = 0 ] || bad=1
  stamp "attack $s exit $x $(python3 -c "import time;print(round(time.time()-$a,1))") s"; done
run() { f=$1; shift; a=$(date +%s); timeout 3600 $B run "$@" > $R/$f.txt 2>&1; x=$?; echo "[exit $x]" >> $R/$f.txt; [ $x = 0 ] || bad=1; stamp "run $* exit $x $(( $(date +%s)-a )) s $(grep '^digest' $R/$f.txt)"; }
rm -rf $D/b-*
run expiry --world expiry --dir $D/b-expiry
run jan4 --rules-version 4 --dir $D/b-jan4
run year4 --world year --rules-version 4 --dir $D/b-year4
run year4k --world year --rules-version 4 --kill-seed 7 --dir $D/b-year4
for d in jan4 year4; do a=$(date +%s); timeout 3600 $B compare $D/b-$d --epochs all > $R/compare-$d.txt 2>&1; x=$?; [ $x = 0 ] || bad=1; stamp "compare $d exit $x $(( $(date +%s)-a )) s"; done
timeout 600 $B check $D/b-year4 > $R/check-year4.txt 2>&1; stamp "check year4 exit $?"
rm -rf $D/b-*
stamp look; timeout 7200 cargo test --release -p nc-gym-card --test proof-measure -- --ignored --exact scale_long_the_settlement_steps_of_the_year_are_timed_without_and_with_the_look_at_every_approval --nocapture > $R/look.txt 2>&1; x=$?; [ $x = 0 ] || bad=1; stamp "look exit $x"
cp gym/card-year/RESULTS.md $R/RESULTS.md; exit $bad
