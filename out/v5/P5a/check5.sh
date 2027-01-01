#!/bin/bash
set -o pipefail; r=0; trap "r=1" ERR; trap "exit \$r" EXIT
cargo test -p nc-gym-card --no-fail-fast --lib -- proof::
cargo test -p nc-gym-card --no-fail-fast --test proof-check
cargo test -p nc-gym-card --no-fail-fast --test proof-core
