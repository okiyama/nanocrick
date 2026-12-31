#!/bin/bash
S=/tmp/claude-1000/s/932045526554/scratchpad/l6; cd /home/julian/Projects/nanocrick-v3
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
R=$S/final; rm -rf $R; mkdir -p $R
[ -z "$(git status --porcelain)" ] || { echo "tree not clean"; git status --short; exit 1; }
H=$(git rev-parse HEAD); H=${H:0:12}; D=$(date -u +%F); echo "revision $H"
stamp() { echo "$(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg) suspends $(journalctl -k -b | grep -c 'PM: suspend') $*"; }
grep -q "doc: PROOF-1110" $S/plants.out || { nice -n 5 python3 $S/runplants.py doc rest >> $S/plants.out 2>&1; stamp "documents again exit $?"; }
stamp suites
bad=0
for scale in fast release; do for s in kills barriers sim power errors matrix invariants oracle determinism engine external; do
  for try in 1 2; do cp gym/card-year/RESULTS.md $R/before.md
    a=$(date +%s); timeout 5400 target/release/card-year attack $s --scale $scale --record > $R/$s-$scale.txt 2>&1; x=$?
    stamp "attack $s --scale $scale exit $x, $(( $(date +%s) - a )) s, try $try"; [ $x = 0 ] && break
    cp $R/$s-$scale.txt $R/$s-$scale.failed-$try.txt; cp $R/before.md gym/card-year/RESULTS.md
  done; [ $x = 0 ] || bad=1
done; done
T=target/card-year; rm -rf $T/final-*
run() { local f=$1; shift; local a=$(date +%s); timeout 3600 target/release/card-year run "$@" > $R/$f.txt 2>&1; local x=$?; echo "[exit $x]" >> $R/$f.txt; stamp "run $* exit $x, $(( $(date +%s) - a )) s, $(grep '^digest' $R/$f.txt)"; [ $x = 0 ] || bad=1; }
run jan3 --rules-version 3 --dir $T/final-jan3
run year2 --world year --dir $T/final-year2
run year3 --world year --rules-version 3 --dir $T/final-year3
run year3k --world year --rules-version 3 --kill-seed 7 --dir $T/final-year3
rm -rf $T/final-*
cp gym/card-year/RESULTS.md $R/RESULTS-as-recorded.md
if [ $bad = 0 ] && python3 $S/record.py $H $D $R; then
  git add gym/card-year/RESULTS.md gym/card-year/README.md && git commit -q -F $S/results-message && stamp "committed $(git rev-parse HEAD)"
else git checkout -q -- gym/card-year/RESULTS.md gym/card-year/README.md; stamp "NOT recorded: a run failed or the record did not fit; the leg runs at $(git rev-parse HEAD)"; fi
stamp leg
timeout 7200 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast > $R/leg.log 2>&1; stamp "leg exit $?"
timeout 1200 cargo test --release -p nc-gym-card --test settle > $R/leg-settle.log 2>&1; stamp "settle exit $?"
