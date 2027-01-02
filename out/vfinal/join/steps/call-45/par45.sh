#!/bin/bash
# par45.sh NAME DRAW FIRST N R FEE PIECES COPY...: d45.py runs in PIECES pieces through light.sh, each to $O/NAME-<i>.txt; waits for all.
# JOINED may be set to another tree (a clone with a reading built in); the default is the line's worktree.
export JOINED=${JOINED:-$HOME/projects/nanocrick-line/gym/card-year/third-model/joined} PYTHONDONTWRITEBYTECODE=1
O=${O:-$HOME/projects/cy-scratch/call45.Tv4Z/out}; cd "$(dirname "$0")" || exit 1
name=$1 draw=$2 first=$3 n=$4 R=$5 fee=$6 pieces=$7; shift 7
each=$(( (n + pieces - 1) / pieces ))
for i in $(seq 0 $((pieces - 1))); do
  f=$(( first + i * each )); m=$(( n - i * each < each ? n - i * each : each ))
  [ $m -gt 0 ] && ~/projects/light.sh python3 d45.py runs $draw $f $m $R $fee "$@" > $O/$name-$i.txt 2>&1 &
  sleep 0.3
done
wait
grep -h "^d45 " $O/$name-*.txt > $O/$name.sum
echo "done $name: $(cat $O/$name-*.txt | grep -c '^seed') seeds named, $(cat $O/$name-*.txt | grep -c 'DIFFER\|Traceback') A-B differences or errors"
