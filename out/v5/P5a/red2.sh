#!/bin/bash
set -o pipefail; r=0; trap "r=1" ERR; trap "exit \$r" EXIT
cargo test -p nc-gym-card --no-fail-fast --test proof-check --  limits::vl5 version_5::
cargo test -p nc-gym-card --no-fail-fast --test proof-core -- expiry::a_run_of
