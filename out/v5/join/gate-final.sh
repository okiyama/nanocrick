#!/bin/bash
# The nine legs of the gate at the final head, under the machine lock.
s() { echo "$1 $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)" >> /home/julian/Projects/nanocrick-notes/out/v5/join/gate-final.log; }
s start; /home/julian/Projects/nanocrick-notes/tools-27-dec/gate.sh /home/julian/Projects/nanocrick-v5 /home/julian/Projects/nanocrick-notes/out/v5/join/gate >> /home/julian/Projects/nanocrick-notes/out/v5/join/gate-final.log 2>&1; s end
