#!/bin/bash
# pool.sh CLONE OUT LISTFILE: the checks of a list one after another (to be run under slot.sh)
. ~/projects/cy-scratch/join-work/env.sh; export PYTHONDONTWRITEBYTECODE=1; O=$WORK/reports/$2; mkdir -p $O
cd $WORK/$1/gym/card-year/third-model; L=$(basename $3 .txt); echo "start $L $(date +%T)" >> $O/A
while read -r n c; do [ -z "$n" ] && continue; s=$(date +%s); nice -n 10 python3 $c > $O/$n.txt 2>&1 < /dev/null; x=$?; echo "$n exit $x $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-200)" >> $O/A; done < $3
echo "end $L $(date +%T)" >> $O/A
