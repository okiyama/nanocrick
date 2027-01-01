#!/usr/bin/env bash
# slot.sh CMD...   runs CMD in one of three shared slots of this machine.
# For short runs that may have neighbours: named tests, plants, single examples, small card-year runs.
# A whole leg, a gate, mutants, a suite at release or long, and anything measured or pinned take the machine alone:
#   flock ~/projects/turnstile.lock flock ~/projects/machine.lock CMD...
# The turnstile lets a waiting exclusive run go before later shared ones, so it is not starved.
L="${SLOT_DIR:-$HOME/projects}"
while :; do for i in 1 2 3; do exec 7>"$L/slot$i.lock"; flock -n 7 && break 2; done; sleep 2; done
exec 9>"$L/turnstile.lock"; flock 9
exec 8>"$L/machine.lock"; flock -s 8
exec 9>&-
exec "$@"
