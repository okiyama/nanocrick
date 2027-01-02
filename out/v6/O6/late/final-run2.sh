#!/bin/bash
# final-run2.sh : the oracle's whole suite with the machine alone, from a clean build, at the head of
# the second agent. Start it only when no plant is being built: the plant builder keeps its copy of the
# sources under target/.
cd ~/projects/nanocrick-v6-oracle || exit 2
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
log=~/projects/nanocrick-notes/out/v6/O6/logs/final-exclusive-2.log
{ echo "head $(git rev-parse HEAD)"; echo "git status --short: $(git status --short | wc -l) lines"; git status --short; } > "$log"
cargo clean >> "$log" 2>&1
nice -n 10 cargo test -p nc-gym-card-oracle --no-run >> "$log" 2>&1 || { echo "BUILD FAILED" >> "$log"; exit 1; }
echo "waiting for the machine since $(date +%FT%T)" >> "$log"
flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash -c '
  echo "alone from $(date +%FT%T); clock: $(tail -1 ~/projects/clock.log)"
  cargo test -p nc-gym-card-oracle 2>&1
  echo "exit $?; ended $(date +%FT%T); clock: $(tail -1 ~/projects/clock.log)"' >> "$log" 2>&1
grep -E "^test result" "$log" | awk '{p+=$4; f+=$6; n++} END {print "TOTAL: "n" programs, "p" passed, "f" failed"}' >> "$log"
