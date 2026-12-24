#!/bin/bash
# compares the hand-made streams, whose run directories exist already
cd "$(dirname "$0")"
for n in ${*:-calendar c-sums c-address c-numbers c-tail c-jump c-long c-high c-order c-end}; do
  ~/projects/card-year-run/redteam/bin/card-year run --dir runs/$n --keep-images all > runs/$n.stdout 2> runs/$n.stderr; rc=$?
  ./oracle.py runs/$n --out out/$n --epochs all > out-$n.txt 2>&1; mo=$?
  ./compare.sh runs/$n out/$n > cmp-$n.txt 2>&1; c=$?
  d1=$(awk '/^digest/{print $2}' runs/$n.stdout); d2=$(awk '/^digest/{print $2}' out-$n.txt)
  echo "$n run=$rc model=$mo compare=$c digest=$([ -n "$d1" ] && [ "$d1" = "$d2" ] && echo same || echo DIFFERENT) $(grep '^exports' cmp-$n.txt) $(tail -1 runs/$n.stderr | cut -c1-200)"
done
