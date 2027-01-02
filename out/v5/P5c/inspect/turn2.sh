#!/bin/bash
# five mutants and M-LIMIT-MEMORY by themselves; then the release build of the allocation test
W=~/projects/cy-scratch/insp-suites.PurY; I=~/projects/nanocrick-notes/out/v5/P5c/inspect
python3 $I/one.py $W/repo M-LIMIT-ISSUER-AT-VERSION-4 M-LIMIT-CHAIN-OF-THE-MANIFEST M-LIMIT-SET-AGAIN-REJECTED M-LIMIT-LEDGER-TOO M-LIMIT-TAKEN-ENTRY M-LIMIT-MEMORY > $I/logs/mutants.log 2>&1
cd $W/repo; cargo test --release -p nc-gym-card --test alloc -- --ignored --exact scale_release_no_operator_and_no_tick_of_the_handler_allocates_in_any_case > $I/logs/alloc-release.log 2>&1
