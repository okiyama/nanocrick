export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6; M=/tmp/claude-1000/s/932045526554/scratchpad/insp-fc
date
echo "=== LANE"; cd /home/julian/Projects/nanocrick-first-commit
cargo test -p nanocrick-core --test power_cut --test commit_form --test storage --test commit --no-fail-fast 2>&1
cargo test -p nc-gym-card --test proof-sim the_survivor 2>&1
cargo test -p nc-gym-card --test proof-sim restarted_run 2>&1
cargo test -p nanocrick-dst 2>&1
echo "=== OLD ENGINE"; cd $M/old
cargo test -p nanocrick-core --test power_cut --test commit_form --no-fail-fast 2>&1
cargo test -p nanocrick-core --test zz_reader -- --nocapture 2>&1
echo "=== NEW READER"; cd $M/x
cargo test -p nanocrick-core --test zz_reader -- --nocapture 2>&1
for p in none E1 E2 E3 E4 E5 E6; do echo "=== PLANT $p"; NC_PLANT=$p cargo test -p nanocrick-core --test power_cut --test commit_form --test storage --test commit --test migration --no-fail-fast 2>&1; done
for p in none P1 P2 P3 P4 P5 P6; do echo "=== PLANT $p"; NC_PLANT=$p cargo test -p nc-gym-card --test proof-sim the_survivor --no-fail-fast 2>&1; done
date
