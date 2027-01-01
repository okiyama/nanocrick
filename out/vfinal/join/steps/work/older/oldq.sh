S=/tmp/claude-1000/s/932045526554/scratchpad/join
while pgrep -u $USER -f "docs14.sh 2" >/dev/null; do sleep 5; done
nice -n 15 python3 /home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks/old_lines_v14.py $S/line14 > $S/reports/14/old.txt 2>&1
