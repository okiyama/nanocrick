cd /tmp/claude-1000/s/932045526554/scratchpad/join/trial; J=/home/julian/Projects/nanocrick-notes/out/vfinal/join
: ; for r in $(git for-each-ref --format='%(refname)' refs/heads/join); do git update-ref -d $r; done
one(){ nice -n 15 python3 $J/renumber.py apply --repo . --branch $1 --report ../reports/$1.md && nice -n 15 python3 $J/renumber.py verify --repo . --branch $1; }; export -f one; export J
python3 -c "import json;print(*json.load(open('$J/id-plan.json'))['branches'],sep='\n')" | xargs -P 2 -I{} bash -c 'one {}'
