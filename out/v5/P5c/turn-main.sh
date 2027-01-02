#!/bin/bash
# turn-main.sh mutants|plants|memory|leg : one turn under the machine lock on the main PC; logs under target/ of the lane's worktree.
# Run as: flock ~/projects/turnstile.lock flock ~/projects/machine.lock timeout 3h turn-main.sh WHAT (every turn here needs the machine alone)
N=/home/julian/projects/nanocrick-notes/out/v5/P5c; R=/home/julian/projects/nanocrick-v5-suites; S=$(cat $N/scratch-dir.txt)
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
L=$R/target; cd $R || exit 1
up() { cut -d' ' -f1 /proc/uptime; }
run() { # NAME COMMAND...
  local n=$1 a r; shift; a=$(up)
  echo "start $n $(date -Is) head $(git rev-parse --short=8 HEAD) dirty $(git status --porcelain | wc -l) load $(cut -d' ' -f1-3 /proc/loadavg) $(rustc --version)"
  "$@" > $L/$n.log 2>&1; r=$?
  echo "end   $n $(date -Is) exit $r, $(echo "$(up) - $a" | bc) s of uptime, load $(cut -d' ' -f1-3 /proc/loadavg); $(grep -E '^test result' $L/$n.log | awk '{p+=$4; f+=$6; i+=$8} END {print p+0" passed, "f+0" failed, "i+0" ignored"}')"
}
suites() { for s in fast release; do for k in kills matrix determinism; do run suite-$k-$s cargo run -q --release -p nc-gym-card --bin card-year -- attack $k --scale $s; done; done; }
case $1 in
mutants)
  run pre python3 $N/pre.py $S/w $S/t run
  run mutants cargo test -p nc-gym-card --test proof-evidence -- --ignored --exact mutants::the_mutants_of_rules_version_5_are_killed --nocapture
  suites ;;
plants)
  export CARGO_TARGET_DIR=$S/pt; cd $S/p; run plants python3 $N/plants.py $S/p run ;;
memory) # what the killed run says on M-LIMIT-MEMORY; the program stands in the place the test binary names
  cp $S/t/bins/M-LIMIT-MEMORY $S/t/debug/card-year; cd $S/w/gym/card-year
  run memory $S/t/bins/test-proof-kill --exact a_run_killed_around_a_count_and_its_reset_refuses_and_approves_as_without_a_kill_and_equals_the_oracle ;;
leg)
  run leg cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast
  run settle cargo test --release -p nc-gym-card --test settle
  suites ;;
esac >> $L/turn.txt 2>&1
