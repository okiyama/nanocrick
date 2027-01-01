#!/bin/bash
r=0
/home/julian/Projects/nanocrick-notes/out/v5/P5a/green2.sh || r=1
echo "=== runs"; /home/julian/Projects/nanocrick-notes/out/v5/P5a/runs.sh /tmp/claude-1000/s/932045526554/scratchpad/p5a_runs > /home/julian/Projects/nanocrick-notes/out/v5/P5a/logs/runs.log 2>&1 || r=1
echo "=== plants"; (cd /tmp/claude-1000/s/932045526554/scratchpad/p5a_plants && python3 /home/julian/Projects/nanocrick-notes/out/v5/P5a/plants5.py /tmp/claude-1000/s/932045526554/scratchpad/p5a_plants run) > /home/julian/Projects/nanocrick-notes/out/v5/P5a/logs/plants.log 2>&1 || r=1
exit $r
