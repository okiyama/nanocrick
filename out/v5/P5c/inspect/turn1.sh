#!/bin/bash
# plants of mine.py in clone p; then the whole of proof-matrix and the matrix tests of the library with a plant that no named test sees
cd ~/projects/cy-scratch/insp-suites.PurY/p; L=~/projects/nanocrick-notes/out/v5/P5c/inspect/logs
python3 ../../../nanocrick-notes/out/v5/P5c/inspect/mine.py . run > $L/plants.log 2>&1
PLANT=PROCESS-FAILURE-IGNORED cargo test -p nc-gym-card --test proof-matrix > $L/process-ignored.log 2>&1
PLANT=PROCESS-FAILURE-IGNORED cargo test -p nc-gym-card --lib proof::matrix > $L/process-ignored-lib.log 2>&1
