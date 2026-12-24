#!/usr/bin/env bash
# Every 5 s: lowers the CPU and disk priority of this session's mutation hunts and scratch builds, so that lanes about to land go first.
# Touches only processes whose working directory or program lies in card-year-run/mutants or card-year-run/scratch.
while :; do
  for p in $(ls /proc | grep -E '^[0-9]+$'); do
    d=$(readlink /proc/$p/cwd 2>/dev/null); e=$(readlink /proc/$p/exe 2>/dev/null)
    case "$d$e" in *card-year-run/mutants*|*card-year-run/scratch*)
      n=$(awk '{print $19}' /proc/$p/stat 2>/dev/null); [ "${n:-0}" -lt 15 ] 2>/dev/null && { renice -n 15 -p $p; ionice -c3 -p $p; } >/dev/null 2>&1;; esac
  done; sleep 5
done
