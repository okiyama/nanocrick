#!/bin/bash
# The plants on the export and link tests, then the fuzz on the clean and on the planted binary. Under the lock.
cd /home/julian/Projects/nanocrick-fix-export-inspect; O=/home/julian/Projects/nanocrick-notes/out/fix-export/inspect5; T=/home/julian/Projects/nanocrick-fix-export-inspect/$(grep -ao 'target/debug/[^ )]*/proof_core-[0-9a-f]*' target/insp5/pbuild.log | tail -1)
(cd gym/card-year; for p in none spared-always spared-below-passed dir-links-dropped never-spared up-ignored resolved-only by-path control manifest-ignored; do
 NC_PLANT=$p timeout 300 "$T" export_ link > /home/julian/Projects/nanocrick-fix-export-inspect/target/insp5/p-$p.log 2>&1; c=$?
 echo "$p: exit $c; $(grep -aE '^test .* FAILED' /home/julian/Projects/nanocrick-fix-export-inspect/target/insp5/p-$p.log | sed 's/^test files:://; s/ \.\.\. FAILED//' | tr '\n' ' ')"; done) > $O/plants.txt
for s in 11 12 13 14 15 16; do timeout 500 python3 $O/fuzz.py target/insp5/card-year-clean target/insp/tpl target/tmp/i5f$s $s 1500 & done > $O/fuzz.txt 2>&1; wait
for p in up-ignored links-not-listed ends-only; do echo "plant $p"; NC_PLANT=$p timeout 300 python3 $O/fuzz.py target/insp5/card-year-planted target/insp/tpl target/tmp/i5p 11 1000; done > $O/fuzz-planted.txt 2>&1
