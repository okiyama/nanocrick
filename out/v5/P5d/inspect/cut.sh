#!/bin/bash
# cut.sh LOG...: for a plant log, how many tests ended ok, which failed, and which had not ended when the run was cut
# (against the names of plant-none.log).
I=~/projects/nanocrick-notes/out/v5/P5d/inspect
all=$(grep -oE '^test [a-z_:0-9]+ \.\.\. ' $I/plant-none.log | sed -E 's/ \.\.\. $//' | LC_ALL=C sort -u)
for f in "$@"; do
  seen=$(grep -oE '^test [a-z_:0-9]+ \.\.\. (ok|FAILED)' $f | sed -E 's/ \.\.\. .*//' | LC_ALL=C sort -u)
  echo "## $(basename $f .log): $(grep -c '\.\.\. ok' $f) ok, $(grep -cE '^test .*FAILED' $f) failed, $(tail -n 1 $f)"
  grep -E '^test .*FAILED' $f | sed -E 's/^test /   red: /; s/ \.\.\. FAILED//' | cut -c1-120
  comm -23 <(echo "$all") <(echo "$seen") | grep -v 'what_the_judge\|n3_from' | sed 's/^test /   not ended: /' | cut -c1-120
done
