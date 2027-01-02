#!/bin/bash
# slots.sh LOGNAME ARGS...: feeds cargo test runs of the card year to the shared slots, one at a time.
# Each line of stdin is the arguments of one `cargo test` call (built before with --no-run).
# usage: slots.sh NAME < list ; logs go to ~/projects/nanocrick-v5/target/c5/NAME-<n>.log
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"
export CARGO_BUILD_JOBS=4
W=~/projects/nanocrick-v5; L=$W/target/c5; mkdir -p "$L"; cd "$W" || exit 2
n=0
while IFS= read -r line; do
  [ -z "$line" ] && continue
  n=$((n+1)); log="$L/$1-$n.log"
  { echo "head $(git rev-parse HEAD) status $(git status --porcelain --untracked-files=no | wc -l)"; echo "clock $(tail -1 ~/projects/clock.log)"; echo "cmd cargo test $line"; } > "$log"
  # shellcheck disable=SC2086
  ~/projects/slot.sh timeout 590 cargo test $line >> "$log" 2>&1
  echo "exit $? clock $(tail -1 ~/projects/clock.log)" >> "$log"
done
echo done > "$L/$1.done"
