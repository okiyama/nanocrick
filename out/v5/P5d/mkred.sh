set -e; P=/tmp/claude-1000/s/932045526554/scratchpad/p5d.wiya; W=/home/julian/Projects/nanocrick-v5; cd $P
for x in runB runC; do rsync -a --delete $W/gym/card-year/ $x/gym/card-year/; rsync -a $W/docs/ $x/docs/; done
python3 stub.py $P/runB; python3 strip.py $P/runB || true; (cd runB && python3 ../fix.py)
for x in runB runC; do (cd $x; cargo test -p nc-gym-card --test proof-change --test proof-evidence --test proof-core --lib --no-run 2>&1 | grep -E "^(error|warning: [^\`])" -A9 | grep -v homepage | head -30); done; echo built
