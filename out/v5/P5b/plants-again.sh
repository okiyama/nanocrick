#!/bin/bash
# plants-again.sh : the two rows that plants.log does not settle: PIPE-REPEATS asked of K7, and PIPE-OTHER-BYTE with the mask widened.
N=/home/julian/Projects/nanocrick-notes/out/v5/P5b
echo "start $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend')"
timeout 1500 python3 -I $N/plants.py $(cat $N/clone-dir.txt)/plants run PIPE-REPEATS PIPE-OTHER-BYTE; echo "exit $?"
echo "end $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend')"
