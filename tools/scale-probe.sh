#!/usr/bin/env bash
# A probe of growth in accounts, not a measurement: January 2028 at the parameters of the set `year` (rules version 2),
# with ACCOUNTS accounts and 256 approval slots per account. Not part of the repository.
# usage: scale-probe.sh BIN ACCOUNTS [oracle]
set -u
BIN=$1; N=$2; ORACLE=${3:-no}
OUT=$HOME/projects/card-year-run/scratch/scale; D=$OUT/run-$N; L=$OUT/probe-$N.out
rm -rf "$D"; : > "$L"
raw() { python3 -c 'import time; print(time.clock_gettime(time.CLOCK_MONOTONIC_RAW))'; }
timed() { # label, command...
  local label=$1; shift; local t0 t1 rc
  t0=$(raw); /usr/bin/time -f "%M" -o "$OUT/rss.$N" "$@" > "$OUT/out.$N" 2> "$OUT/err.$N"; rc=$?; t1=$(raw)
  printf "%-28s exit %d  %7.1f s raw  max RSS %6.0f MB  load %s\n" "$label" $rc "$(python3 -c "print($t1-$t0)")" \
    "$(python3 -c "print($(tail -1 "$OUT/rss.$N")/1024)")" "$(cut -d' ' -f1 /proc/loadavg)" >> "$L"
  return $rc
}
echo "accounts $N; $($HOME/projects/card-year-run/tools/now.sh)" >> "$L"
timed generate "$BIN" generate --world year --accounts "$N" --end-date 2028-01-31 --approvals-per-account 256 --dir "$D" || { tail -3 "$OUT/err.$N" >> "$L"; exit 2; }
ls -l "$D" | awk '{print "   ", $5, $9}' >> "$L"
timed run "$BIN" run --dir "$D"; grep -E "^(records|epochs|digest|ticks|start)" "$OUT/out.$N" | sed 's/^/    /' >> "$L"; d1=$(awk '$1=="digest"{print $2}' "$OUT/out.$N")
tail -2 "$OUT/err.$N" | sed 's/^/    err: /' >> "$L"
du -sm "$D" | awk '{print "    run directory MB:", $1}' >> "$L"
timed check "$BIN" check "$D"; tail -2 "$OUT/out.$N" | sed 's/^/    /' >> "$L"
if [ "$ORACLE" = oracle ]; then timed "compare (oracle), last" "$BIN" compare "$D" --epochs last; tail -3 "$OUT/out.$N" | sed 's/^/    /' >> "$L"; tail -2 "$OUT/err.$N" | sed 's/^/    err: /' >> "$L"; fi
timed "run, 12 seeded kills" "$BIN" run --dir "$D" --kill-seed 7 --kills 12; d2=$(awk '$1=="digest"{print $2}' "$OUT/out.$N")
grep -E "^(kills|digest)" "$OUT/out.$N" | sed 's/^/    /' >> "$L"; tail -2 "$OUT/err.$N" | sed 's/^/    err: /' >> "$L"
[ -n "$d1" ] && [ "$d1" = "$d2" ] && echo "    digests equal with and without kills" >> "$L" || echo "    DIGESTS DIFFER or missing: '$d1' '$d2'" >> "$L"
rm -rf "$D"; echo "done; $($HOME/projects/card-year-run/tools/now.sh)" >> "$L"
