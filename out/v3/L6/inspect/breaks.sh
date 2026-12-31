#!/bin/bash
# reproductions of BREAKS.md entries with the release binary of 068c789d; arguments: BINARY SCRATCH INSP
B=$1; S=$2; I=$3; rm -rf $S/breaks; mkdir -p $S/breaks; cd $S/breaks
t() { timeout 60 "$@" > out.txt 2>&1; echo "    exit $? : $(grep -E 'CARD-E|NC-E|error|failed' out.txt | head -1 | cut -c1-200)"; }
echo "B-104 (fixed: 65 from every command)"
t $B generate --fixture short --dir d4; sed -i -e 's/^rules_version = 1$/rules_version = 3/' -e '/^identity = /d' d4/ingress.manifest
echo "identity = $(sha256sum < d4/ingress.manifest | cut -d' ' -f1)" >> d4/ingress.manifest
for c in "run --dir d4" "check d4" "check-stream d4" "report summary d4" "compare d4"; do echo "  $c"; t $B $c; done
echo "B-089 (fixed: usage error)"; t $B run --fixture short --dir d; t $B report summary d --account 2
echo "B-098 (fixed: 64 and no file)"; for f in digest.txt.tmp export.bin.tmp ingress.bin.tmp ingress.manifest.tmp; do t $B export d --out d/$f; ls d/$f 2>/dev/null; done
echo "B-103 (epochs.tsv refused with 65; sp.a still waits, 124)"
cp -r d d3; rm d3/epochs.tsv; mkfifo d3/epochs.tsv; for c in "export d3" "check d3" "report summary d3" "compare d3"; do echo "  $c"; timeout 5 $B $c > out.txt 2>&1; echo "    exit $?"; done
cp -r d d5; rm d5/sp.a; mkfifo d5/sp.a; timeout 5 $B export d5 > out.txt 2>&1; echo "  sp.a: exit $?"
echo "B-099 (open: 65 CARD-E-FOREIGN-FILE)"
t $B run --fixture short --dir d9 --kill-seed 7 --kills 1; t $B run --fixture short --dir d9/kill-7-1/killed --kill-seed 7 --kills 1; t $B run --fixture short --dir d9 --kill-seed 7 --kills 1
echo "B-100 (open: 64, and new/ is left)"
CARD_YEAR_WAIT_S=abc t $B run --fixture short --dir new --kill-seed 7 --kills 1; ls new 2>/dev/null | tr '\n' ' '; echo
for d in old bk; do for x in proof-evidence:cargo_test_runs_each_suite proof-sim:build_their_pipelines_with_assemble; do
  e=$(grep -oE "target/debug/build/nc-gym-card/[^)]*/${x%%:*}-[0-9a-f]+|target/debug/build/nc-gym-card/[^)]*/$(echo ${x%%:*} | tr - _)-[0-9a-f]+" $I/logs/build-$d.log | head -1)
  echo "B-105/B-106 plants, $d ($(git -C $I/$d rev-parse --short HEAD)), $x"; (cd $I/$d/gym/card-year && timeout 300 ../../$e ${x##*:} 2>&1 | grep -E "^test |test result|names|not run" | cut -c1-250)
done; done
