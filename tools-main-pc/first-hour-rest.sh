#!/usr/bin/env bash
# The rest of the first hour of out/handoff/RETEST.md, after the version 4 digest runs (whose process id is $1):
# the whole gate at main's head, the tools seen at work, the version 5 digest rows, and the gate from leg 7 at cc/v5.
set -u
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"
N="$HOME/projects/nanocrick-notes"; V4="$HOME/projects/nanocrick-retest-v4"; V5="$HOME/projects/nanocrick-retest-v5"
while kill -0 "$1" 2>/dev/null; do sleep 5; done
"$N/tools-27-dec/gate.sh" "$V4" "$V4/target/move/gate"; echo "gate v4 exit $?"
( cd "$V4" && cargo test -p nc-layout --test driver -- --nocapture > target/move/layout-nocapture.log 2>&1; echo "layout nocapture exit $?" )
"$N/tools-main-pc/digests.sh" "$V5" "$N/tools-main-pc/digests-v5.table" > /dev/null; echo "digests v5 exit $?"
"$N/tools-27-dec/gate.sh" "$V5" "$V5/target/move/gate" 7; echo "gate v5 from leg 7 exit $?"
