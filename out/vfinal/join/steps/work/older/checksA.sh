S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/${2:-line13}/gym/card-year/third-model/joined; O=$S/reports/A-checks; mkdir -p $O
run(){ n=$1; shift; s=$(date +%s); nice -n 15 python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-200)" >> $O/ALL; }
[ "$1" = 1 ] && { while pgrep -f "python3 joined_least.py" >/dev/null; do sleep 2; done; run vec-write joined_vectors.py write; run vec-check joined_vectors.py check; run vec-against joined_vectors.py against HEAD; run hand joined_hand.py; run least joined_least.py; run examples joined_check.py examples; run later joined_check.py later; run compare joined_check.py compare 5; }
[ "$1" = 2 ] && { run rows joined_rows.py raised; run raised joined_check.py raised; run world joined_world.py; run kills joined_kills.py lives 2; run kills-steps joined_kills.py steps; }
echo "end $1 $(date)" >> $O/ALL
