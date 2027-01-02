#!/bin/bash
# plant-lib.sh : sourced by a plant list. One deliberate defect at a time in the oracle.
#   plant NAME FILE OLD NEW   FILE is relative to gym/card-year/oracle (src/... or tests/...).
# For each plant it changes one place in the working tree, builds every test program (compiling is
# free), copies the programs to WORKTREE/target/plants2/NAME/ with the diff, and puts the tree back.
# Nothing is run here: run-plants2.sh runs the programs in a slot. No plant is ever committed: the
# sources are kept as found and put back after each plant and at the end.
# A NAME begins with the ids it breaks, joined by "_", then "-" and a word: LIFE-011_012-state.
W=${W:?worktree}; only=" ${ONLY:-} "
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR="$W/target/pb2"
# Without debug information and stripped, a plant is a few megabytes and not 130.
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
O="$W/gym/card-year/oracle"
cd "$W" || exit 2
keep="$W/target/plants2-keep"; rm -rf "$keep"; mkdir -p "$keep"; cp -a "$O/src" "$O/tests" "$keep/"
out="$(cat "$(dirname "${BASH_SOURCE[0]}")/plants-dir.txt")"; mkdir -p "$out"
restore() { cp -a "$keep/src/." "$O/src/"; cp -a "$keep/tests/." "$O/tests/"; }
trap restore EXIT

plant() { # NAME FILE OLD NEW
  local name=$1 file=$2
  [ "$only" != "  " ] && [[ "$only" != *" $name "* ]] && return
  [ -f "$out/$name/DONE" ] && [ "$only" = "  " ] && return
  OLD="$3" NEW="$4" perl -0pi -e '$n += s/\Q$ENV{OLD}\E/$ENV{NEW}/g; END { $? = ($n == 1 ? 0 : 3) }' "$O/$file"
  if [ $? -ne 0 ]; then echo "$name: the place is not in $file exactly once"; restore; return; fi
  rm -rf "$out/$name"; mkdir -p "$out/$name"
  if nice -n 10 cargo test -p nc-gym-card-oracle --no-run > "$out/$name/build.log" 2>&1; then
    grep -o 'Executable.*(.*)' "$out/$name/build.log" | sed 's/.*(\(.*\))/\1/' | while read -r exe; do
      to="$out/$name/$(basename "$exe" | sed 's/-[0-9a-f]\{16\}$//')"
      cp "$exe" "$to" && strip "$to"
    done
    (cd "$keep" && diff -r src "$O/src"; diff -r tests "$O/tests") > "$out/$name/plant.diff"
    touch "$out/$name/BUILT"
    echo "$name: built"
  else
    echo "$name: does not build (see $out/$name/build.log)"
  fi
  restore
}
