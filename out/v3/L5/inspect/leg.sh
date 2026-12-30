#!/bin/bash
# usage: leg.sh REPO OUTDIR ; run under the lock
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd $1; s=$(journalctl -k | grep -c 'PM: suspend'); echo "start $(date) suspends $s"
time timeout 3000 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast > $2/leg-inspector.log 2>&1; echo "leg exit $?"
time timeout 900 cargo test --release -p nc-gym-card --test settle > $2/release-settle.log 2>&1; echo "settle exit $?"
echo "end $(date) suspends $(journalctl -k | grep -c 'PM: suspend')"
