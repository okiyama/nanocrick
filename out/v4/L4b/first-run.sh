#!/bin/bash
# first-run.sh DIR : the fixtures of version 4 from the command line (release build of the worktree), then `attack oracle`; run through held.sh.
B=$PWD/target/release/card-year; D=$1; bad=0
rm -rf "$D"; mkdir -p "$D"
say() { local want=$1; shift; echo; echo "\$ $*"; "$@" 2>&1; local r=$?; echo "exit $r"; [ $r = $want ] || { echo "WANTED $want"; bad=1; }; }
git rev-parse HEAD
for s in expiry hostile-expiry hostile-expiry-clearing_after_expiry; do
  say 0 $B run --fixture $s --dir "$D/$s" --keep-images all --check-invariants
  sha256sum "$D/$s/ingress.bin"
  say 0 $B compare "$D/$s" --epochs all
done
say 0 $B attack oracle --scale fast
say 0 $B attack oracle --scale release --case hostile-expiry-clearing_after_expiry
echo "bad $bad"; exit $bad
