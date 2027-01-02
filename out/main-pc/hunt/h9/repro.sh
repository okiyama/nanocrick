#!/bin/bash
# H-9: `card-year compare DIR --epochs LIST` exits 0 over a directory that has lost its final state (no sp.a, no sp.b)
# when images/epoch-<last>.img is an image of ANOTHER run: neither exit 1 (NC-GYM-CARD-PROOF-732) nor 65 (PROOF-536/-537).
# usage: repro.sh REPO     (REPO has target/release/card-year; one slot use: ~/projects/slot.sh bash repro.sh REPO)
CY=$1/target/release/card-year
W=$(mktemp -d "${HUNT_TMP:-${TMPDIR:-/tmp}}/h9.XXXXXX"); cd "$W" || exit 1
x() { echo "\$ card-year $*"; timeout 120 $CY "$@" 2>&1 | tail -4 | cut -c1-260; echo "exit ${PIPESTATUS[0]}"; }
x run --fixture short --dir a
x run --fixture hostile-short --dir b
x run --accounts 3 --start-date 2028-01-01 --end-date 2028-01-08 --settlement-period-s 14400 --approvals-per-account 64 --keep-images 9 --dir c
# the file of b's savepoint pair that holds epoch 9 (epoch_id is the u64 at byte 32 of the header)
o9=b/sp.a; [ "$(python3 -c "import struct;print(struct.unpack('<Q',open('b/sp.b','rb').read(40)[32:40])[0])")" = 9 ] && o9=b/sp.b
rm a/sp.a a/sp.b; mkdir -p a/images; cp $o9 a/images/epoch-9.img
echo "\$ rm a/sp.a a/sp.b; mkdir -p a/images; cp $o9 a/images/epoch-9.img   # the last image of another run, same slot count"
x compare a --epochs 1                 # the break: exit 0
x compare a --epochs 1,2,3,4,5,6,7,8   # the break: exit 0
x check a                              # exit 66
x compare a --epochs 9                 # exit 65, right
cp c/images/epoch-9.img a/images/epoch-9.img; echo "\$ cp c/images/epoch-9.img a/images/epoch-9.img   # an image with another slot count"
x compare a --epochs 1                 # the break: exit 0
rm a/images/epoch-9.img; echo "\$ rm a/images/epoch-9.img   # control: no kept image"
x compare a --epochs 1                 # exit 1, right
cd /; rm -rf "$W"
