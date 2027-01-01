#!/bin/bash
# Red tests against the stubs, the same tests against the code, then the suite at two scales. Run by held.sh.
P=/tmp/claude-1000/s/932045526554/scratchpad/p5d.wiya; L=/home/julian/Projects/nanocrick-notes/out/v5/P5d/logs; n=${1:-1}
(cd $P/runB && timeout 900 cargo test -p nc-gym-card --no-fail-fast --test proof-change --test proof-evidence -- comparison:: judged:: year:: tiers::) > $L/redB$n.log 2>&1
(cd $P/runC && timeout 1800 cargo test -p nc-gym-card --no-fail-fast --test proof-change) > $L/greenA$n.log 2>&1
(cd $P/runC && timeout 900 cargo test -p nc-gym-card --no-fail-fast --test proof-evidence --test proof-core) > $L/greenB$n.log 2>&1
mkdir -p $P/suite; cd $P/suite
for s in fast release; do /usr/bin/time -v timeout 1200 $P/runC/target/release/card-year attack change --scale $s > $L/suite-$s$n.log 2>&1; echo "exit $?" >> $L/suite-$s$n.log; done
grep -h "^test result" $L/redB$n.log $L/greenA$n.log $L/greenB$n.log
