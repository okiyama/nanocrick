#!/bin/bash
# the reader's own runs, one after another in one slot
export JOINED=$HOME/projects/cy-scratch/reader42.wfUr/line/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1
cd $HOME/projects/nanocrick-notes/out/vfinal/join/steps/call-42-reader; O=$HOME/projects/cy-scratch/reader42.wfUr/out; mkdir -p $O
r(){ n=$1; shift; s=$(cut -d' ' -f1 /proc/uptime); python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(echo "$(cut -d' ' -f1 /proc/uptime)-$s"|bc) s: $(tail -1 $O/$n.txt|cut -c1-200)" >> $O/LIST-$G; }
case $1 in
a) G=a; r takeback takeback.py; r stamp5 stamp.py; r cutclaim cutclaim.py; r pbs pbs.py; r dense0 rdense.py 500000 600; r dense0s rdense.py 510000 600 1; r plants rplants.py; r dense1 rdense.py 501000 3000; r dense1s rdense.py 511000 3000 1; r stamp rstamp.py 501000 1500;;
b) G=b; r rows $JOINED/joined_rows.py; r wo1 $JOINED/joined_payouts.py without 2000 700000 15; r pay15 $JOINED/joined_payouts.py 1500 710000 15; r pay14 $JOINED/joined_payouts.py 1000 720000 14; r pay21 $JOINED/joined_payouts.py 700 730000 21; r pay17 $JOINED/joined_payouts.py 400 735000 17; r fee ../call-42/feeab.py 740000 1000 15 3000; r again ../call-42/again.py 750000 1000 15; r again21 ../call-42/again.py 755000 400 21; r wo2 $JOINED/joined_payouts.py without 2000 702000 15; r wo3 $JOINED/joined_payouts.py without 2000 704000 15; r wofee $JOINED/joined_payouts.py without 600 706000 15 3000;;
esac; echo "end $1" >> $O/LIST-$G
