#!/bin/bash
# Everything that runs on the unplanted build of de64dfc0, under the lock
cd /home/julian/Projects/nanocrick-fix-export-inspect; B=/home/julian/Projects/nanocrick-fix-export-inspect/target/insp5/card-year-clean; O=/home/julian/Projects/nanocrick-notes/out/fix-export/inspect5
sha256sum $B > $O/binary.txt; rm -rf target/tmp/i5*; 
cargo test -p nc-gym-card --test proof-core > $O/proof-core.log 2>&1; echo "proof-core exit $?"
bash /home/julian/Projects/nanocrick-notes/out/fix-export/close4/where-written.sh $B target/tmp/i5w $O/where-written.txt > /dev/null 2>&1
mkdir -p target/tmp/i5b; bash /home/julian/Projects/nanocrick-notes/out/fix-export/close4/breaks-commands.sh $B target/tmp/i5b $O/breaks-commands.txt > /dev/null 2>&1
CY=$B bash $O/attacks2.sh > $O/attacks2.txt 2>&1
bash $O/mounts.sh $B target/insp/tpl target/tmp/i5m > $O/mounts.txt 2>&1
for s in 1 2 3 4; do timeout 400 python3 $O/fuzz.py $B target/insp/tpl target/tmp/i5f$s $s 1000 & done > $O/fuzz.txt 2>&1; wait
