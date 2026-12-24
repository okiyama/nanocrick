#!/usr/bin/env bash
# Kills from outside, at moments nobody can replay, over the whole year at the rules version of the set `year`.
# Not part of the repository. usage: extkill-year.sh BIN SEED KILLS MAXDELAY_S
# One round: generate the year once, start `card-year run`, SIGKILL it after a seeded delay, start it again, KILLS times;
# then let it finish and compare the digest with REF, run `check` and `compare --epochs last`.
set -u
BIN=$1; SEED=$2; KILLS=$3; MAXD=$4
REF=4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c
OUT=$HOME/projects/card-year-run/scratch/extkill-year-$SEED
rm -rf "$OUT"; mkdir -p "$OUT"; D=$OUT/run
"$BIN" generate --world year --dir "$D" > "$OUT/generate.out" 2>&1 || { echo "generate failed"; exit 2; }
RANDOM=$SEED; kills=0; lives=0; code=-1
while :; do
  lives=$((lives+1))
  "$BIN" run --dir "$D" > "$OUT/out.$lives" 2> "$OUT/err.$lives" &
  pid=$!
  if [ "$kills" -lt "$KILLS" ]; then
    ms=$(( (RANDOM * 32768 + RANDOM) % (MAXD * 1000) + 500 ))
    sleep "$(awk "BEGIN{printf \"%.3f\", $ms/1000}")"
    if kill -0 "$pid" 2>/dev/null; then
      kill -9 "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
      kills=$((kills+1))
      ep=$(grep -c '' "$D/epochs.tsv" 2>/dev/null || echo 0)
      echo "life $lives killed after $ms ms; lines in epochs.tsv so far $ep" >> "$OUT/log"
      continue
    fi
  fi
  wait "$pid"; code=$?
  break
done
digest=$(awk '$1=="digest"{print $2}' "$OUT/out.$lives")
start=$(awk '$1=="start"{$1="";print}' "$OUT/out.$lives")
verdict=ok
[ "$code" = 0 ] || verdict="EXIT $code"
[ "$digest" = "$REF" ] || verdict="$verdict DIGEST ${digest:-none}"
"$BIN" check "$D" > "$OUT/check.out" 2>&1 || verdict="$verdict CHECK-FAILED"
"$BIN" compare "$D" --epochs last > "$OUT/compare.out" 2>&1 || verdict="$verdict COMPARE-FAILED"
cat "$OUT/log"
echo "kills $kills, lives $lives, last start:$start -> $verdict"
[ "$verdict" = ok ] || tail -3 "$OUT/err.$lives" | sed "s/^/   err: /"
rm -rf "$D"
