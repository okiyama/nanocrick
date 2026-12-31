#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd /tmp/claude-1000/s/932045526554/scratchpad/oti-HjCSRN/clone
date; cat /proc/loadavg
timeout 3000 cargo test --offline -p nc-gym-card --lib --test proof-core --test proof-errors --no-fail-fast
echo "rc=$?"; date; cat /proc/loadavg
