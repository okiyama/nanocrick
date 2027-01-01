export PYTHONDONTWRITEBYTECODE=1; cd /tmp/claude-1000/s/932045526554/scratchpad/join/line15/gym/card-year/third-model; O=/tmp/claude-1000/s/932045526554/scratchpad/join/reports/15-docs; rm -f $O/A4
run(){ n=$1; shift; s=$(date +%s); nice -n 15 python3 -B "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-200)" >> $O/A4; }
run tokens-facts tokens/tokens_docs.py facts
run entry-facts entry-limits/entry_docs.py facts
run numbers-facts card-numbers/numbers_docs.py facts
run pay-prose payments/pay_prose.py
run c-ex credit-balance/credit_check.py examples
run world joined/joined_world.py
run misread-A joined/joined_misread.py A 23 46
run misread-A15 joined/joined_misread.py A 88 94
run misread-B joined/joined_misread.py B 4 8
run old /home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks/old_lines_v15.py /tmp/claude-1000/s/932045526554/scratchpad/join/line15
echo "end $(date)" >> $O/A4
