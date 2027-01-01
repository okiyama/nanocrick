export PYTHONDONTWRITEBYTECODE=1; cd /tmp/claude-1000/s/932045526554/scratchpad/join/line15/gym/card-year/third-model; O=/tmp/claude-1000/s/932045526554/scratchpad/join/reports/15-docs; 
run(){ n=$1; shift; s=$(date +%s); nice -n 15 python3 -B "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-330)" >> $O/A$G; }
G=$1; rm -f $O/A$G
case $1 in
5) run numbers-facts card-numbers/numbers_docs.py facts; run rows joined/joined_rows.py; run pay15 joined/joined_payouts.py 900 20000 15; run pay14 joined/joined_payouts.py 400 20000 14; run pay17 joined/joined_payouts.py 150 20000 17; run pay21 joined/joined_payouts.py 100 30000 21; run beside17 joined/joined_check.py beside 100 3000 17; run beside15 joined/joined_check.py beside 100 5000 15; run beside14 joined/joined_check.py beside 100 4000 14; run compare joined/joined_check.py compare 20; run vec-check joined/joined_vectors.py check; run later joined/joined_check.py later;;
6) run old /home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks/old_lines_v15.py /tmp/claude-1000/s/932045526554/scratchpad/join/line15; run misread-A joined/joined_misread.py A 23 46; run misread-A15 joined/joined_misread.py A 88 94; run misread-B joined/joined_misread.py B 4 8; run examples joined/joined_check.py examples; run cases joined/joined_check.py cases; run hand joined/joined_hand.py; run rows-raised joined/joined_rows.py raised; run kinds-joined approval-kinds/kinds_joined.py;;
7) run misread-A joined/joined_misread.py A 23 46; run misread-A15 joined/joined_misread.py A 88 94; run misread-B joined/joined_misread.py B 4 8;;
8) run kills joined/joined_kills.py lives 6; run j-raised joined/joined_check.py raised; run world joined/joined_world.py;;
esac
echo "end $(date)" >> $O/A$G
