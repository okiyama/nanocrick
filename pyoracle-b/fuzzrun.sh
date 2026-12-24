#!/bin/bash
# fuzzrun.sh BASE FROM TO: my own random streams FROM..TO; keeps a directory only when something differs
cd "$(dirname "$0")"; base=$1; tag=$(basename $base)
for ((s=$2; s<=$3; s++)); do
  d=runs/fz-$tag-$s; x=out/fz-$tag-$s; rm -rf $d $x
  python3 fuzz.py $base $d $s || { echo "$tag $s GENERATOR"; continue; }
  timeout 300 ~/projects/card-year-run/redteam/bin/card-year run --dir $d --keep-images all > $d.log 2>&1; rc=$?
  ./oracle.py $d --out $x --epochs all > $x.txt 2>&1; mo=$?
  ./compare.sh $d $x > $x.cmp 2>&1; c=$?
  note=""; if [ $rc = 1 ] && grep -q "required .* by the export's header" $d.log; then note="(records after the last barrier)"; rc=0; fi
  if [ $rc = 0 ] && [ $mo = 0 ] && [ $c = 0 ]; then
    echo "$tag $s equal $note $(grep '^exports' $x.cmp | cut -d';' -f1) records $(($(stat -c %s $d/ingress.bin)/128)) egress $(awk '/^egress.bin/{print $2}' $x.txt) dlq $(awk '/^dlq.bin/{print $2}' $x.txt)"
    rm -rf $d $x $d.log $x.txt $x.cmp
  else echo "$tag $s LOOK run=$rc model=$mo compare=$c $(tail -1 $d.log | cut -c1-200)"; fi
done
