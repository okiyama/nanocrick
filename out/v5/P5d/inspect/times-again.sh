#!/bin/bash
# times-again.sh: times.sh once more, after the trial, on the clean tree again (built again), to compare under the same load.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
cd $S/repo/gym/card-year || exit 1
BIN=$(ls -t $S/repo/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
run() {
  echo "head $(git -C $S/repo rev-parse HEAD), status lines $(git -C $S/repo status --short | wc -l), binary $BIN"
  echo "clock before: $(tail -n 1 ~/projects/clock.log)"; echo "uptime before $(cut -d' ' -f1 /proc/uptime)"
  RUSTC_BOOTSTRAP=1 timeout 900 $BIN -Z unstable-options --report-time
  echo "exit $?"; echo "uptime after $(cut -d' ' -f1 /proc/uptime)"; echo "clock after: $(tail -n 1 ~/projects/clock.log)"
}
export -f run; export S BIN
flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash -c run > $I/times-again.log 2>&1
