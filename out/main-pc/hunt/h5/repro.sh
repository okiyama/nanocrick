#!/bin/bash
# H-5: nc-rust run accepts one path for two of its files and destroys one of them, some with exit 0.
# usage: repro.sh REPO   (cargo build --release -p nc-cli -p nanocrick-datagen)
set -u
REPO=${1:?repo}; NC=$REPO/target/release/nc-rust; GEN=$REPO/target/release/nc-datagen
D=$(mktemp -d); cd "$D"
"$GEN" emit g1 --out g1.bin
ARGS="--profile account --layout fraud_auth --slots 3000 --operators fraud.spend,fraud.velocity,fraud.geo --partition 3"
run() { nice -n 19 timeout 60 "$NC" run "$@" $ARGS; echo "exit $?"; }
echo "== reference"; run --in g1.bin --out o.bin --dlq d.bin --savepoint sp; ls -l o.bin d.bin
echo "== A: --out and --dlq are one file"
run --in g1.bin --out x.bin --dlq x.bin --savepoint spA; ls -l x.bin
echo "   the same command again (a resume)"; run --in g1.bin --out x.bin --dlq x.bin --savepoint spA; ls -l x.bin
echo "== B: --out is the input"
cp g1.bin inB.bin; run --in inB.bin --out inB.bin --dlq dB.bin --savepoint spB; ls -l inB.bin
echo "== C: --out is the image sp.a of this savepoint"
run --in g1.bin --out spC.a --dlq dC.bin --savepoint spC; ls -l spC.a spC.b
echo "== D: --dlq is the image sp.b of this savepoint"
run --in g1.bin --out oD.bin --dlq spD.b --savepoint spD; ls -l oD.bin spD.a spD.b
echo "scratch: $D"
