# The two Rust targets that read documents, on the worktree of the line: built first, without the lock, then run under it.
# usage: bash rust.sh TAG      writes $LINE/target/line-TAG.txt: commit, changed files, start, output, "exit N end ..."
. "$(dirname "$0")/paths.sh"; export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}; cd "$LINE" || exit 1
mkdir -p target; export O=$LINE/target/line-$1.txt
nice -n 15 cargo test -p nc-gym-card --test proof-core --test proof-errors --no-run > "$O.build" 2>&1 || { echo "BUILD FAILED" > "$O"; exit 1; }
flock "$LOCK" bash -c 'git rev-parse HEAD > $O; git status --short | wc -l >> $O; echo "start $(date)" >> $O; cargo test -p nc-gym-card --test proof-core --test proof-errors >> $O 2>&1; x=$?; echo "exit $x end $(date) at $(git rev-parse HEAD)" >> $O'
