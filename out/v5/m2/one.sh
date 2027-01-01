#!/bin/bash
r=0
cargo test -p nc-gym-card --lib --no-fail-fast -- proof::compare::payments::tests::limit proof::probe || r=1
cargo test -p nc-gym-card --no-fail-fast --test proof-check -- version_5:: || r=1
exit $r
