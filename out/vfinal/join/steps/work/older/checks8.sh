# the document and example checks of step 8, one process at a time
S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/line8/gym/card-year/third-model; O=$S/reports/8-checks; mkdir -p $O
run(){ n=$1; shift; s=$(date +%s); nice -n 15 python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-200)" >> $O/ALL; }
[ "$1" = a ] && { run standin-facts stand-in/standin_docs.py facts; run standin-lines stand-in/standin_docs.py lines; run change-lines year-change/change_docs.py lines; run change-facts year-change/change_docs.py facts; run parts-prose approval-parts/parts_prose.py; run interest-prose interest/interest_prose.py; }
[ "$1" = b ] && { run interest-ex interest/interest_check.py examples; run interest-vec interest/interest_check.py vectors; run interest-planted interest/interest_check.py planted; run parts-ex approval-parts/parts_check.py examples; run standin-ex stand-in/standin_check.py examples; run change-ex year-change/change_check.py examples; run interest-raised interest/interest_check.py raised; run standin-planted stand-in/standin_docs.py planted; }
echo "done $1 $(date)" >> $O/ALL
