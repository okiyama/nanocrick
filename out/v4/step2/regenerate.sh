#!/bin/bash
# regenerate.sh REPO : writes the constants of the worked examples anew from approval-life-examples.md with
# L4b/gen_expiries.py, in a directory of its own, and fails when they differ from the committed file.
R=$1; P=gym/card-year/src/proof/compare/payments; G=docs/intent/gym/card-year/rules; D=$(mktemp -d) || exit 1
mkdir -p "$D/$P" "$D/$G" && cp "$R/$G/approval-life-examples.md" "$D/$G/" && python3 "$(dirname "$0")/../L4b/gen_expiries.py" "$D" && diff "$D/$P/expiries.rs" "$R/$P/expiries.rs" && echo "the constants are those of the page"
r=$?; rm -r "$D"; exit $r
