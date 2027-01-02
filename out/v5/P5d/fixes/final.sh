#!/bin/bash
# final.sh: the whole leg of the card year, release `settle`, and the suite at `fast` and `release`, each with the machine
# alone, from the worktree. The head, the state of the tree and the clock stand in each log and in turn.txt.
W=~/projects/nanocrick-v5-change; export F=~/projects/nanocrick-notes/out/v5/P5d/fixes W
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
one() { # one NAME LIMIT DIR COMMAND...
  local name=$1 limit=$2 dir=$3 s r; shift 3; cd $dir
  say() { echo "$1 $name $(date -Is) head $(git -C $W rev-parse HEAD) status [$(git -C $W status --short | tr '\n' ';')] load $(cut -d' ' -f1-3 /proc/loadavg) clock $(tail -n 1 ~/projects/clock.log)" | tee -a $F/turn.txt; }
  { say start; s=$(cut -d' ' -f1 /proc/uptime); timeout $limit "$@"; r=$?; echo "exit $r after $(echo "$(cut -d' ' -f1 /proc/uptime) - $s" | bc) s" | tee -a $F/turn.txt; say end; } > $F/$name.log 2>&1
}
export -f one; L="flock $HOME/projects/turnstile.lock flock $HOME/projects/machine.lock"
$L bash -c 'one leg 3000 $W cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast; one leg-settle 600 $W cargo test --release -p nc-gym-card --test settle'
D=~/projects/cy-scratch/fixchange.QBJc/suite; mkdir -p $D; export D
$L bash -c 'for s in fast release; do one suite-$s 590 $D $W/target/release/card-year attack change --scale $s; done'
