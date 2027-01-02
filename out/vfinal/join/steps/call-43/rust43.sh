#!/bin/bash
# The two Rust targets that read documents, once, under the exclusive form, at the head of the worktree of the line.
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
cd $HOME/projects/nanocrick-line || exit 1
export O=$PWD/target/line-call-43.txt
flock $HOME/projects/turnstile.lock flock $HOME/projects/machine.lock bash -c 'git rev-parse HEAD > $O; git status --short | wc -l >> $O; echo "clock: $(tail -1 ~/projects/clock.log)" >> $O; echo "start $(date)" >> $O; timeout 1800 cargo test -p nc-gym-card --test proof-core --test proof-errors >> $O 2>&1; x=$?; echo "exit $x end $(date) at $(git rev-parse HEAD)" >> $O; echo "clock: $(tail -1 ~/projects/clock.log)" >> $O'
