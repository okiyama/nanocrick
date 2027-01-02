#!/bin/bash
# plants-drive.sh OUT WAITFILE: feeds the built plants to the shared slots, six a piece, one piece
# waiting or running at a time. Starts when WAITFILE holds a line "exit" (the run before it has ended).
OUT=$1; WAITFILE=$2; HERE=$(cd "$(dirname "$0")" && pwd)
until grep -q '^exit' "$WAITFILE" 2>/dev/null; do sleep 5; done
ids=($(ls "$OUT" | grep '^I' | sort))
for ((i=0; i<${#ids[@]}; i+=6)); do
  piece=("${ids[@]:i:6}")
  todo=(); for id in "${piece[@]}"; do [ -s "$OUT/$id/result" ] || todo+=("$id"); done
  [ ${#todo[@]} -eq 0 ] && continue
  echo "piece ${todo[*]}: clock $(tail -1 ~/projects/clock.log)"
  ~/projects/slot.sh timeout 590 "$HERE/plants-run.sh" "$OUT" "${todo[@]}"
done
echo "drive done"
