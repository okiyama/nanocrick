#!/bin/bash
# first-run.sh DIR : both suites at both scales with their times, then the fixtures of version 4, from the command line of the
# release build in the current directory; run through held.sh.
B=$PWD/target/release/card-year; D=$1; bad=0
rm -rf "$D"; mkdir -p "$D"
say() { local want=$1; shift; echo; echo "\$ $*"; local t=$EPOCHREALTIME; "$@" 2>&1; local r=$?; echo "exit $r after $(awk -v a="$t" -v b="$EPOCHREALTIME" 'BEGIN{printf "%.1f", b-a}') s, load $(cut -d' ' -f1 /proc/loadavg)"; [ $r = $want ] || { echo "WANTED $want"; bad=1; }; }
git rev-parse HEAD; git status --porcelain | wc -l
for scale in fast release; do for suite in oracle invariants; do say 0 $B attack $suite --scale $scale; done; done
for s in expiry hostile-expiry hostile-expiry-clearing_after_expiry; do
  say 0 $B run --fixture $s --dir "$D/$s" --keep-images all --check-invariants
  say 0 $B check "$D/$s"
  sha256sum "$D/$s/ingress.bin"
  say 0 $B compare "$D/$s" --epochs all
done
say 0 $B run --world expiry --dir "$D/world" --check-invariants
say 0 $B report summary "$D/world"
echo "bad $bad"; rm -rf "$D"; exit $bad
