S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/line15/gym/card-year/third-model; O=$S/reports/15-docs; rm -f $O/A3
run(){ n=$1; shift; s=$(date +%s); nice -n 15 python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-200)" >> $O/A3; }
run old9 /home/julian/Projects/nanocrick-notes/out/payments/text/fix/old_lines_v15.py $S/line15
run complete-ex stand-in-complete/complete_check.py examples
run standin-ex stand-in/standin_check.py examples
run numbers-ex card-numbers/numbers_check.py examples
run entry-ex entry-limits/entry_check.py examples
run c-ex credit-balance/credit_check.py examples
run j-raised joined/joined_check.py raised
run kills joined/joined_kills.py lives 6
run world joined/joined_world.py
run rows-raised joined/joined_rows.py raised
run pay-misread payments/pay_check.py misreadings 40
echo "end $(date)" >> $O/A3
