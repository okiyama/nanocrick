#!/bin/bash
# What the look at the manifest before the lock costs a run that names a partition. $1 = release binary, $2 = scratch dir.
B=$1; W=$2; mkdir -p "$W"; cd "$W" || exit 1
"$B" generate --world year --dir y > /dev/null; ls -l y/ingress.bin
t() { for i in 1 2 3; do /usr/bin/env bash -c 'TIMEFORMAT=%R; time "$@" > /dev/null' _ "$@"; done; }
"$B" run --dir y > /dev/null
echo "a finished year run again, without a partition (s)"; t "$B" run --dir y
echo "with --partition 1,1,1 (s)"; t "$B" run --dir y --partition 1,1,1
rm -rf "$W"
