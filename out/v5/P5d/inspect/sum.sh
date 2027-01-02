#!/bin/bash
# sum.sh LOG...: for each plant log, the result, the failed tests, and the lines and texts of the judge's findings named in the panics.
for f in "$@"; do
  echo "## $(basename $f .log): $(grep -E '^test result' $f | cut -c14-70) $(tail -n 1 $f)"
  grep -E '^test .*FAILED' $f | sed -E 's/^test /   red: /; s/ \.\.\. FAILED//' | cut -c1-110
  grep -oE '(Y1|Z|limits|year)-[A-Za-z0-9-]+: [a-z-]+: (SWITCH|PROOF)-[0-9]+: [^;"]{0,120}' $f | sed -E 's/(Y1|Z|limits|year)-//' | sort | uniq -c | sort -rn | head -${N:-6} | cut -c1-210
  grep -A${M:-3} 'panicked at' $f | grep -vE '^--$|RUST_BACKTRACE|^$' | grep -vE '^\s+(run|stream|note) ' | cut -c1-${W:-230} | head -${P:-0}
done
