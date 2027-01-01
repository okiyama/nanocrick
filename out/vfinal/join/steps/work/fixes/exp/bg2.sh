cd /tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined; export PYTHONDONTWRITEBYTECODE=1; X=/tmp/claude-1000/s/932045526554/scratchpad/join/exp
nice -n 15 python3 joined_payouts.py 200 0 14 > $X/r14.txt 2>&1
nice -n 15 python3 joined_payouts.py 200 200 14 > $X/r14b.txt 2>&1
