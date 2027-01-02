#!/bin/bash
# plants-run.sh OUT ID...: runs the named tests of each built plant (no cargo; the copied programs).
# One call is one short piece for a shared slot. Writes OUT/ID/run.log and OUT/ID/result.
OUT=$1; shift
for id in "$@"; do
  d=$OUT/$id; [ -d "$d" ] || continue
  : > "$d/run.log"
  for b in $(awk '$1!="NOBIN"{print $1}' "$d/map" | sort -u); do
    filters=$(awk -v b="$b" '$1==b{print $2}' "$d/map" | tr '\n' ' ')
    echo "### $b: $filters" >> "$d/run.log"
    ( cd "$d" && prlimit --core=1:1 timeout 240 "./$b.bin" $filters >> run.log 2>&1; echo "### exit $?" >> run.log )
  done
  grep -E '^test .* \.\.\. ' "$d/run.log" | sed 's/ \.\.\. / /' | awk '{print $3, $2}' | sort | uniq > "$d/result"
  echo "$id: $(grep -c '^FAILED' "$d/result") red, $(grep -c '^ok' "$d/result") green"
done
