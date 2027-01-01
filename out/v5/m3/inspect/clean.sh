#!/bin/bash
# The head without a change: the tests at the joined places, the README's commands, the models, the ignored timing test.
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=2
G="flock $HOME/projects/turnstile.lock flock $HOME/projects/machine.lock"; cd /home/julian/projects/cy-scratch/tmp.7V6zn3jZ9F/repo; L=/home/julian/projects/nanocrick-notes/out/v5/m3/inspect/logs
cargo test -p nc-gym-card -p nc-gym-card-oracle --no-run > $L/build.log 2>&1
cargo test --release -p nc-gym-card --test proof-measure --test settle --no-run > $L/build-rel.log 2>&1; cargo build --release -p nc-gym-card --bin card-year >> $L/build-rel.log 2>&1; echo built $?
git rev-parse HEAD; git status --short | wc -l
run() { n=$1; shift; $G timeout 2h "$@" > $L/$n.log 2>&1; echo "$n exit $? $(awk '/^test result/{p+=$4;f+=$6;i+=$8} END{print p+0,f+0,i+0}' $L/$n.log) | $(tail -1 ~/projects/clock.log)"; }
run clean-lib cargo test -p nc-gym-card --lib proof::
run clean-joined cargo test -p nc-gym-card --no-fail-fast --test proof-matrix --test proof-measure --test proof-evidence --test ops --test settle --test proof-check
run clean-readme python3 -I /home/julian/projects/nanocrick-notes/out/v5/m3/inspect/readme_cmds.py /home/julian/projects/cy-scratch/tmp.7V6zn3jZ9F/repo
run clean-models bash -c 'cd gym/card-year/third-model/approval-life && python3 check.py examples; echo ex $?; python3 check.py vectors; echo vec $?; python3 check.py compare; echo cmp $?'
run clean-timing cargo test --release -p nc-gym-card --test proof-measure -- --ignored --exact scale_long_the_settlement_steps_of_the_year_are_timed_without_and_with_the_look_at_every_approval --nocapture
echo done
