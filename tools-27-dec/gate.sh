#!/usr/bin/env bash
# The "Green before merge" gate of AGENTS.md, every leg, run serially in one worktree.
# usage: gate.sh WORKTREE LOGDIR [FIRST_LEG]   (FIRST_LEG resumes an interrupted run; earlier legs keep their lines in summary.txt)
set -u
export PATH="$HOME/.cargo/bin:$PATH"
unset NC_RUST_BIN NC_RUST_FAULT_BIN NC_DATAGEN_BIN NC_SIM_SEED NC_SIM_CASES NC_SIM_RESULTS NC_CONFORMANCE_TIMEOUT_S
W="$1"; L="$2"; first="${3:-1}"; mkdir -p "$L"; cd "$W" || exit 2
{ echo "gate in $W at $(git rev-parse HEAD) ($(git status --porcelain --untracked-files=no | wc -l) tracked files changed), from leg $first"
  echo "$(date -Is) $(uname -srm) $(nproc) cores; $(rustc --version); $(cc --version | head -1)"
  echo "cobc: $(command -v cobc || echo missing)  strace: $(command -v strace || echo missing)  load: $(cut -d' ' -f1-3 /proc/loadavg)"; } | tee -a "$L/summary.txt"
fail=0
step() { local name="$1"; shift; [ "${name%%-*}" -ge "$first" ] || return 0; local t0=$SECONDS
  timeout 4h "$@" > "$L/$name.log" 2>&1; local rc=$?
  local tests; tests=$(grep "^test result" "$L/$name.log" | awk '{p+=$4; f+=$6; i+=$8} END {if (NR) printf "passed %d failed %d ignored %d (%d targets)", p, f, i, NR}')
  printf "%-22s exit %-3d %5d s  %s\n" "$name" $rc $((SECONDS-t0)) "$tests" | tee -a "$L/summary.txt"
  grep -E "^test .* FAILED|could not compile|^error(\[|:)|unavailable|UNAVAILABLE" "$L/$name.log" | sort | uniq -c | head -20 | cut -c1-220 | tee -a "$L/summary.txt"
  [ $rc = 0 ] || fail=1; }
step 1-workspace     cargo test --workspace --no-fail-fast
step 2-cli-fault     cargo test -p nc-cli --features fault-inject --no-fail-fast
step 3-quickstart    cargo run -p nanocrick --example quickstart
step 4-dst           cargo test -p nanocrick-dst --no-fail-fast
step 5-conformance   cargo test -p nc-conformance -p nc-layout --no-fail-fast
step 6-gym-fraud     cargo test -p nc-gym-fraud --no-fail-fast
step 7-card-year     cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast
step 7-card-settle-rel cargo test --release -p nc-gym-card --test settle   # Julian, 30 Dec: part of the card-year leg (ENGINE-SETTLE-087 holds only in a build without debug assertions)
step 8-zoo-ants      cargo test -p nc-ants --no-fail-fast
step 9-zoo-petri     cargo test -p nc-petri --no-fail-fast
echo "$(date -Is) load: $(cut -d' ' -f1-3 /proc/loadavg)" | tee -a "$L/summary.txt"
echo "GATE legs $first-9 $([ $fail = 0 ] && echo GREEN || echo RED)" | tee -a "$L/summary.txt"
exit $fail
