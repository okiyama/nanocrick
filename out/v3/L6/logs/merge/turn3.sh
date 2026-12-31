#!/bin/bash
# January at version 3 against the oracle, one sentence for it, then the tests that read the two pages.
S=/tmp/claude-1000/s/932045526554/scratchpad/l6; W=/home/julian/Projects/nanocrick-card-year; R=/home/julian/Projects/nanocrick-notes/out/v3/L6/logs/merge; mkdir -p $R
exec >> $R/turn3.log 2>&1
cd $W; export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
stamp() { echo "$(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg) suspends $(journalctl -k -b | grep -c 'PM: suspend') $*"; }
stamp "lock had"
[ -z "$(git status --porcelain)" ] && [ "$(git branch --show-current)" = cc/card-year-v3 ] || { stamp "tree not as expected"; git status --short --branch; exit 1; }
H=$(git rev-parse HEAD); D=$S/jan3; rm -rf $D; ok=1
run() { local f=$1; shift; { echo "\$ card-year $*"; timeout 1500 target/release/card-year "$@"; local x=$?; echo "[exit $x]"; } > $R/$f.txt 2>&1; stamp "card-year $* $(tail -1 $R/$f.txt) $(grep '^digest' $R/$f.txt)"; [ "$(tail -1 $R/$f.txt)" = "[exit 0]" ] || ok=0; }
run jan3-run run --rules-version 3 --dir $D
run jan3-compare compare $D --epochs all
run jan3-check check $D
grep -q '^digest *110d6ff54f686d66921d06c84b6638b2b74c3ad98d8e7d02a921985d74adf46d' $R/jan3-run.txt || ok=0
grep -q '^epochs compared: 32 ' $R/jan3-compare.txt && grep -q '^egress and dead letters are equal' $R/jan3-compare.txt || ok=0
if [ $ok = 1 ]; then
  python3 - ${H:0:12} <<'P' && git add gym/card-year/RESULTS.md && git commit -q -F $S/jan_message && stamp "committed $(git rev-parse HEAD)"
import sys
p='gym/card-year/RESULTS.md'; t=open(p).read()
a='No suite compares a year at version 3 with the oracle at every savepoint.\n'; assert t.count(a)==1
t=t.replace(a,a[:-1]+f' No suite runs January at version 3 either; `card-year compare --epochs all` held a run of it at `{sys.argv[1]}` against the oracle, and all 32 savepoints and both output files were equal.\n')
open(p,'w').write(t)
P
else stamp "JANUARY FAILED, nothing written"; fi
rm -rf $D
for try in 1 2; do
  timeout 3600 cargo test -p nc-gym-card --test proof-core --test proof-evidence --test proof-matrix --test proof-measure --no-fail-fast > $R/tests-$try.log 2>&1; x=$?
  stamp "tests exit $x, try $try, head $(git rev-parse --short=12 HEAD): $(grep '^test result' $R/tests-$try.log | tr '\n' ' ')"; [ $x = 0 ] && break
done
stamp end
