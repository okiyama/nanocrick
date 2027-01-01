# the two Rust targets of the line, built free, run under the machine lock; $1 the tag of the log
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4; W=/home/julian/Projects/nanocrick-line; cd $W; O=$W/target/line-$1.txt; mkdir -p target; export O
nice -n 15 cargo test -p nc-gym-card --test proof-core --test proof-errors --no-run > $O.build 2>&1 || { echo "BUILD FAILED" > $O; exit 1; }
flock /home/julian/Projects/machine.lock bash -c 'git rev-parse HEAD > $O; git status --short | wc -l >> $O; echo "start $(date)" >> $O; cargo test -p nc-gym-card --test proof-core --test proof-errors >> $O 2>&1; x=$?; echo "exit $x end $(date) at $(git rev-parse HEAD)" >> $O'
