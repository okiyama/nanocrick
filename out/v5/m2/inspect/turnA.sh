#!/bin/bash
W=/tmp/claude-1000/s/932045526554/scratchpad/m2-inspect; cd $W; export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
s() { echo "$1 $(date -Is) suspends $(journalctl -b 2>/dev/null | grep -c 'PM: suspend') load $(cut -d' ' -f1 /proc/loadavg)"; }
s startA
cd red; git rev-parse --short=8 HEAD
cargo test -p nc-gym-card --lib -- proof::compare::payments::tests::limit > ../logs/red-lib.log 2>&1
cargo test -p nc-gym-card --test proof-check -- version_5:: > ../logs/red-check.log 2>&1; cd ..
s red
cd repo; git rev-parse --short=8 HEAD; git status --short | wc -l
for x in invariants oracle kills matrix determinism; do t=$SECONDS; target/release/card-year attack $x --scale fast > ../logs/$x-fast.log 2>&1; echo "$x exit $? $((SECONDS-t)) s $(grep -m1 cases: ../logs/$x-fast.log)"; done; cd ..
s suites
timeout 1500 python3 /home/julian/Projects/nanocrick-notes/out/v5/m2/plants1.py plants run > logs/plants-author.log 2>&1; echo author $?
s plants1
timeout 1500 python3 mine.py plants run > logs/plants-mine.log 2>&1; echo mine $?
s endA
