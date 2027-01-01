#!/bin/bash
# green2.sh : at the head, every test binary this lane touched, and the 4 release cases of the allocation test.
cargo test -p nc-gym-card --no-fail-fast --test proof-matrix
cargo test -p nc-gym-card --no-fail-fast --test proof-kill
cargo test -p nc-gym-card --no-fail-fast --test proof-evidence -- mutants::the_ mutants::each mutants::every mutants::no_two mutants::a_list
cargo test -p nc-gym-card --no-fail-fast --test proof-compare -- without_a_stop
cargo test -p nc-gym-card --no-fail-fast --test alloc
cargo test -p nc-gym-card --no-fail-fast --lib
cargo test --release -p nc-gym-card --test alloc -- --include-ignored scale_release nothing_allocates
