#!/bin/bash
# run-plants2.sh WORKTREE LOGDIR [SECONDS_LEFT] : runs the built plants of target/plants2 that have not
# run. Each plant runs what its file RUN names: lines "program filter...", the tests of that program
# whose names contain one of the filters. Writes LOGDIR/NAME.log. For a slot: it takes no further plant
# after SECONDS_LEFT (default 420), and the next run goes on. A plant that has run gets the file DONE
# and loses its programs.
cd "$1" || exit 2; W=$PWD; logs=$2; budget=${3:-420}; mkdir -p "$logs"; left=0; ran=0
P=$(cat "$(dirname "$0")/plants-dir.txt")
for dir in "$P"/*/; do
  name=$(basename "$dir")
  [ -f "$dir/BUILT" ] && [ -f "$dir/RUN" ] || continue
  [ -f "$dir/DONE" ] && continue
  if [ $SECONDS -gt "$budget" ]; then left=$((left+1)); continue; fi
  log="$logs/$name.log"
  { echo "plant $name, head $(git rev-parse --short HEAD), $(tail -1 ~/projects/clock.log | cut -c1-26)"; cat "$dir/plant.diff"; } > "$log"
  while read -r prog filters; do
    [ -x "$dir$prog" ] || { echo "== $prog: no such program" >> "$log"; continue; }
    echo "== $prog $filters" >> "$log"
    (cd gym/card-year/oracle && timeout 120 "$dir$prog" $filters) >> "$log" 2>&1
  done < "$dir/RUN"
  touch "$dir/DONE"; find "$dir" -maxdepth 1 -type f -perm -u+x -delete; ran=$((ran+1))
done
echo "plants run: $ran; left for the next run: $left"
