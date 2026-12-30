timeout 600 cargo test -p nc-gym-card-oracle --no-fail-fast
timeout 900 cargo test -p nc-gym-card --lib --test change --test proof-schedule --test world-check --test alloc --no-fail-fast
timeout 1200 cargo test -p nc-gym-card --test proof-core --no-fail-fast
timeout 1200 cargo test -p nc-gym-card --test run-start --test run-assemble --test proof-kill --test proof-evidence --no-fail-fast
/home/julian/Projects/nanocrick-notes/out/v5/join/e2e.sh $PWD/target/release/card-year /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/e2e /home/julian/Projects/nanocrick-notes/out/v5/join
J=/home/julian/Projects/nanocrick-notes/out/v5/join
(cd ../base && timeout 900 cargo test --release -p nc-gym-card --test zz_same -- --nocapture > $J/versions-1-to-4-base.log 2>&1)
timeout 900 cargo test --release -p nc-gym-card --test zz_same -- --nocapture > $J/versions-1-to-4-head.log 2>&1
/home/julian/Projects/nanocrick-notes/out/v5/join/hash-cost.sh $PWD/target/release/card-year /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/year
echo "SECOND ROUND $(date '+%F %T')"; git pull -q --ff-only; git log --oneline -1
timeout 300 cargo test -p nc-gym-card-oracle --test request_limit --no-fail-fast
timeout 900 cargo test -p nc-gym-card --test change --no-fail-fast
timeout 900 cargo test -p nc-gym-card --test proof-core --no-fail-fast -- change::
timeout 600 cargo test -p nc-gym-card --test proof-evidence --no-fail-fast
W=/tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/chk; mkdir $W && for s in fees expiry limits; do ./target/release/card-year run --world $s --dir $W/$s > /dev/null; echo "CHECK $s"; ./target/release/card-year check $W/$s 2>&1 | grep -oE "^failed: [^:]*|^violations.*" | sort | uniq -c; done; rm -rf $W
timeout 600 cargo test -p nc-gym-card --test proof-matrix -- the_digests_the_readme_shows
echo "THIRD ROUND $(date '+%F %T')"; git pull -q --ff-only; git log --oneline -1
timeout 900 cargo test -p nc-gym-card --test proof-core --no-fail-fast
timeout 600 cargo test -p nc-gym-card --test proof-evidence --test proof-schedule --no-fail-fast
for i in $(seq 60); do [ -e /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/plants-ready ] && break; sleep 10; done
if [ -e /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/plants-ready ] && timeout 300 /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/plant-bins/C0/change > /dev/null 2>&1; then echo "PLANTS $(date '+%F %T')"; timeout 2400 python3 /home/julian/Projects/nanocrick-notes/out/v5/join/plants.py run /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/plants /tmp/claude-1000/s/932045526554/scratchpad/join.3XiF/plant-bins > /home/julian/Projects/nanocrick-notes/out/v5/join/plants.log 2>&1; echo "PLANTS done $?"; else echo "PLANTS not run: the change tests fail without a plant"; fi
