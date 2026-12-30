#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
{ echo "start $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend')"; cd /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/run; git log --oneline -1
timeout 900 cargo test -p nc-gym-card --test proof-core --no-fail-fast; echo "exit $?"
timeout 1500 python3 /home/julian/Projects/nanocrick-notes/out/v5/join/plants-2.py run /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/plants /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/plant-bins2; echo "end $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend')"; } > /home/julian/Projects/nanocrick-notes/out/v5/join/hold2.log 2>&1
