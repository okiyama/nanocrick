#!/bin/bash
S=/home/julian/Projects/nanocrick-notes/out/v4/step4; T=$(cat $S/clone-dir.txt)
( cd $T/p && python3 $S/runplants.py ) > $S/logs/plants.out 2>&1
( cd $T/r && $S/demos.sh ) > $S/logs/demos.out 2>&1
( cd $T/r && cargo test -p nc-gym-card --test proof-matrix -- prints_the_digests_the_readme_shows ) > $S/logs/red757.log 2>&1
true
