#!/usr/bin/env bash
# Crude kill loop from outside, by hand, on the card-year binary. Not part of the repository and not replayable:
# the delays are seeded, where they land is not. usage: extkill.sh BIN SEED ROUNDS [extra run flags...]
set -u
BIN=$1; SEED=$2; ROUNDS=$3; shift 3
REF=fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c
SRC=$HOME/projects/card-year-run/scratch/verify-slice
OUT=$HOME/projects/card-year-run/scratch/extkill-$SEED
rm -rf "$OUT"; mkdir -p "$OUT"
RANDOM=$SEED
bad=0; kills_total=0; after_commit=0
for r in $(seq 1 "$ROUNDS"); do
  D=$OUT/r$r; mkdir -p "$D"
  cp "$SRC/ingress.bin" "$SRC/ingress.manifest" "$D/"
  kills=0; lives=0; code=-1
  while :; do
    lives=$((lives+1))
    "$BIN" run --dir "$D" "$@" > "$D/out.$lives" 2> "$D/err.$lives" &
    pid=$!
    if [ "$lives" -le 6 ]; then
      ms=$(( (RANDOM % 2950) + 50 ))
      sleep "$(awk "BEGIN{printf \"%.3f\", $ms/1000}")"
      if kill -0 "$pid" 2>/dev/null; then
        kill -9 "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
        kills=$((kills+1))
        ep=$(grep -c '^epoch' "$D/epochs.tsv" 2>/dev/null || echo 0)
        [ "$ep" -gt 0 ] && after_commit=$((after_commit+1))
        echo "round $r life $lives killed after $ms ms; epoch lines so far $ep" >> "$OUT/log"
        continue
      fi
    fi
    wait "$pid"; code=$?
    break
  done
  kills_total=$((kills_total+kills))
  digest=$(awk '$1=="digest"{print $2}' "$D/out.$lives")
  start=$(awk '$1=="start"{$1="";print}' "$D/out.$lives")
  verdict=ok
  [ "$code" = 0 ] || verdict="EXIT $code"
  [ "$digest" = "$REF" ] || verdict="$verdict DIGEST ${digest:-none}"
  "$BIN" check "$D" > "$D/check.out" 2>&1 || verdict="$verdict CHECK-FAILED"
  if [ "$r" -le 3 ]; then "$BIN" compare "$D" --epochs all > "$D/compare.out" 2>&1 || verdict="$verdict COMPARE-FAILED"; fi
  [ "$verdict" = ok ] || { bad=$((bad+1)); tail -3 "$D/err.$lives" | sed "s/^/   err: /"; }
  echo "round $r: kills $kills, lives $lives, last start:$start -> $verdict"
done
echo "rounds $ROUNDS, kills landed $kills_total, of them after a first commit $after_commit, rounds not ok: $bad"
