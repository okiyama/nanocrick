#!/bin/bash
# sweep.sh NAME ARGS...: run the pipeline over a stream, then the model, then compare every epoch; delete when equal.
B=~/projects/card-year-run/redteam/bin/card-year; cd ~/projects/card-year-run/pyoracle-a
name=$1; shift; r=runs/$name; o=out/$name
$B "$@" --dir $r > $r.txt 2>&1 || { echo "$name: PIPELINE exit $? $(tail -1 $r.txt)"; exit 1; }
python3 oracle.py $r --out $o --epochs ${EPOCHS:-all} > $o.txt 2>&1 || { echo "$name: MODEL failed: $(tail -1 $o.txt)"; exit 1; }
./compare.sh $r $o > $o.cmp; ok=$?
d1=$(grep '^digest' $r.txt); d2=$(grep '^digest' $o.txt)
echo "$name: $(tail -1 $o.cmp), digest $([ "$d1" = "$d2" ] && echo equal || echo DIFFERENT), $(grep '^stream' $r.txt | cut -c12-), $(grep '^dlq' $r.txt | sed 's/  [0-9a-f]\{64\}//;s/  */ /g')"
[ $ok = 0 ] && [ "$d1" = "$d2" ] && [ -z "$KEEP" ] && rm -rf $r $o
exit $ok
