#!/bin/bash
# suite.sh SCALE: runs `card-year attack change --scale SCALE` of the inspector's clean clone with the machine alone.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
scale=$1; W=$S/suite-$scale; rm -rf "$W"; mkdir -p "$W"; cd "$W" || exit 1
run() {
  echo "head $(git -C $S/repo rev-parse HEAD), status lines $(git -C $S/repo status --short | wc -l)"
  echo "binary sha256 $(sha256sum $S/repo/target/release/card-year | cut -c1-64)"
  echo "clock before: $(tail -n 1 ~/projects/clock.log)"
  echo "uptime before $(cut -d' ' -f1 /proc/uptime)"
  timeout ${LIMIT:-900} $S/repo/target/release/card-year attack change --scale $scale
  echo "exit $?"
  echo "uptime after $(cut -d' ' -f1 /proc/uptime)"
  echo "clock after: $(tail -n 1 ~/projects/clock.log)"
}
export -f run; export S scale
flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash -c run > $I/suite-$scale.log 2>&1
