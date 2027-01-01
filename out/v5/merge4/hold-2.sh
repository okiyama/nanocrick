#!/bin/bash
# Second lock turn: the five corrected tests, and if they pass the whole leg again.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd /home/julian/Projects/nanocrick-v5
{ timeout 300 cargo test -p nc-gym-card --lib -- both_programs_accept_and_refuse; timeout 600 cargo test -p nc-gym-card --test proof-core -- a_hold_flag_below_version_4 the_usage_text_names a_fee_flag_ the_refusal_of_a_rules_version; } > /home/julian/Projects/nanocrick-notes/out/v5/merge4/five.log 2>&1
grep -q "FAILED\|^error" /home/julian/Projects/nanocrick-notes/out/v5/merge4/five.log || bash /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/leg.sh $PWD leg
