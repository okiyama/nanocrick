#!/bin/bash
# One lock turn: the plant for the guard of B-107, check over the sets of versions 3 to 5, the card-year leg, settle in release.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
{ cd /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/p && timeout 300 cargo test -p nc-gym-card --test proof-core -- a_command_removes_nothing_before; } > /home/julian/Projects/nanocrick-notes/out/v5/merge4/guard-b107.log 2>&1
cd /home/julian/Projects/nanocrick-v5
B=$PWD/target/debug/card-year
for w in fees expiry limits; do
  d=/tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/$w; echo "=== $w"; timeout 300 $B run --world $w --dir $d | grep -E "^(rules|digest|checked)"; timeout 300 $B compare $d --epochs all; echo "compare exit $?"
  timeout 300 $B check $d > /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/$w.check 2> /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/$w.err; echo "check exit $?"; head -c 1500 /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/$w.check; tail -3 /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/$w.err
done > /home/julian/Projects/nanocrick-notes/out/v5/merge4/check-3-to-5.log 2>&1
d=/tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/limits2; { timeout 300 $B run --world limits --check-invariants --dir $d; echo "run --check-invariants exit $?"; } >> /home/julian/Projects/nanocrick-notes/out/v5/merge4/check-3-to-5.log 2>&1
sed "s|^L=.*|L=/home/julian/Projects/nanocrick-notes/out/v5/merge4|" /home/julian/Projects/nanocrick-notes/out/v5/join/leg0.sh > /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/leg.sh; bash /tmp/claude-1000/s/932045526554/scratchpad/m4.I6r6/leg.sh /home/julian/Projects/nanocrick-v5 leg
