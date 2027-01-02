#!/bin/bash
# light.sh CMD...: for runs of the Python models and other scripts that build and test no Rust
# and start no program of the card year. Eight at a time, in the order they came, at the lowest
# priority, beside whatever else runs: they take no machine lock and hold up no other run.
# Not for cargo, not for card-year, not for anything whose time is measured.
L="${SLOT_DIR:-$HOME/projects}"
exec 6>"$L/lightq.lock"; flock 6
while :; do for i in 1 2 3 4 5 6 7 8; do exec 7>"$L/light$i.lock"; flock -n 7 && break 2; done; sleep 2; done
exec 6>&-
exec nice -n 19 "$@"
