#!/bin/bash
# the trial merge (clone m): the mutant of the assembled chain against both tests, then the tests that look at lists and counts
W=~/projects/cy-scratch/insp-suites.PurY; I=~/projects/nanocrick-notes/out/v5/P5c/inspect
python3 $I/one.py $W/m M-LIMIT-CHAIN-OF-THE-MANIFEST M-LIMIT-CHAIN-OF-THE-MANIFEST=proof-change:a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four > $I/logs/merge-chain.log 2>&1
cd $W/m; cargo test --no-fail-fast -p nc-gym-card --lib --test proof-evidence --test proof-matrix --test proof-kill --test proof-change --test alloc > $I/logs/merge-tests.log 2>&1
