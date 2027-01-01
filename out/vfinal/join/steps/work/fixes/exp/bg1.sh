cd /tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined; export PYTHONDONTWRITEBYTECODE=1; X=/tmp/claude-1000/s/932045526554/scratchpad/join/exp
nice -n 15 python3 joined_payouts.py without 200 > $X/w0.txt 2>&1
nice -n 15 python3 joined_payouts.py without 200 200 15 3000 > $X/w3.txt 2>&1
nice -n 15 python3 joined_payouts.py 200 0 14 > $X/r14.txt 2>&1
nice -n 15 python3 joined_payouts.py 200 0 15 > $X/r15.txt 2>&1
