#!/bin/bash
# r1: the latest kept image of an earlier epoch is a link that leads nowhere. Expected by PROOF-1157 / proof-design §8: judgement printed,
# the file named in a failed check, exit 1. Run through slot.sh.  Usage: CY=REPO/target/release/card-year r1_kept_link.sh EMPTY-DIR
CY=${CY:?set CY to the card-year binary, e.g. REPO/target/release/card-year}
cd "$1" || exit 9
$CY run --fixture short --dir d --keep-images all > run.out 2> run.err; echo "run exit $?"
$CY check d > c0.out 2> c0.err; echo "check of the sound directory: exit $?"
rm d/images/epoch-8.img; ln -s /nonexistent/nothing d/images/epoch-8.img
$CY check d > c1.out 2> c1.err; echo "check with a dangling images/epoch-8.img: exit $?"; echo "stdout:"; cat c1.out; echo "stderr:"; cat c1.err
# the same name as an empty file, for contrast: this one is the failed check that the design asks for
rm d/images/epoch-8.img; : > d/images/epoch-8.img
$CY check d > c2.out 2> c2.err; echo "check with an empty images/epoch-8.img: exit $?"; tail -2 c2.out; cat c2.err
