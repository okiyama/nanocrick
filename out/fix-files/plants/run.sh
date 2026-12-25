#!/bin/bash
# run.sh TREE LOGDIR: TREE is this branch with plants12.patch applied and built (cargo test -p nc-gym-card --no-run)
T=$1; L=$2; cd $T/gym/card-year
bin() { ls -t $T/target/debug/deps/$1-* | grep -v '\.d$' | head -1; }
RS=$(bin run_start) PC=$(bin proof_core) LI=$(bin limits) LIB=$(bin nc_gym_card)
for n in 0 1 2 11 12; do NC_PLANT=$n $RS > $L/p$n-run_start.log 2>&1; done
NC_PLANT=0 $LI > $L/p0-limits.log 2>&1; NC_PLANT=11 $LI > $L/p11-limits.log 2>&1
for n in 0 1 2 3 4 5 6 7 8 9 10 12; do NC_PLANT=$n timeout 600 $PC directory:: > $L/p$n-directory.log 2>&1; echo "exit $?" >> $L/p$n-directory.log; done
echo done > $L/DONE
