#!/bin/bash
# clone f: the floors of `kills` at `release` and `long` are 1; every test that reads the table
cd ~/projects/cy-scratch/insp-suites.PurY/f; L=~/projects/nanocrick-notes/out/v5/P5c/inspect/logs
cargo test --no-fail-fast -p nc-gym-card --lib --test proof-kill --test proof-evidence > $L/floors-1.log 2>&1
