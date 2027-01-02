#!/bin/bash
# The document checks again on the clone c2 at the third commit of Part 2 (11bcd1bf), which differs from the second in world-specs.md and BREAKS.md alone.
# One line for each check in $O/LIST-docs3.
L=$HOME/projects/cy-scratch/part2.Mq5V/c2; export JOINED=$L/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1
J=$HOME/projects/nanocrick-notes/out/vfinal/join; O=$HOME/projects/cy-scratch/part2.Mq5V/out3; mkdir -p $O; cd $L/gym/card-year/third-model || exit 1; G=docs3
r(){ n=$1; shift; s=$(date +%s); python3 "$@" > $O/c-$n.txt 2>&1; echo "$n exit $? $(( $(date +%s) - s )) s: $(tail -1 $O/c-$n.txt|cut -c1-220)" >> $O/LIST-$G; }
r joined $J/joined_check.py $L --landed 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21 --read
WORK=$HOME/projects/cy-scratch/part2.Mq5V CLONE=c2 BASE=76e6a964 r lines $J/tools/lines_check.py bounds
WORK=$HOME/projects/cy-scratch/part2.Mq5V CLONE=c2 BASE=76e6a964 r sections $J/tools/sections_check.py
r cd-lines stand-in-complete/complete_docs.py lines; r ch-lines year-change/change_docs.py lines; r en-lines entry-limits/entry_docs.py lines; r fr-lines front-of-path/front_docs.py lines; r num-lines card-numbers/numbers_docs.py lines; r si-lines stand-in/standin_docs.py lines; r tok-lines tokens/tokens_docs.py lines; r kinds-lines approval-kinds/kinds_lines.py
r oldlines18 $J/steps/checks/old_lines_v18.py $L; r oldlines19 $J/steps/checks/old_lines_v19.py $L
r rows joined/joined_rows.py
echo "end $G" >> $O/LIST-$G
