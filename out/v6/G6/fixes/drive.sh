#!/bin/bash
# drive.sh: one slot at a time, the jobs below. A job with a line in logs/results.tsv is passed over.
here=$(cd "$(dirname "$0")" && pwd); S=$(cat "$here/SCRATCH.txt"); W=~/projects/nanocrick-v6-world; o=$here/logs; touch "$o/results.tsv"
job() { grep -q -- "^$3	$4	" "$o/results.tsv" || ~/projects/slot.sh timeout 595 "$here/one.sh" "$1" "$2" "$o" "$3" "$4"; }
for p in M34 X46b X60 -; do job "$S/repo" "$S/bin1" before $p; done
for p in M34 X46b X60 N539a N539b -; do job "$S/repo" "$S/bin2" after $p; done
job "$W" "$S/binh" head -
echo "all done"
