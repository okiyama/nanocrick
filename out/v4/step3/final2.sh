#!/bin/bash
S=/home/julian/Projects/nanocrick-notes/out/v4/step3; export AT=$(cat $S/clone-dir.txt)/fin
$S/held.sh leg 3600 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast || exit 1
$S/held.sh settle-release 600 cargo test --release -p nc-gym-card --test settle
$S/held.sh mutants 7200 cargo test -p nc-gym-card --test proof-evidence -- --ignored --exact mutants::the_mutants_of_rules_version_4_are_killed --nocapture
$S/held.sh ignored-long 5400 $S/ignored.sh long
