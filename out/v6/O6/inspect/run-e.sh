#!/bin/bash
# run-e.sh OUT ID: runs the 37 runs at version 6 of module insp_37 in every program of OUT/ID.
d=$1/$2; : > "$d/run.log"
for b in "$d"/*.bin; do
  echo "### $(basename "$b")" >> "$d/run.log"
  ( cd "$d" && prlimit --core=1:1 timeout 120 "$b" insp_37 >> run.log 2>&1; echo "### exit $?" >> run.log )
done
grep -E '^test .* \.\.\. ' "$d/run.log" | sed 's/ \.\.\. / /' | awk '{print $3, $2}' | sort | uniq > "$d/result"
echo "$2: $(grep -c '^FAILED' "$d/result") red, $(grep -c '^ok' "$d/result") green"
