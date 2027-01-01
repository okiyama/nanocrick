cd /tmp/claude-1000/s/932045526554/scratchpad/join/trial; J=/home/julian/Projects/nanocrick-notes/out/vfinal/join
one(){ nice -n 15 python3 $J/renumber.py apply --repo $2 --branch $1 --report ../reports/$1.md; nice -n 15 python3 $J/renumber.py verify --repo $2 --branch $1; }
for b in ${@:-v7-text v8-text v9-text fop-text v11-text v12-text v13-text v14-text rate-text standin2-text openings-text acq-text statement-text year-change-text v6-text entry-text pay-text}; do one $b .; done
