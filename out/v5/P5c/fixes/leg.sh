#!/bin/bash
# leg.sh touched|leg : the test programs touched, or the whole card-year leg and release settle. Run with the machine alone:
#   flock ~/projects/turnstile.lock flock ~/projects/machine.lock timeout 2h leg.sh WHAT
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
L=~/projects/nanocrick-notes/out/v5/P5c/logs/main-pc/fixes; cd ~/projects/nanocrick-v5-suites || exit 1
state() { echo "$1 $(date -Is) head $(git rev-parse HEAD) status [$(git status --short)] load $(cut -d' ' -f1-3 /proc/loadavg)"; echo "  clock: $(tail -1 ~/projects/clock.log)"; }
run() { local n=$1 r; shift; state "start $n"; "$@" > $L/$n.log 2>&1; r=$?; state "end $n exit $r"
  grep -E '^test result' $L/$n.log | awk '{p+=$4; f+=$6; i+=$8} END {print "  "p+0" passed, "f+0" failed, "i+0" ignored"}'; }
case $1 in
touched)
  run lib-proof cargo test -p nc-gym-card --lib proof::
  for t in alloc proof-matrix proof-kill proof-evidence; do run $t cargo test -p nc-gym-card --test $t; done ;;
leg)
  cargo clean >> $L/clean.log 2>&1
  run leg cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast
  run settle cargo test --release -p nc-gym-card --test settle ;;
esac >> $L/turn.txt 2>&1
