#!/bin/bash
# once.sh PIECE CMD...: runs CMD unless the piece was claimed before, by a run in a shared slot or by
# the inspector's one turn with the machine alone. So no piece runs twice. WHERE says which of the two.
S=~/projects/cy-scratch/insp-o6-U3rnVZ
mkdir -p $S/done; p=$1; shift
mkdir $S/done/$p 2>/dev/null || { echo "$p: claimed before"; exit 0; }
"$@"; rc=$?
echo "$rc ${WHERE:-slot} $(date +%T)" > $S/done/$p/rc
[ $rc = 124 ] && rm -rf $S/done/$p   # cut off by a time limit: it may be run again
exit $rc
