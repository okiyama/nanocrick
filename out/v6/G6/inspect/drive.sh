#!/bin/bash
# drive.sh CLONE WORK MODE: feeds runner.sh through one shared slot at a time until it is done.
here=$(cd "$(dirname "$0")" && pwd)
for n in $(seq 1 60); do
  ~/projects/slot.sh "$here/runner.sh" "$1" "$2" 420 "$3" > "$2/drive-$3-$n.out" 2>&1
  grep -q "all done" "$2/drive-$3-$n.out" && { echo "drive $3 done after $n slots"; exit 0; }
done
echo "drive $3 gave up"
