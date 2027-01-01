S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/line15/gym/card-year/third-model/joined; O=$S/reports/15-docs; mkdir -p $O
while kill -0 $1 2>/dev/null; do sleep 3; done
nice -n 15 python3 joined_vectors.py write > $O/vec-write.txt 2>&1; echo "write exit $?" >> $O/vec-write.txt
nice -n 15 python3 joined_vectors.py against 449a2433 > $O/vec-against.txt 2>&1; echo "against exit $?" >> $O/vec-against.txt
