#!/bin/bash
# H-3: nc-rust run reads nothing from a pipe or a FIFO given as --in, and exits 0 with NC-OK.
# usage: repro.sh REPO   (cargo build --release -p nc-cli -p nanocrick-datagen)
set -u
REPO=${1:?repo}; NC=$REPO/target/release/nc-rust; GEN=$REPO/target/release/nc-datagen
D=$(mktemp -d); cd "$D"
"$GEN" emit g1 --out g1.bin; ls -l g1.bin
ARGS="--profile account --layout fraud_auth --slots 3000 --operators fraud.spend,fraud.velocity,fraud.geo --partition 3"
echo "== regular file"
nice -n 19 timeout 60 "$NC" run --in g1.bin --out o1.bin --dlq d1.bin --savepoint sp1 $ARGS; echo "exit $?"
echo "== the same bytes through a pipe"
cat g1.bin | nice -n 19 timeout 60 "$NC" run --in /dev/stdin --out o2.bin --dlq d2.bin --savepoint sp2 $ARGS; echo "exit $?"
echo "== the same bytes through a FIFO"
mkfifo ff; (cat g1.bin > ff &) 
nice -n 19 timeout 60 "$NC" run --in ff --out o3.bin --dlq d3.bin --savepoint sp3 $ARGS; echo "exit $?"
ls -l o1.bin d1.bin o2.bin d2.bin o3.bin d3.bin; ls sp* 2>/dev/null
echo "scratch: $D"
