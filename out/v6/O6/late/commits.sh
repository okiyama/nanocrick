#!/bin/bash
# commits.sh : builds the oracle at each of the three source commits that were not built one by one,
# in a scratch clone, from an empty target directory, and runs its tests in a shared slot.
# Writes logs/commits/<commit>.log and logs/commits/summary.txt. Nothing is written outside the
# scratch directory it makes and the log directory.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
logs=~/projects/nanocrick-notes/out/v6/O6/logs/commits
d=$(mktemp -d -p ~/projects/cy-scratch o6c.XXXX) || exit 2
[ -d "$d" ] && [ -O "$d" ] || exit 2
git clone -q --no-checkout ~/projects/nanocrick "$d/repo" || exit 2
[ -d "$d/repo/.git" ] || exit 2
cd "$d/repo" || exit 2
: > "$logs/summary.txt"
for c in "$@"; do
  log="$logs/$c.log"
  git checkout -q --detach "$c" || { echo "$c: no checkout" >> "$logs/summary.txt"; continue; }
  rm -rf "$d/repo/target"
  { echo "commit $(git rev-parse HEAD)"; git status --short; echo "clock: $(tail -1 ~/projects/clock.log)"; } > "$log"
  if nice -n 10 cargo test -p nc-gym-card-oracle --no-run >> "$log" 2>&1; then built=yes; else built=no; fi
  if [ $built = yes ]; then
    ~/projects/slot.sh timeout 570 cargo test -p nc-gym-card-oracle --no-fail-fast >> "$log" 2>&1
    echo "exit $?; clock: $(tail -1 ~/projects/clock.log)" >> "$log"
  fi
  echo "$c: built $built; $(grep -E '^test result' "$log" | awk '{p+=$4; f+=$6; n++} END {print n" programs, "p" passed, "f" failed"}'); failing programs: $(grep -B1 -E '^error: test failed' "$log" | grep -o -- '--test [a-z_]*\|--lib' | paste -sd' ')" >> "$logs/summary.txt"
done
rm -rf "$d/repo/target"
echo "done in $d" >> "$logs/summary.txt"
