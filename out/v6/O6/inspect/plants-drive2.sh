#!/bin/bash
# plants-drive2.sh OUT DRIVELOG: after plants-drive.sh has ended (its log says "drive done"), runs the
# measuring variant M01 and the whole-suite plants X01.., three a piece, one piece at a time.
OUT=$1; LOG=$2; HERE=$(cd "$(dirname "$0")" && pwd)
until grep -q '^drive done' "$LOG" 2>/dev/null; do sleep 5; done
~/projects/slot.sh timeout 590 "$HERE/plants-run.sh" "$OUT" M01
ids=($(ls "$OUT" | grep '^X' | sort))
for ((i=0; i<${#ids[@]}; i+=3)); do
  ~/projects/slot.sh timeout 590 "$HERE/plants-run-whole.sh" "$OUT" "${ids[@]:i:3}"
done
echo "drive2 done"
