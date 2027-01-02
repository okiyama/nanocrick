#!/bin/bash
# slot.sh CMD...: run CMD in one of three shared slots, never beside a run that has the machine alone.
# Waiters take a slot in the order they came (slotq.lock), then pass the turnstile, which a
# waiting exclusive run holds shut, then hold machine.lock shared for the length of CMD.
# Exclusive form, for runs that count:  flock ~/projects/turnstile.lock flock ~/projects/machine.lock CMD
L="${SLOT_DIR:-$HOME/projects}"
exec 6>"$L/slotq.lock"; flock 6
while :; do for i in 1 2 3; do exec 7>"$L/slot$i.lock"; flock -n 7 && break 2; done; sleep 2; done
exec 6>&-
exec 9>"$L/turnstile.lock"; flock 9
exec 8>"$L/machine.lock"; flock -s 8
exec 9>&-
exec "$@"
