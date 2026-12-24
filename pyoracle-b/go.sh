#!/bin/bash
# go.sh NAME RUNARGS... : run the pipeline with every image, the model on every epoch, compare; logs in runs/
cd "$(dirname "$0")"; n=$1; shift
~/projects/card-year-run/redteam/bin/card-year run "$@" --dir runs/$n --keep-images all > runs/$n.stdout 2> runs/$n.stderr; rc=$?
./oracle.py runs/$n --out out/$n --epochs all > out-$n.txt 2>&1; mo=$?
./compare.sh runs/$n out/$n > cmp-$n.txt; c=$?
d1=$(awk '/^digest/{print $2}' runs/$n.stdout); d2=$(awk '/^digest/{print $2}' out-$n.txt)
echo "$n run=$rc model=$mo compare=$c digest=$([ -n "$d1" ] && [ "$d1" = "$d2" ] && echo same || echo DIFFERENT) $(grep '^exports' cmp-$n.txt) egress/dlq $(awk '/^egress.bin/{print $2}' out-$n.txt)/$(awk '/^dlq.bin/{print $2}' out-$n.txt)"
