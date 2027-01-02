#!/bin/bash
# r2: a file in images/ whose name reads as a number but is not the name run writes (epoch-07.img) stops check with 66
# and a message that names a file that was never there. Run through slot.sh.  Usage: CY=REPO/target/release/card-year r2_kept_name.sh EMPTY-DIR
CY=${CY:?set CY to the card-year binary, e.g. REPO/target/release/card-year}
cd "$1" || exit 9
$CY run --fixture short --dir d --keep-images 1,2,3 > run.out 2> run.err; echo "run exit $?"; ls d/images
$CY check d > c0.out 2> c0.err; echo "check of the sound directory: exit $?"; tail -1 c0.out
: > d/images/epoch-07.img
$CY check d > c1.out 2> c1.err; echo "check with a stray images/epoch-07.img: exit $?"; echo "stdout:"; cat c1.out; echo "stderr:"; cat c1.err
rm d/images/epoch-07.img; : > d/images/epoch-+7.img
$CY check d > c2.out 2> c2.err; echo "check with a stray images/epoch-+7.img: exit $?"; cat c2.err
rm d/images/epoch-+7.img; : > d/images/epoch-7.img
$CY check d > c3.out 2> c3.err; echo "contrast, an empty images/epoch-7.img: exit $?"; tail -1 c3.out; cat c3.err
