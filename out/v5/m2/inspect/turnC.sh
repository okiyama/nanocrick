#!/bin/bash
# The program at the head, with an epochs.tsv that holds one life which restored epoch 200 and none that committed it.
W=/tmp/claude-1000/s/932045526554/scratchpad/m2-inspect; cd $W/repo; B=$PWD/target/release/card-year; D=$W/lone
echo "startC $(date -Is) suspends $(journalctl -b | grep -c 'PM: suspend')"
rm -rf $D; $B run --world limits --dir $D --apply-rules 4 --stop-at-epoch 200 | tail -2
cut -c1-60 $D/epochs.tsv | head -3
printf 'format 1\nlife\t0\t200\t%s\n' "$(awk -F'\t' '$1=="epoch"&&$4==200{print $5}' $D/epochs.tsv)" > $D/e; mv $D/e $D/epochs.tsv; cat $D/epochs.tsv
$B run --dir $D --check-invariants > $W/logs/lone-run.log 2>&1; echo "exit $?"; grep -nE '^version|^digest|failed' $W/logs/lone-run.log; grep -c '^version' $D/digest.txt
cd $W/plants; rm -rf $W/l26; mkdir $W/l26; cd $W/l26; PLANT=L26-AT-5 $W/plants/target/debug/card-year attack kills --scale fast --case L26-aimed 2>&1 | tail -25 | cut -c1-400
echo "endC $(date -Is) suspends $(journalctl -b | grep -c 'PM: suspend')"
