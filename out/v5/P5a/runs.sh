#!/bin/bash
# runs.sh DIR : the runs by hand over `limits` and a changed `limits`, and the pinned digests of the other sets.
B=$PWD/target/release/card-year; D=$1; rm -rf "$D"; mkdir -p "$D"; bad=0
say() { local want=$1; shift; echo; echo "\$ $*"; "$@" 2>&1; local r=$?; echo "exit $r"; [ $r = $want ] || { bad=$((bad+1)); echo "WRONG, wanted $want"; }; }
git rev-parse HEAD
say 0 $B run --world limits --dir "$D/limits" --keep-images all --check-invariants
say 0 $B check "$D/limits"
say 0 $B compare "$D/limits"
for e in 1 183 214; do
  say 0 $B generate --world limits --dir "$D/changed-$e"
  say 2 $B run --dir "$D/changed-$e" --apply-rules 4 --stop-at-epoch $e --check-invariants
  say 0 $B check "$D/changed-$e" --epoch $e
  say $([ $e = 0 ] && echo 0 || echo 2) $B run --dir "$D/changed-$e" --check-invariants
  say 0 $B check "$D/changed-$e"
done
say 0 $B generate --world limits --dir "$D/refused"
say 64 $B run --dir "$D/refused" --apply-rules 4 --stop-at-epoch 215
say 0 $B generate --world limits --dir "$D/b110"
say 2 $B run --dir "$D/b110" --apply-rules 4 --stop-at-epoch 200 --check-invariants
for w in slice payments fees expiry; do say 0 $B run --world $w --dir "$D/$w" --check-invariants; say 0 $B check "$D/$w"; done
echo "wrong: $bad"; exit $((bad>0))
