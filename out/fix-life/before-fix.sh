#!/usr/bin/env bash
# before-fix.sh TREE: runs the lane's tests on a tree without the fix (git archive of 2d67537 or 0908867, tests built there with
#   nc-cargo test -p nc-gym-card --lib --test proof-core --test proof-kill --test proof-evidence --no-run).
# Every test listed for that tree has to fail.
T=$1; cd "$T/gym/card-year" || exit 1; export CARGO_MANIFEST_DIR=$PWD
newest() { ls -t "$T"/target/debug/deps/$1-* | grep -v '\.' | head -1; }
while read -r bin test; do
  b=$(newest $bin); out=$(timeout 300 "$b" "$test" 2>&1); code=$?
  echo "$test | exit $code | $(grep -oE '[0-9]+ passed; [0-9]+ failed' <<<"$out" | head -1) | $(grep -A1 'panicked at' <<<"$out" | sed -n 2p | cut -c1-240)"
done
