#!/bin/bash
# The whole card-year leg and the release settle run on the merged head, under the machine lock.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd "${1:-/tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/merged}" || exit 1
L=/home/julian/Projects/nanocrick-notes/out/v5/join
N=${2:-leg0}
{ git log --oneline -1; git status --short | head; echo "start $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)"; } > $L/$N.log
timeout 3600 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast >> $L/$N.log 2>&1; echo "exit $?" >> $L/$N.log
echo "middle $(date '+%F %T') load $(cut -d' ' -f1-3 /proc/loadavg)" >> $L/$N.log
timeout 1800 cargo test --release -p nc-gym-card --test settle > $L/$N-settle.log 2>&1; echo "exit $?" >> $L/$N-settle.log
echo "end $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)" >> $L/$N.log
