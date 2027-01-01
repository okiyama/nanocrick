#!/bin/bash
S=/home/julian/Projects/nanocrick-notes/out/v4/step4; export AT=$(cat $S/clone-dir.txt)/r
$S/held.sh leg 3600 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast
$S/held.sh settle-release 600 cargo test --release -p nc-gym-card --test settle
