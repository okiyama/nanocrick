#!/bin/bash
# each turn takes the lock by itself: the two test-only commits, B-107, then the plants one by one
W=/tmp/claude-1000/s/932045526554/scratchpad/v4-whole; S=/home/julian/Projects/nanocrick-notes/out/v4/whole/scripts; K=/home/julian/Projects/machine.lock
s() { journalctl -k | grep -c 'PM: suspend'; }
echo "suspends $(s) $(date -Is)"
cat > $W/reds.sh <<'X'
W=/tmp/claude-1000/s/932045526554/scratchpad/v4-whole
cd $W/red/gym/card-year
echo "## 15eafdd5"; CARGO_MANIFEST_DIR=$PWD $W/red642.bin the_rules_version_is_a_line_of_its_own 2>&1 | tail -25 | cut -c1-400
echo "## 4ff2debc"; cp $W/red757.cy $W/red/target/debug/card-year; CARGO_MANIFEST_DIR=$PWD $W/red757.bin prints_the_digests_the_readme_shows 2>&1 | tail -25 | cut -c1-400
echo "## B-107"; mkdir -p $W/b107 && cd $W/b107; C=$W/b107.cy
$C run --fixture short --dir d | tail -1; mkdir d/compare.tmp; echo x > d/compare.tmp/epochs.tsv
sed -i -e 's/^rules_version = 1$/rules_version = 4/' -e '/^identity = /d' d/ingress.manifest
echo "identity = $(sha256sum < d/ingress.manifest | cut -d' ' -f1)" >> d/ingress.manifest
$C compare d; echo "exit $?"; ls d; $C run --dir d --fresh; echo "exit $?"; ls d
X
flock $K timeout 900 bash $W/reds.sh
for p in $(python3 -c "
import re;print(' '.join(re.findall(r\"^ '([A-Z]\d-[A-Z0-9-]+)'\",open('$S/plants.py').read(),re.M)))"); do
 a=$(s); flock $K timeout 2400 python3 $S/plants.py run $p; b=$(s); [ "$a" = "$b" ] || echo "SUSPEND during $p: $a $b"; done
echo "suspends $(s) $(date -Is)"
