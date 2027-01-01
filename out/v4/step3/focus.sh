#!/bin/bash
r=0
cargo test -p nc-gym-card --lib --no-fail-fast -- proof::kills:: proof::matrix:: || r=1
cargo test -p nc-gym-card --test proof-kill --no-fail-fast || r=1
cargo test -p nc-gym-card --test proof-matrix --no-fail-fast -- expiry:: fees:: each_scale every_stream which_streams || r=1
cargo test -p nc-gym-card --test proof-evidence --no-fail-fast -- mutants:: || r=1
cargo test -p nc-gym-card --test proof-compare --no-fail-fast -- without_a_stop || r=1
exit $r
