#!/bin/bash
# plants, then the four suites at fast and three at release, then the lives of F0-aimed. Under the lock.
export PATH="$HOME/.cargo/bin:$PATH"
sus(){ journalctl -k | grep -c 'PM: suspend'; }
echo "start $(date) suspends $(sus)"
mkdir -p /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/work && cd /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/work
R=/tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/card-year-release
for a in "kills fast" "matrix fast" "determinism fast" "oracle fast" "kills release" "matrix release" "determinism release"; do set -- $a
 t=$(date +%s); timeout 900 $R attack $1 --scale $2 > /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/attack-$1-$2.log 2>&1; echo "attack $1 $2 exit $? $(($(date +%s)-t)) s suspends $(sus)"; done
timeout 200 $R attack kills --scale fast --case F0-aimed > /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/attack-F0-aimed.log 2>&1; echo "F0-aimed exit $?"
find . -maxdepth 6 -path '*F0*' | head -60 > /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/f0-files.txt
echo "plants start $(date) suspends $(sus)"
timeout 5400 python3 /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/plants_inspector.py run /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e "" $(cat /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/muts) > /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/plants-run.log 2>&1; echo "plants exit $?"
echo "end $(date) suspends $(sus)"
