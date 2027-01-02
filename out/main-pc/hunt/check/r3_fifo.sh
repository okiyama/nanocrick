#!/bin/bash
# r3: a FIFO given as --previous, as IMAGE or as --manifest holds check for ever (the root cause of B-103, reached by names
# that B-103 does not list). Run through slot.sh.  Usage: CY=REPO/target/release/card-year r3_fifo.sh EMPTY-DIR
CY=${CY:?set CY to the card-year binary, e.g. REPO/target/release/card-year}
cd "$1" || exit 9
$CY run --fixture short --dir d > run.out 2> run.err; echo "run exit $?"
mkfifo f
timeout 5 $CY check d --previous f; echo "check d --previous FIFO: exit $?"
timeout 5 $CY check f --manifest d/ingress.manifest; echo "check FIFO --manifest: exit $?"
timeout 5 $CY check d/sp.a --manifest f; echo "check IMAGE --manifest FIFO: exit $?"
mkdir dir; timeout 5 $CY check d --previous dir; echo "contrast, check d --previous DIRECTORY: exit $?"
