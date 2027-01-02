#!/bin/bash
# batch.sh DIR NAME [ENV=VALUE ...] < list : one short batch of named tests of the card year in ONE shared slot.
# DIR is a clone or worktree that was built before (cargo test --no-run). Each line of the list is
#   <lib|test target> <filter words for the test program...>
# The log goes to DIR/../logs/NAME.log for a scratch clone, or DIR/target/c5/NAME.log for the worktree.
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"
export CARGO_BUILD_JOBS=4
D="$1"; N="$2"; shift 2
case "$D" in */nanocrick-v5) L="$D/target/c5";; *) L="$D/../logs";; esac
mkdir -p "$L"; cd "$D" || exit 2
job="$L/$N.job"; { echo "cd '$D'"; echo "echo \"head \$(git rev-parse HEAD) changed \$(git status --porcelain --untracked-files=no | wc -l) env $*\""; echo "echo \"clock \$(tail -1 ~/projects/clock.log)\""
  while read -r target rest; do [ -z "$target" ] && continue
    if [ "$target" = lib ]; then t="--lib"; else t="--test $target"; fi
    echo "echo '=== $target $rest'"; echo "env $* cargo test -p nc-gym-card $t -- $rest 2>&1 | grep -v -E '^test .* \.\.\. ok$|^\s*(Compiling|Finished|Running)|^$'"
  done; echo "echo \"clock \$(tail -1 ~/projects/clock.log)\""; } > "$job"
~/projects/slot.sh timeout 590 bash "$job" > "$L/$N.log" 2>&1
echo "batch exit $?" >> "$L/$N.log"
