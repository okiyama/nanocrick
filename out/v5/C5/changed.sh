#!/usr/bin/env bash
# changed.sh WORKTREE : `limits` run with version 4 up to the savepoint E and with version 5 from there, for E = 1, 183 and
# 214 (the last before the first LIMIT_SET): each must end with the digest of `limits`. E = 215 must be refused with exit
# code 64 and CARD-E-VERSION and leave every file of the directory as it was. Release program built before. Machine alone:
#   flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash changed.sh WORKTREE
set -u
W="$1"; cd "$W" || exit 2; M="$W/target/c5/changed"; mkdir -p "$M"; O="$M/changed.txt"; B="$W/target/release/card-year"
LIMITS=a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142
{ echo "changed runs in $W at $(git rev-parse HEAD) ($(git status --porcelain --untracked-files=no | wc -l) tracked files changed)"
  echo "program $(sha256sum "$B" | cut -c1-16); clock $(tail -1 ~/projects/clock.log)"; } | tee -a "$O"
bad=0
files() { (cd "$1" && find . -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -c1-16); }
for E in 1 183 214 215; do
  D="$M/e$E"; rm -rf "$D"
  "$B" generate --world limits --dir "$D" > "$M/e$E.generate.log" 2>&1 || bad=1
  before=$(files "$D")
  "$B" run --dir "$D" --apply-rules 4 --stop-at-epoch "$E" > "$M/e$E.first.log" 2>&1; first=$?
  if [ "$E" = 215 ]; then
    after=$(files "$D"); verdict=REFUSED
    [ $first = 64 ] && grep -q 'CARD-E-VERSION' "$M/e$E.first.log" && [ "$before" = "$after" ] || { verdict=NOT-AS-EXPECTED; bad=1; }
    echo "E=$E first exit $first files $before -> $after $(grep -m1 -o 'CARD-E-[A-Z]*' "$M/e$E.first.log") $verdict" | tee -a "$O"; continue
  fi
  "$B" check "$D" > "$M/e$E.check.log" 2>&1; check=$?
  "$B" run --dir "$D" > "$M/e$E.second.log" 2>&1; second=$?
  "$B" check "$D" > "$M/e$E.check2.log" 2>&1; check2=$?
  "$B" compare "$D" --epochs all > "$M/e$E.compare.log" 2>&1; compare=$?
  got=$(awk '$1=="digest"{d=$2} END{print d}' "$M/e$E.second.log"); verdict=SAME
  [ "$got" = "$LIMITS" ] && [ "$first$check$second$check2$compare" = 00000 ] || { verdict=NOT-AS-EXPECTED; bad=1; }
  echo "E=$E exits first $first check $check second $second check $check2 compare $compare; $(grep -m1 '^stopped' "$M/e$E.first.log"); $(grep -m1 '^start' "$M/e$E.second.log"); $(grep -m1 '^violations' "$M/e$E.check.log") / $(grep -m1 '^violations' "$M/e$E.check2.log"); $(tail -1 "$M/e$E.compare.log" | cut -c1-60); ${got:-none} $verdict" | tee -a "$O"
done
echo "clock $(tail -1 ~/projects/clock.log)" | tee -a "$O"; echo "CHANGED $([ $bad = 0 ] && echo AS-EXPECTED || echo NOT-AS-EXPECTED)" | tee -a "$O"; exit $bad
