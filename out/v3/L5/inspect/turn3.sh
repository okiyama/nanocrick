#!/bin/bash
echo "start $(date) suspends $(journalctl -k | grep -c 'PM: suspend')"
/tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/card-year-release report statements /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/work/target/tmp/attack-oracle/edge-F0 > /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/f0-statements.txt 2>&1; echo "report exit $?"
/tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/card-year-release export /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/work/target/tmp/attack-oracle/edge-F0 --out /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e/f0.bin; echo "export exit $?"
timeout 1200 python3 /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/plants_inspector.py run /tmp/claude-1000/s/932045526554/scratchpad/insp.TC8Y9e A2b,D6,D7,D8,D9,D10 > /home/julian/Projects/nanocrick-notes/out/v3/L5/inspect/plants-run-3.log 2>&1; echo "plants exit $?"
echo "end $(date) suspends $(journalctl -k | grep -c 'PM: suspend')"
