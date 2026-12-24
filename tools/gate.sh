#!/usr/bin/env bash
# The gate of AGENTS.md ("Green before merge") for a branch that touches the workspace manifest and gym/card-year,
# run serially in one worktree. usage: gate.sh WORKTREE LOGDIR [--clean] [--no-publish]
# Each step writes LOGDIR/<n>-<name>.log; the summary goes to LOGDIR/summary.txt and to stdout.
# Seconds are by CLOCK_MONOTONIC_RAW (this machine's adjusted clocks run 10 % fast).
set -u
W="$1"; L="$2"; shift 2
clean=0; publish=1
for a in "$@"; do case "$a" in --clean) clean=1;; --no-publish) publish=0;; esac; done
mkdir -p "$L"; cd "$W" || exit 2
raw() { python3 -c 'import time; print(time.clock_gettime(time.CLOCK_MONOTONIC_RAW))'; }
{ echo "gate in $W at $(git rev-parse --short HEAD) ($(git status --porcelain --untracked-files=no | wc -l) tracked files changed)"; "$(dirname "$0")/now.sh"; } | tee "$L/summary.txt"
[ $clean = 1 ] && { cargo clean >/dev/null 2>&1; echo "target removed (clean build)" | tee -a "$L/summary.txt"; }
step() { # name, command...
  local name="$1"; shift; local t0; t0=$(raw)
  "$@" > "$L/$name.log" 2>&1; local rc=$?
  local t1; t1=$(raw)
  local tests; tests=$(grep "test result" "$L/$name.log" | awk '{p+=$4; f+=$6; i+=$8} END {if (NR) printf "passed %d failed %d ignored %d", p, f, i}')
  printf "%-28s exit %d  %6.0f s  %s\n" "$name" $rc "$(python3 -c "print($t1-$t0)")" "$tests" | tee -a "$L/summary.txt"
  grep -E "^test .* FAILED|could not compile|^error(\[|:)" "$L/$name.log" | sort | uniq -c | head -12 | cut -c1-200 | tee -a "$L/summary.txt"
  return $rc
}
fail=0
step 1-workspace        cargo test --workspace --no-fail-fast || fail=1
step 2-cli-fault-inject cargo test -p nc-cli --features fault-inject --no-fail-fast || fail=1
step 3-quickstart       cargo run -p nanocrick --example quickstart || fail=1
step 4-card-year        cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast || fail=1
if [ $publish = 1 ]; then
  rm -rf "$HOME"/.cargo/registry/src/-*/nanocrick-* 2>/dev/null
  P="$W/target/publish-dry-run-$$"; rm -rf "$P"
  step 5-publish-dry-run cargo publish --workspace --dry-run --target-dir "$P" || fail=1
  rm -rf "$P"
fi
"$(dirname "$0")/now.sh" | tee -a "$L/summary.txt"
echo "GATE $([ $fail = 0 ] && echo GREEN || echo RED)" | tee -a "$L/summary.txt"
exit $fail
