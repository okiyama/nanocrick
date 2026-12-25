#!/bin/bash
# After the lane's targets have passed on the committed sources: plant, build, run each plant on the export and link tests, restore.
W=/home/claude/nc/wt/fix-export; O=/home/claude/nc/out/fix-export/close2; R=$O/plants4-result.txt; B=$O/plants-build.log
until grep -q "^exit" $O/full.log; do sleep 3; done
cd $W && test -z "$(git status --short)" || { echo "tree not clean" > $R; exit 1; }
python3 $O/plants4.py $W && /home/claude/nc/bin/nc-cargo test -p nc-gym-card --test proof-core --no-run > $B 2>&1
T=$W/$(grep -o 'target/debug/deps/proof_core-[0-9a-f]*' $B | tail -1)
git checkout -- gym/card-year/src
cd gym/card-year; : > $R
for p in none up-ignored by-path links-8 links-41 kill-to-come resolved-only links-not-listed ends-only fails-open lookup-fails-open spared-by-link never-spared dir-way-ignored control; do
  NC_PLANT=$p timeout 300 $T export_ link > $O/p.log 2>&1; c=$?
  echo "$p: exit $c; $(grep -aE '^test .*FAILED' $O/p.log | sed 's/^test files:://; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')" >> $R
done; echo done >> $R
