#!/usr/bin/env bash
# Runs a heavy command when one of N machine-wide slots is free, so that suites do not starve each other.
# usage: slot.sh COMMAND [ARG...]      (exit code of the command; prints one line when it had to wait)
N=${CARD_SLOTS:-6}; dir=/home/julian/projects/card-year-run/slots; mkdir -p "$dir"; t0=$(cut -d. -f1 /proc/uptime); waited=0
while true; do
  for i in $(seq 1 "$N"); do
    # -o: the command does not inherit the lock, so a process left behind by a test cannot keep the slot
    flock -n -o -E 217 "$dir/$i" "$@"; rc=$?
    if [ $rc -ne 217 ]; then [ $waited = 1 ] && echo "slot.sh: slot $i was free after a wait; started and ended" >&2; exit $rc; fi
  done
  waited=1; sleep 2
done
