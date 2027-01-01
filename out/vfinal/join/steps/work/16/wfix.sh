S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/${CL:-wfix}/gym/card-year/third-model/joined; O=$S/reports/${RP:-fix-docs}; mkdir -p $O
nice -n 15 python3 joined_vectors.py write > $O/vec-write.txt 2>&1; echo "write exit $?" >> $O/vec-write.txt
nice -n 15 python3 joined_vectors.py against HEAD > $O/vec-against.txt 2>&1; echo "against exit $?" >> $O/vec-against.txt
