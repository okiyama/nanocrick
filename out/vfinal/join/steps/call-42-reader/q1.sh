#!/bin/bash
# the reader's own runs, one after another one after another, started with light.sh
export JOINED=$HOME/projects/cy-scratch/reader42.wfUr/line/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1
cd $HOME/projects/nanocrick-notes/out/vfinal/join/steps/call-42-reader; O=$HOME/projects/cy-scratch/reader42.wfUr/out; mkdir -p $O
r(){ n=$1; shift; s=$(cut -d' ' -f1 /proc/uptime); python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(echo "$(cut -d' ' -f1 /proc/uptime)-$s"|bc) s: $(tail -1 $O/$n.txt|cut -c1-200)" >> $O/LIST-$G; }
case $1 in
a) G=a; r dense1 rdense.py 501000 3000;;
as) G=as; r dense1s rdense.py 511000 3000 1; r stamp rstamp.py 501000 1500;;
b) G=b; r wo3 $JOINED/joined_payouts.py without 2000 704000 15; r wofee $JOINED/joined_payouts.py without 600 706000 15 3000;;
esac; echo "end $1" >> $O/LIST-$G
