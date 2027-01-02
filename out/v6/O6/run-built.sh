#!/bin/bash
# run-built.sh WORKTREE LOG : runs test programs of the oracle that are built already, so that a slot
# is spent on running alone. It runs what it finds ready under WORKTREE/target:
#   red/    the tests alone, before the rules of version 6   -> logs/red-tests-alone.log
#   g/      the oracle with version 6                        -> logs/green.log
#   plants/NAME/  one deliberate defect each (plants.py)     -> logs/plants/NAME.log, logs/plants.txt
# A directory counts when it holds a file READY. Run it through slot.sh.
cd "$1" || exit 2
logs=$(dirname "$2")
head() { echo "head $(git rev-parse --short HEAD)"; git status --short; tail -1 ~/projects/clock.log; date +%FT%T; }
bins() { ls "$1" | grep -E '^[a-z0-9_]+-[0-9a-f]{16}$' | sort; }
run_all() { # DIR LOG [only-these-prefixes]
  local dir=$1 log=$2 bad=0
  { head; cat "$dir/READY"; } > "$log"
  for exe in $(bins "$dir/debug/deps"); do
    echo "== $exe" >> "$log"
    (cd gym/card-year/oracle && "$OLDPWD/$dir/debug/deps/$exe") >> "$log" 2>&1 || bad=$((bad+1))
    echo "$(basename "$log") $exe: $(grep '^test result' "$log" | tail -1)"
  done
  echo "programs that failed: $bad" | tee -a "$log"
}
if [ -f target/red/READY ] && [ ! -f "$logs/red-tests-alone.log" ]; then run_all target/red "$logs/red-tests-alone.log"; fi
if [ -f target/g/READY ]; then run_all target/g "$logs/green.log"; rm -f target/g/READY; fi
if [ -f target/plants/READY ]; then
  # A plant whose two programs have run is not run again; a run stops taking plants after 480 s, and
  # the next run goes on. plants.txt is written when all have run.
  mkdir -p "$logs/plants"; left=0
  for dir in target/plants/*/; do
    name=$(basename "$dir"); log="$logs/plants/$name.log"
    [ "$(grep -c '^test result' "$log" 2>/dev/null)" = 2 ] && continue
    if [ $SECONDS -gt 480 ]; then left=$((left+1)); continue; fi
    : > "$log"
    for exe in "$dir"standin "$dir"standin_lines; do
      [ -x "$exe" ] && (cd gym/card-year/oracle && timeout 120 "$OLDPWD/$exe") >> "$log" 2>&1
    done
  done
  echo "plants left for the next run: $left"
  if [ $left = 0 ]; then
    { head; } > "$logs/plants.txt"
    for dir in target/plants/*/; do
      name=$(basename "$dir"); log="$logs/plants/$name.log"
      failed=$(grep -E '^test .* \.\.\. FAILED' "$log" | sed 's/^test //; s/ \.\.\. FAILED//' | paste -sd' ')
      echo "$name: $(grep -c ' \.\.\. FAILED' "$log") red: $failed" >> "$logs/plants.txt"
    done
    rm -f target/plants/READY
  fi
fi
