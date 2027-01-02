#!/bin/bash
# plants-run-whole.sh OUT ID...: runs every test program of each whole-suite plant. One call is one
# short piece for a shared slot. Writes OUT/ID/run.log and OUT/ID/result.
OUT=$1; shift
for id in "$@"; do
  d=$OUT/$id; [ -d "$d" ] || continue
  : > "$d/run.log"
  for b in "$d"/*.bin; do
    echo "### $(basename "$b")" >> "$d/run.log"
    ( cd "$d" && prlimit --core=1:1 timeout 200 "$b" >> run.log 2>&1; echo "### exit $?" >> run.log )
  done
  grep -E '^test .* \.\.\. ' "$d/run.log" | sed 's/ \.\.\. / /' | awk '{print $3, $2}' | sort | uniq > "$d/result"
  echo "$id: $(grep -c '^FAILED' "$d/result") red, $(grep -c '^ok' "$d/result") green"
done
