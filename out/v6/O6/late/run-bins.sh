#!/bin/bash
# run-bins.sh WORKTREE BUILDLOG LOG [ARGS...] : runs every test program that BUILDLOG names as built
# (cargo's "Executable" lines), from the oracle's directory, and writes LOG. For a slot.
cd "$1" || exit 2; W=$PWD; build=$2; log=$3; shift 3
{ echo "head $(git rev-parse --short HEAD)"; git status --short; tail -1 ~/projects/clock.log; } > "$log"
grep -o 'Executable.*(.*)' "$build" | sed 's/.*(\(.*\))/\1/' | while read -r exe; do
  echo "== $exe" >> "$log"
  case $exe in /*) ;; *) exe="$W/$exe" ;; esac
  (cd gym/card-year/oracle && timeout 300 "$exe" "$@") >> "$log" 2>&1
done
grep -E '^test result' "$log" | awk '{p+=$4; f+=$6; n++} END {print "TOTAL: "n" programs, "p" passed, "f" failed"}' | tee -a "$log"
