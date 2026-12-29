#!/bin/bash
# more.sh CARD_YEAR DIR : other commands over the streams that run.sh left in DIR. DIR/more is made new.
B=$1; D=$2; [ -e "$D/more" ] && { echo "$D/more exists"; exit 1; }; mkdir "$D/more"; cd "$D/more" || exit 1
say() { echo; echo "\$ card-year $*"; $B "$@" > last 2>&1; e=$?; if [ $(wc -l < last) -gt 14 ]; then head -10 last; echo "... $(wc -l < last) lines, the last:"; tail -2 last; else cat last; fi; echo "exit $e"; }
mkdir inv kill; cp ../expiry/ingress.* inv; cp ../expiry/ingress.* kill
say run --dir inv --check-invariants
say run --dir kill --kill-seed 7 --kills 5
cmp ../expiry/export.bin kill/export.bin && cmp ../expiry/egress.bin kill/egress.bin && echo "killed run: export and egress equal the undisturbed run's"
say mutate --from ../expiry --dir late --mutation clearing_after_expiry:1 --mutation-seed 0000000000000001
say run --dir late
say compare late --epochs all
say report statements ../expiry --account 1
say report decisions ../expiry --account 1
grep -c "?" last
say generate --world payments --rules-version 4 --dir four
say generate --world expiry --dir five
say run --fresh --dir ../expiry
say compare ../expiry
