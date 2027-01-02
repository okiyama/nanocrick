#!/bin/bash
# The built models (copy W of d45.py changes nothing) on rows of the draw: built45.sh TREE [PIECES]. Outputs $O/built-<row>-<i>.txt; cmp45.py sets them against the candidate's.
cd "$(dirname "$0")" || exit 1
export JOINED=$1/gym/card-year/third-model/joined; P=${2:-2}
./par45.sh built-ret-15-0     ret   4500000 4000 15 0    $P W
./par45.sh built-ret-15-fee   ret   4510000 4000 15 3000 $P W
./par45.sh built-tight-15-0   tight 4600000 3000 15 0    $P W
./par45.sh built-ret-19-0     ret   4527000 1000 19 0    $P W
./par45.sh built-ret-21-fee   ret   4532000  400 21 3000 $P W
echo "built45 finished $(date)"
