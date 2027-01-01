#!/bin/bash
r=0
cargo test -p nc-gym-card --lib --no-fail-fast -- proof::check:: proof::probe:: proof::compare::payments::tests::expiry || r=1
cargo test -p nc-gym-card --test proof-check --no-fail-fast || r=1
cargo test -p nc-gym-card --test proof-core --no-fail-fast -- expiry:: || r=1
cargo test -p nc-gym-card --test proof-compare --no-fail-fast -- expiry_case || r=1
exit $r
