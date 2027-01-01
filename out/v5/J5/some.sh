#!/bin/bash
# The tests this lane touches.
r=0
cargo test -p nc-gym-card --lib --no-fail-fast -- proof::check proof::compare proof::probe || r=1
cargo test -p nc-gym-card --no-fail-fast --test proof-check --test proof-compare || r=1
exit $r
