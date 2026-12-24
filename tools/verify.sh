#!/usr/bin/env bash
# Rebuilds the card-year crates from their sources and runs every test of both packages.
# The wall clock of this WSL2 machine steps backwards under load (36 s seen), and cargo then keeps stale
# binaries: so the fingerprints of the two crates are deleted first. usage: verify.sh [--release] [dir]
set -u
prof=debug; flag=""
if [ "${1:-}" = "--release" ]; then prof=release; flag=--release; shift; fi
cd "${1:-$HOME/projects/nanocrick-card-year}" || exit 2
rm -rf target/$prof/.fingerprint/nc-gym-card-*
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6} CARGO_PROFILE_DEV_DEBUG=0
out=$(cargo test -q $flag -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast 2>&1)
echo "$out" | grep -E "^test .* FAILED|^---- .* ----|panicked at|^error|could not compile" | cut -c1-230 | head -40
echo "$out" | grep "test result" | awk '{p+=$4; f+=$6; i+=$8} END {print "TOTAL passed",p,"failed",f,"ignored",i}'
