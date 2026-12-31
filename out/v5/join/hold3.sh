#!/bin/bash
# Plants of the follow-up; if the control is green, the card-year leg and the release settle.
timeout 1500 python3 /home/julian/Projects/nanocrick-notes/out/v5/join/plants-3.py run /tmp/claude-1000/s/932045526554/scratchpad/join2.BVMd > /home/julian/Projects/nanocrick-notes/out/v5/join/plants-3.log 2>&1
grep -q '^C0.*GREEN' /home/julian/Projects/nanocrick-notes/out/v5/join/plants-3.log && /home/julian/Projects/nanocrick-notes/out/v5/join/leg0.sh /home/julian/Projects/nanocrick-v5 leg-after-inspection
