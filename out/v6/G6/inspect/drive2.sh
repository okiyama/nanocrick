#!/bin/bash
# drive2.sh CLONE WORK: the whole-program round, then Z216 over every program, one slot at a time.
here=$(cd "$(dirname "$0")" && pwd)
"$here/drive.sh" "$1" "$2" named; "$here/drive.sh" "$1" "$2" whole
for n in $(seq 1 40); do
  ~/projects/slot.sh "$here/z216.sh" "$1" "$2" 200 > "$2/drive-z216-$n.out" 2>&1
  grep -q "all done" "$2/drive-z216-$n.out" && { echo "z216 done after $n slots"; exit 0; }
done
echo "z216 gave up"
