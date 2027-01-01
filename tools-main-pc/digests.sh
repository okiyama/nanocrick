#!/usr/bin/env bash
# The digest runs of out/handoff/RETEST.md section 1.3, in one worktree, one after another.
# usage: digests.sh WORKTREE TABLE     TABLE lines: NAME|EXPECTED-DIGEST|kill (or -)|ARGS of `card-year run`
# Writes WORKTREE/target/move/digests.txt (one line a run) and a log for each run beside it.
set -u
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"
unset NC_RUST_BIN NC_RUST_FAULT_BIN NC_DATAGEN_BIN NC_SIM_SEED NC_SIM_CASES NC_SIM_RESULTS NC_CONFORMANCE_TIMEOUT_S
W="$1"; T="$2"; cd "$W" || exit 2; M="$W/target/move"; mkdir -p "$M"; O="$M/digests.txt"
{ echo "digests in $W at $(git rev-parse HEAD) ($(git status --porcelain --untracked-files=no | wc -l) tracked files changed)"
  echo "$(date -Is) $(uname -srm) $(nproc) cores; $(rustc --version); load $(cut -d' ' -f1-3 /proc/loadavg)"; } | tee -a "$O"
t0=$SECONDS; cargo build --release -p nc-gym-card > "$M/build.log" 2>&1; rc=$?
echo "build exit $rc $((SECONDS-t0)) s" | tee -a "$O"; [ $rc = 0 ] || exit 1
B="$W/target/release/card-year"; bad=0
one() { local name="$1" want="$2"; shift 2; local t0=$SECONDS
  timeout 1h "$B" run "$@" --dir "$M/$name" > "$M/$name.run.log" 2>&1; local rc=$?
  local got; got=$(awk '$1=="digest"{d=$2} END{print d}' "$M/$name.run.log")
  local verdict=SAME; [ "$got" = "$want" ] || { verdict=DIFFERENT; bad=1; }; [ $rc = 0 ] || bad=1
  printf "%-44s exit %-3d %4d s  %s  %s\n" "$name" $rc $((SECONDS-t0)) "${got:-none}" "$verdict" | tee -a "$O"; }
judge() { local name="$1" t0=$SECONDS
  timeout 1h "$B" check "$M/$name" > "$M/$name.check.log" 2>&1; local c=$?
  timeout 1h "$B" compare "$M/$name" --epochs all > "$M/$name.compare.log" 2>&1; local p=$?
  [ $c = 0 ] && [ $p = 0 ] || bad=1
  printf "%-44s check exit %d (%s)  compare exit %d (%s)  %d s\n" "$name" $c "$(grep -m1 '^violations' "$M/$name.check.log")" $p "$(head -1 "$M/$name.compare.log" | cut -c1-60)" $((SECONDS-t0)) | tee -a "$O"; }
while IFS='|' read -r name want kill args; do
  case "$name" in ''|'#'*) continue;; esac
  # shellcheck disable=SC2086
  one "$name" "$want" $args
  judge "$name"
  # shellcheck disable=SC2086
  [ "$kill" = kill ] && one "$name-kill7" "$want" $args --kill-seed 7
done < "$T"
echo "$(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg)" | tee -a "$O"
echo "DIGESTS $([ $bad = 0 ] && echo ALL-SAME || echo NOT-ALL-SAME)" | tee -a "$O"; exit $bad
