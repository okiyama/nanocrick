#!/bin/bash
# focus6.sh : the tests that read the documents or hold PROOF-676.
r=0
cargo test -p nc-gym-card --lib --no-fail-fast -- proof::compare::payments:: proof::check:: || r=1
cargo test -p nc-gym-card --test proof-check --no-fail-fast || r=1
exit $r
