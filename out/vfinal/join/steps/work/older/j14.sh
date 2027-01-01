S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/line14/gym/card-year/third-model/joined; O=$S/reports/14
run(){ n=$1; shift; nice -n 15 python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(tail -1 $O/$n.txt | cut -c1-200)" >> $O/ALL; }
: > $O/ALL
run examples joined_check.py examples; run later joined_check.py later; run cases joined_check.py cases; run compare joined_check.py compare 5; run vectors joined_vectors.py; run beside joined_check.py beside 60
run pay17 joined_payouts.py 200 5000 17; run pay21 joined_payouts.py 200 7000 21; run pay14 joined_payouts.py 400 9000 14
echo end >> $O/ALL
