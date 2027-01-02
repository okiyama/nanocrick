#!/bin/bash
# H-10: `card-year compare --epochs all|LIST` and a kill run fail with NC-E-INPUT-MISSING over a run directory whose
# ingress.bin is a RELATIVE symbolic link; `run`, `check-stream` and `compare --epochs last` accept the same directory
# (NC-GYM-CARD-ENGINE-RUN-159, NC-GYM-CARD-PROOF-222).
# usage: repro.sh REPO     (one slot use: ~/projects/slot.sh bash repro.sh REPO)
CY=$1/target/release/card-year
W=$(mktemp -d "${HUNT_TMP:-${TMPDIR:-/tmp}}/h10.XXXXXX"); cd "$W" || exit 1
x() { echo "\$ card-year $*"; timeout 120 $CY "$@" 2>&1 | tail -2 | sed "s|$W/||g" | cut -c1-260; echo "exit ${PIPESTATUS[0]}"; }
x run --fixture short --dir d
mv d/ingress.bin d/stream.bin && ln -s stream.bin d/ingress.bin && echo "\$ mv d/ingress.bin d/stream.bin; ln -s stream.bin d/ingress.bin"
x run --dir d                          # exit 0, the same digest
x check-stream d                       # exit 0
x compare d --epochs last              # exit 0
x compare d --epochs all               # the break: exit 66
x compare d --epochs 3                 # the break: exit 66
x run --dir d --kill-seed 1 --kills 2  # the break: exit 1
echo "left in d: $(ls d | tr '\n' ' ')"
# control: the same with an absolute link
x run --fixture short --dir e
mv e/ingress.bin e/stream.bin && ln -s "$W/e/stream.bin" e/ingress.bin && echo "\$ mv e/ingress.bin e/stream.bin; ln -s \$PWD/e/stream.bin e/ingress.bin   # control: absolute link"
x compare e --epochs all               # exit 0
cd /; rm -rf "$W"
