#!/bin/bash
set -o pipefail; r=0; trap "r=1" ERR; trap "exit \$r" EXIT
cargo test -p nc-gym-card --no-fail-fast --lib -- proof::check
cargo test -p nc-gym-card --no-fail-fast --test proof-check --  limits:: version_5:: version_4:: expiry:: late_fees:: overtaken::
cargo test -p nc-gym-card --no-fail-fast --test proof-core -- expiry:: fees:: a_first_part_that_checks
