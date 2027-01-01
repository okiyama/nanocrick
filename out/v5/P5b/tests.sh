#!/bin/bash
# tests.sh NAME [lane|all] : the tests of the lane, or --lib, proof-compare and proof-matrix whole, on the worktree as it stands. Under the machine lock.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd /home/julian/Projects/nanocrick-v5/gym/card-year || exit 1
L=/home/julian/Projects/nanocrick-notes/out/v5/P5b/logs/$1.log
t() { timeout 1500 cargo test -p nc-gym-card "$@" >> "$L" 2>&1; echo "exit $?" >> "$L"; }
{ git log --oneline -1; git status --short; echo "start $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)"; } > "$L"
if [ "$2" = lane ]; then
  t --lib -- limit version_5 versions_4_and_5 every_case every_scale_compares release_and_long ends_with_an_error that_panics oracle_is_given
  t --test proof-matrix -- limits:: limits_prints
  t --test proof-compare -- limit version_5 versions_4_and_5 on_the_ledger
  timeout 600 cargo test -p nc-gym-card-oracle --test late_fee -- at_version >> "$L" 2>&1; echo "exit $?" >> "$L"
else
  t --no-fail-fast --lib --test proof-compare --test proof-matrix
  timeout 600 cargo test -p nc-gym-card-oracle --test late_fee >> "$L" 2>&1; echo "exit $?" >> "$L"
fi
echo "end $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)" >> "$L"
