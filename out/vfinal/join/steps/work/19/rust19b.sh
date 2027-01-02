#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4; cd $WORK/w6 || exit 1; export O=$WORK/reports/rust19b.txt
nice -n 15 cargo test -p nc-gym-card --test proof-core --test proof-errors --test proof-evidence --no-run > $O.build 2>&1 || { echo "BUILD FAILED"; tail -5 $O.build; exit 1; }
flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash -c 'echo "start $(date) at $(git rev-parse HEAD)" > $O; timeout 5400 cargo test -p nc-gym-card --test proof-core --test proof-errors >> $O 2>&1; echo "exit $? $(date)" >> $O; timeout 600 cargo test -p nc-gym-card --test proof-evidence breaks_md >> $O 2>&1; echo "exit $? end $(date)" >> $O'
grep -E "^test result|^exit|FAILED|panicked" $O; tail -2 $O.build
