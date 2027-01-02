#!/bin/bash
# H-6: nc-rust aborts (SIGABRT, no stop line) when memory for the table or for an image file is refused:
#   a) --slots 4294967296, the largest value the command accepts (a table of 256 GiB)
#   b) a sparse file of 1 TiB at B.a, alone or beside a valid and newer B.b: `run` and `savepoint export`
# Every command runs under an address-space limit of 8 GB, so that a machine which would grant the
# memory cannot start to fill it or to write an image. `savepoint verify` shows the refusal that is asked for.
# usage: repro.sh REPO   (cargo build --release -p nc-cli -p nanocrick-datagen)
set -u
REPO=${1:?repo}; NC=$REPO/target/release/nc-rust; GEN=$REPO/target/release/nc-datagen
D=$(mktemp -d -p "${HUNT_TMP:-/tmp}"); cd "$D"
"$GEN" emit g1 --out g1.bin
B="--profile account --layout fraud_auth --operators fraud.spend,fraud.velocity,fraud.geo --partition 3"
t() { prlimit --core=1:1 --as=8000000000 nice -n 19 timeout 30 "$NC" "$@" > err.txt 2>&1; echo "exit $? | $* | $(tr '\n' '|' < err.txt | cut -c1-200)"; }
echo "== a) the largest accepted --slots"
t run --in g1.bin --out o.bin --dlq d.bin --savepoint spa $B --slots 4294967296
ls o.bin d.bin spa.a spa.b 2>/dev/null
echo "== b) a real savepoint, then a sparse 1 TiB file in place of its older image"
nice -n 19 timeout 60 "$NC" run --in g1.bin --out o.bin --dlq d.bin --savepoint sp $B --slots 3000 2>&1 | cut -c1-120
t savepoint verify sp.a; t savepoint verify sp.b
rm sp.a; truncate -s 1T sp.a; du -k sp.a
t savepoint verify sp.a
t savepoint export sp --out x.bin
t run --in g1.bin --out o.bin --dlq d.bin --savepoint sp $B --slots 3000
rm -f sp.a
echo "== control: with that file gone the run resumes from sp.b"
t run --in g1.bin --out o.bin --dlq d.bin --savepoint sp $B --slots 3000
echo "scratch: $D"
