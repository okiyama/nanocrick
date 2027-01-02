#!/bin/bash
# The whole card-year leg at the head, to be run with the machine alone. leg.sh CLONE LOG
. "$(dirname "$0")/env.sh"; cd "$1" || exit 2; L=$2
mark() { { echo "== $1"; git rev-parse HEAD; git status --short; tail -1 ~/projects/clock.log; } >> "$L"; }
: > "$L"; mark start
cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast >> "$L" 2>&1; echo "== exit $?" >> "$L"
mark end; echo "== LEG DONE" >> "$L"
