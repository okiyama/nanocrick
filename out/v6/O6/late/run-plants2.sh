#!/bin/bash
# run-plants2.sh WORKTREE LOGDIR [FILTER] : runs the built plants of target/plants2 that have not run,
# each program with FILTER (default: every test), and writes LOGDIR/NAME.log. For a slot: it stops
# taking plants after 420 s, and the next run goes on. A plant that has run gets the file DONE.
cd "$1" || exit 2; logs=$2; filter=${3:-}; mkdir -p "$logs"; left=0
for dir in target/plants2/*/; do
  name=$(basename "$dir")
  [ -f "$dir/BUILT" ] || continue
  [ -f "$dir/DONE" ] && continue
  if [ $SECONDS -gt 420 ]; then left=$((left+1)); continue; fi
  log="$logs/$name.log"
  { echo "plant $name, head $(git rev-parse --short HEAD), $(tail -1 ~/projects/clock.log | cut -c1-26)"; cat "$dir/plant.diff"; } > "$log"
  for exe in "$dir"*; do
    [ -x "$exe" ] && [ -f "$exe" ] || continue
    echo "== $(basename "$exe")" >> "$log"
    (cd gym/card-year/oracle && timeout 200 "$OLDPWD/$exe" $filter) >> "$log" 2>&1
  done
  touch "$dir/DONE"; find "$dir" -maxdepth 1 -type f -perm -u+x -delete
  echo "$name: $(grep -c ' \.\.\. FAILED' "$log") red"
done
echo "plants left for the next run: $left"
