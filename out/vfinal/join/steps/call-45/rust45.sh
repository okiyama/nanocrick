#!/bin/bash
# The Rust targets that read documents, once, with the machine alone, at the head of the worktree of the line (from call-44/rust44.sh).
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
cd $HOME/projects/nanocrick-line || exit 1
mkdir -p target; export O=$PWD/target/line-call-45.txt
echo "queued $(date) free: $(df -h /mnt/c | tail -1)" > $O
flock $HOME/projects/turnstile.lock flock $HOME/projects/machine.lock prlimit --core=1:1 bash -c 'git rev-parse HEAD >> $O; git status --short | wc -l >> $O; echo "clock: $(tail -1 ~/projects/clock.log)" >> $O; echo "start $(date)" >> $O; timeout 2400 nice -n 10 cargo test -p nc-gym-card --test proof-core --test proof-errors --test proof-evidence >> $O 2>&1; x=$?; echo "exit $x end $(date) at $(git rev-parse HEAD)" >> $O; echo "clock: $(tail -1 ~/projects/clock.log)" >> $O'
