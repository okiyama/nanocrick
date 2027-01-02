#!/bin/bash
# H-4: `nc-rust savepoint export` overwrites a savepoint image through a link at OUT.tmp, exit 0;
# the savepoint is then refused (both images hold one epoch).
# usage: repro.sh REPO [hard]   (cargo build --release -p nc-cli -p nanocrick-datagen)
set -u
REPO=${1:?repo}; KIND=${2:-sym}; NC=$REPO/target/release/nc-rust; GEN=$REPO/target/release/nc-datagen
D=$(mktemp -d); cd "$D"
"$GEN" emit g1 --out g1.bin
ARGS="--profile account --layout fraud_auth --slots 3000 --operators fraud.spend,fraud.velocity,fraud.geo --partition 3"
nice -n 19 timeout 60 "$NC" run --in g1.bin --out o.bin --dlq d.bin --savepoint sp $ARGS; echo "run exit $?"
sha256sum sp.a sp.b
if [ "$KIND" = hard ]; then ln sp.a export.bin.tmp; else ln -s sp.a export.bin.tmp; fi
nice -n 19 timeout 60 "$NC" savepoint export sp --out export.bin; echo "export exit $?"
ls -la; sha256sum sp.a sp.b
nice -n 19 timeout 60 "$NC" run --in g1.bin --out o.bin --dlq d.bin --savepoint sp $ARGS; echo "run again exit $?"
echo "scratch: $D"
