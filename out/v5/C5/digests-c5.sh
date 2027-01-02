#!/usr/bin/env bash
# digests-c5.sh WORKTREE TABLE : the digest runs of the closing of version 5, one after another, with the release program
# that was built before (cargo build --release -p nc-gym-card). After NOTES/tools-main-pc/digests.sh; differences: no build
# here, a row may expect `new` (a digest nobody has recorded), a row may leave the comparison out (`-` in column 4), and
# the counts of the summary are kept. Run with the machine alone:
#   flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash digests-c5.sh WORKTREE TABLE
# TABLE lines: NAME|EXPECTED or new|kill or -|judge or -|ARGS of `card-year run`
set -u
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"
unset NC_RUST_BIN NC_RUST_FAULT_BIN NC_DATAGEN_BIN NC_SIM_SEED NC_SIM_CASES NC_SIM_RESULTS NC_CONFORMANCE_TIMEOUT_S
W="$1"; T="$2"; cd "$W" || exit 2; M="$W/target/c5/digests"; mkdir -p "$M"; O="$M/$(basename "$T" .table).txt"
B="$W/target/release/card-year"; [ -x "$B" ] || { echo "no $B"; exit 2; }
raw() { python3 -c 'import time; print(time.clock_gettime_ns(time.CLOCK_MONOTONIC_RAW)//1000000)'; }
{ echo "digests in $W at $(git rev-parse HEAD) ($(git status --porcelain --untracked-files=no | wc -l) tracked files changed), table $T"
  echo "program $(sha256sum "$B" | cut -c1-16) built $(stat -c %y "$B" | cut -c1-19)"
  echo "$(uname -srm) $(nproc) cores; $(rustc --version); load $(cut -d' ' -f1-3 /proc/loadavg)"
  echo "clock $(tail -1 ~/projects/clock.log)"; } | tee -a "$O"
bad=0
one() { local name="$1" want="$2"; shift 2; local t0; t0=$(raw)
  rm -rf "$M/$name"
  timeout 2h "$B" run "$@" --dir "$M/$name" > "$M/$name.run.log" 2>&1; local rc=$?
  local got; got=$(awk '$1=="digest"{d=$2} END{print d}' "$M/$name.run.log")
  local verdict=SAME; [ "$want" = new ] && verdict=NEW; [ "$want" = new ] || [ "$got" = "$want" ] || { verdict=DIFFERENT; bad=1; }; [ $rc = 0 ] || bad=1
  printf "%-40s exit %-3d %6d ms  %s  %s\n" "$name" $rc $(( $(raw) - t0 )) "${got:-none}" "$verdict" | tee -a "$O"
  grep -E '^(rules|stream|responses|states|flags|fees|late fees) ' "$M/$name.run.log" | sed 's/^/    /' | tee -a "$O"; }
judge() { local name="$1" t0; t0=$(raw)
  timeout 2h "$B" check "$M/$name" > "$M/$name.check.log" 2>&1; local c=$?
  timeout 2h "$B" compare "$M/$name" --epochs all > "$M/$name.compare.log" 2>&1; local p=$?
  timeout 1h "$B" report summary "$M/$name" > "$M/$name.summary.log" 2>&1
  [ $c = 0 ] && [ $p = 0 ] || bad=1
  printf "%-40s check exit %d (%s)  compare exit %d (%s | %s)  %d ms\n" "$name" $c "$(grep -m1 '^violations' "$M/$name.check.log")" $p "$(head -1 "$M/$name.compare.log" | cut -c1-40)" "$(tail -1 "$M/$name.compare.log" | cut -c1-60)" $(( $(raw) - t0 )) | tee -a "$O"; }
while IFS='|' read -r name want kill judged args; do
  case "$name" in ''|'#'*) continue;; esac
  # shellcheck disable=SC2086
  one "$name" "$want" $args
  [ "$judged" = judge ] && judge "$name"
  if [ "$kill" = kill ]; then
    [ "$want" = new ] && want=$(awk '$1=="digest"{d=$2} END{print d}' "$M/$name.run.log")
    # shellcheck disable=SC2086
    one "$name-kill7" "$want" $args --kill-seed 7
  fi
done < "$T"
echo "clock $(tail -1 ~/projects/clock.log)" | tee -a "$O"
echo "DIGESTS $([ $bad = 0 ] && echo ALL-SAME-OR-NEW || echo NOT-ALL-SAME)" | tee -a "$O"; exit $bad
