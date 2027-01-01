export PYTHONDONTWRITEBYTECODE=1; cd /tmp/claude-1000/s/932045526554/scratchpad/join/line15/gym/card-year/third-model; O=/tmp/claude-1000/s/932045526554/scratchpad/join/reports/15-docs; 
run(){ n=$1; shift; s=$(date +%s); nice -n 15 python3 -B "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-330)" >> $O/A$G; }
G=$1; rm -f $O/A$G
case $1 in
9) run numbers-lines card-numbers/numbers_docs.py lines; run dis-prose disputes/disputes_prose.py; run kinds-prose approval-kinds/kinds_prose.py; run kinds-lines approval-kinds/kinds_lines.py; run credit-prose credit-balance/credit_prose.py; run pay-prose payments/pay_prose.py; run tokens-facts tokens/tokens_docs.py facts; run entry-facts entry-limits/entry_docs.py facts; run numbers-facts card-numbers/numbers_docs.py facts; run least joined/joined_least.py;;
6) run old /home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks/old_lines_v15.py /tmp/claude-1000/s/932045526554/scratchpad/join/line15; run misread-A joined/joined_misread.py A 23 46; run misread-A15 joined/joined_misread.py A 88 94; run misread-B joined/joined_misread.py B 4 8; run examples joined/joined_check.py examples; run cases joined/joined_check.py cases; run hand joined/joined_hand.py; run rows-raised joined/joined_rows.py raised; run kinds-joined approval-kinds/kinds_joined.py;;
7) run misread-A joined/joined_misread.py A 23 46; run misread-A15 joined/joined_misread.py A 88 94; run misread-B joined/joined_misread.py B 4 8;;
8) run kills joined/joined_kills.py lives 6; run j-raised joined/joined_check.py raised; run world joined/joined_world.py;;
esac
echo "end $(date)" >> $O/A$G
